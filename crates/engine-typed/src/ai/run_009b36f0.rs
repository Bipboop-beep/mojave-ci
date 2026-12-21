//! `fallout/ai/run_009b36f0`: the projectile's per-frame work: the ray test (`009b36f0`), its
//! ignored object (`009b3cb0`), the impact (`009b3cd0`), the particle size (`009b3da0`), the
//! save, load and init-load of the extra words (`009b3eb0` to `009b3f50`), the grenade's
//! constructors and flag set-up (`009b3f80`, `009b3fa0`, `009b4020`, `009b40d0`), its update
//! (`009b41b0`) and impact (`009b4460`), the attached reference (`009b4440`), the vector
//! multiply (`009b4670`), the light and collision steps (`009b46c0`, `009b4700`), the bounce
//! (`009b4740`), the contact callback and report (`009b4950`, `009b4bf0`), the motion setter
//! (`009b4c70`), the load forwarder (`009b4cf0`), the load byte (`009b4d10`) and the predicate
//! (`009b4d40`).
//!
//! **Native.** The calls between these functions are this family's typed calls; the engine's
//! projectile, node, Havok, matrix, audio and save-buffer helpers are other addresses' calls,
//! and the leaf getters are the leaf family's typed calls. Virtual slots are called through
//! the slot, as the exe calls them.
//!
//! **Threads and floats.** The x87 steps (the products, quotients, sums and comparisons of the
//! ray test, the grenade's timers and the bounce) are done with `engine_core::x87` at the
//! running thread's precision, as the translation does; float stores round to a float. Main
//! and the AI threads run it alike.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

// Typed from 009b4cf0
pub fn load_game_forward(e: &mut Engine, this: Ptr, buffer: Ptr) {
    typed_call!(
        super::FAMILY,
        0x009c_52f0,
        super::projectile::projectile_load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
}

/// `004f15a0` (`ECX` = form, the form type; `RET 4`).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// `GrenadeProjectile`'s two vtables (RTTI names read through their
/// locators): the main one at +0 and the one at +0x18.
const GRENADE_VTABLE: u32 = 0x0108_f674;
const GRENADE_VTABLE_18: u32 = 0x0108_f668;

// Typed from 009b3f80
/// Runs `009bc470` on `this`. The engine map gives it no name.
pub fn base_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x009b_c470,
        super::projectile::fn_009bc470(e, crate::word_as(this))
    );
}

// Typed from 009b3fa0
pub fn grenade_construct(e: &mut Engine, this: Ptr, flag: u8) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x009b_bc70,
        super::projectile::projectile_ctor(e, crate::word_as(this), u32::from(flag))
    );
    e.mem.set_u32(base, GRENADE_VTABLE);
    e.mem.set_u32(base + 0x18, GRENADE_VTABLE_18);
    e.mem.set_u8(base + 0x150, 0);
    e.call(SET_FORM_TYPE, &args![this, 0x3eu32]);
    this
}

// Typed from 009b4d40
pub fn predicate(e: &mut Engine, this: Ptr) -> bool {
    if e.vcall(this.addr(), 0x318, &[]).bool() {
        return true;
    }
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::dispatch::FAMILY,
        0x0097_8f10,
        crate::dispatch::forward::forward_21(e, crate::word_as(this))
    ))
    .bool()
}

/// `008256d0` (unnamed): `thiscall`; whether the list node is empty.
/// `006815c0` (unnamed): `thiscall`, returns `this` (a list node's item slot; also the
/// no-op constructor the code runs on point and matrix locals).
const NODE_ITEM: u32 = 0x0068_15c0;
/// The `NiRTTI` objects of `BSStripParticleSystem` (`0x01202560`) and `NiPSysEmitter`
/// (`0x01202540`), by the names their static initializers give them.
const RTTI_BS_STRIP_PARTICLE_SYSTEM: u32 = 0x0120_2560;
const RTTI_NI_PSYS_EMITTER: u32 = 0x0120_2540;
/// `00526ac0` (named `BSMultiBoundCapsule::QMultiBoundRadius` in the engine map; a
/// folded getter): `thiscall`; a float in `ST0`.
/// `0.0` and `1.0` (`double`, `0x01012060` and `0x01012070`).
const ZERO: u32 = 0x0101_2060;
const ONE: u32 = 0x0101_2070;
/// `004e75d0` (unnamed, `teswater`): `thiscall`, one word (`RET 4`); returns a pointer.
/// The `Setting`s `grenade_update` reads (`0x011cee0c` and `0x011cf534`).
const SETTING_LIMIT_A: u32 = 0x011c_ee0c;
const SETTING_LIMIT_B: u32 = 0x011c_f534;
/// `0084e3a0` (unnamed): `thiscall`; a word.
/// The object (`0x011c3f2c`) whose `00469860` (`thiscall`, `RET 4`) is asked.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// `TESObjectREFR::SetLocationOnReference` (`00575830`, Xbox PDB): `thiscall`, one word
/// (`RET 4`).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// The player character pointer (`0x011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// The array (`0x011f2250`) whose count (`0044ddc0`) is compared with 4.
const COUNTED_ARRAY: u32 = 0x011f_2250;
/// The float (`0x010177e8`, 0.9) and doubles (`0x01017a40`, 100.0; `0x0101ffa0`, 0.1)
/// `grenade_impact` scales the vector with.
const SCALE_FLOAT: u32 = 0x0101_77e8;
const HUNDRED: u32 = 0x0101_7a40;
const TENTH: u32 = 0x0101_ffa0;
/// The point `0x011f426c` (three words) the code copies as a zero point.
const ZERO_POINT: u32 = 0x011f_426c;
/// `TESObjectREFR::SetLight` (`005726e0`, engine map; `RET 8`).
/// `009c43e0` (unnamed, `projectile`): `thiscall`, two words (`RET 8`); a `bool`.
const PROJECTILE_COLLIDE: u32 = 0x009c_43e0;
/// `0047c850` (unnamed): `thiscall` on the object at `0x011de45c`; a `bool`.
const PAUSE_OWNER: u32 = 0x011d_e45c;
/// `0045bb20` (unnamed, `tes`): `thiscall`, two words (`RET 8`): an out point and a
/// float; the point scaled.
const POINT_SCALED: u32 = 0x0045_bb20;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// `00439f50` (unnamed, `multiboundmarkerdata`): `thiscall`, two words (`RET 8`): a
/// column index and an out point.
/// `-1.0` (`float`, `0x01012054`) and `2.0` (`float`, `0x010162c0`).
const MINUS_ONE: u32 = 0x0101_2054;
const TWO_FLOAT: u32 = 0x0101_62c0;
/// `00525340` (unnamed, `tesobjectweap`): `cdecl`, one word; normalizes the point.
/// `00621a90` (unnamed) then `00460140` (`thiscall`, returns `this + 0x10`).

/// `004a3c20` (unnamed): constructs the ray-cast input local (`ECX` only).
const RAY_CONSTRUCT: u32 = 0x004a_3c20;
/// `004a0c90` (unnamed, `bgsdecalmanager`): `thiscall`, one float (`RET 4`); makes
/// a rotation matrix.
const MATRIX_ROTATION: u32 = 0x004a_0c90;
/// `NiMatrix3::MakeXRotation` (`00524ac0`, Xbox PDB): `thiscall`, one float (`RET 4`).
/// `NiMatrix3::operator*` (`0043f8d0`, engine map `NiMatrix3::operatorP`): `thiscall`,
/// two words (`RET 8`).
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// `0070c440` (unnamed): `thiscall`, one word (`RET 4`); the controller's filter word
/// (returns its address).
const CONTROLLER_FILTER: u32 = 0x0070_c440;
/// `004a3f70`, `004a3da0`, `007f68a0`, `004a3fb0` (unnamed): `thiscall`, one word each
/// (`RET 4`); set the ray's filter, start, end and collector.
const RAY_SET_START: u32 = 0x004a_3da0;
/// `009c0d80` (unnamed, `projectile`): `cdecl`, six words; a word.
const RAY_HIT_TEST: u32 = 0x009c_0d80;
/// The float `FLT_MAX` (`0x01016970`).
const FLOAT_MAX: u32 = 0x0101_6970;
/// The `Setting` at `0x011f20ec` whose byte (`00408d60`) turns the debug lines on.
const DEBUG_SETTING: u32 = 0x011f_20ec;
/// The `Setting` at `0x011f210c` (the line's time) and `TES::AddTempDebugObject`
/// (`00458e20`, Xbox PDB, `RET 8`) on the object at `0x011dea10`.
const DEBUG_TIME_SETTING: u32 = 0x011f_210c;
const TES: u32 = 0x011d_ea10;

// Typed from 009b36f0
pub fn ray_test(e: &mut Engine, this: Ptr) -> bool {
    let p = this.addr();
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    ) == 0
    {
        return false;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    ) == 0
    {
        return false;
    }
    e.with_stack(0x540, |e, frame| {
        let base = frame.addr() + 0x540;
        let at = |offset: u32| base - offset;
        let mut result = false;
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        let _world = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        );
        let ray = at(0xd0);
        let position = at(0xdc);
        let direction = at(0xe8);
        let rotation = at(0x10c);
        let looking = at(0x130);
        let filter = at(0x158);
        let ends = at(0x198);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3c20, crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        let source_position = e.vcall(p, 0x1f4, &[]).u32();
        let words = e.mem.bytes(source_position, 0xc);
        e.mem.write(position, &words);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        let facing = e.vcall(p, 0x2bc, &args![0u32]).f64();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(rotation), crate::word_as(x87_store32(facing))));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, looking));
        let look = typed_call!(
            super::FAMILY,
            0x0093_1d70,
            super::movement::looking(e, crate::word_as(this))
        );
        { let arg0 = looking; let arg1 = x87_store32(look); engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) };
        let product = e
            .call(MATRIX_MULTIPLY, &args![rotation, at(0x154), looking])
            .u32();
        let words = e.mem.bytes(product, 0x24);
        e.mem.write(rotation, &words);
        typed_call!(crate::cell_refs::FAMILY, 0x0043_9f50, crate::cell_refs::reference_updates::multibound_matrix_get_axis(e, crate::word_as(rotation), 1u32, crate::word_as(direction)));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(direction))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(filter), 0u32)
        );
        if typed_call!(
            super::FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, crate::word_as(this))
        ) != 0
        {
            let controller = typed_call!(
                super::FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, crate::word_as(this))
            );
            let word = e
                .call(CONTROLLER_FILTER, &args![controller, at(0x15c)])
                .u32();
            let value = e.mem.u32(word);
            e.mem.set_u32(filter, value);
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_39f0,
                crate::cell_refs::methods::bgsdecalmanager_set_mask(
                    e,
                    crate::word_as(filter),
                    6u32
                )
            );
            let source_counts = if typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            ) != 0
            {
                let source = typed_call!(
                    crate::setup::FAMILY,
                    0x0087_4480,
                    crate::setup::pass::word_fc(e, crate::word_as(this))
                );
                e.vcall(source, 0x100, &[]).u8() != 0
            } else {
                false
            };
            if source_counts {
                let source = typed_call!(
                    crate::setup::FAMILY,
                    0x0087_4480,
                    crate::setup::pass::word_fc(e, crate::word_as(this))
                );
                let object = typed_call!(
                    super::FAMILY,
                    0x0093_1ed0,
                    super::movement::controller_word(
                        e,
                        crate::word_as(source),
                        crate::word_as(at(0x164))
                    )
                );
                let group = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3a20,
                    crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(object))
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
            } else {
                let key = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_be10,
                    crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
                );
                typed_call!(
                    crate::scripts::FAMILY,
                    0x0059_ce80,
                    crate::scripts::conditions::fn_0059ce80(
                        e,
                        crate::word_as(filter),
                        crate::word_as(key)
                    )
                );
            }
        }
        if typed_call!(FAMILY, 0x009b_3cb0, ignored_object(e, this)) != 0 {
            let ignored = typed_call!(FAMILY, 0x009b_3cb0, ignored_object(e, this));
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, ignored)) != 0 {
                let ignored = typed_call!(FAMILY, 0x009b_3cb0, ignored_object(e, this));
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, ignored));
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_0a20,
                    crate::forms::records::set_bgs_terminal_p_password(
                        e,
                        crate::word_as(ray),
                        crate::word_as(count)
                    )
                );
            }
        }
        e.mem.set_u32(at(0x168), 4);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(ends),
                0xcu32,
                crate::word_as(4u32),
                crate::word_as(NODE_ITEM)
            )
        );
        let last = x87_store32(typed_call!(crate::cell_refs::FAMILY, 0x004a_4240, crate::cell_refs::operations::query_elapsed_time_owner(e); registers ).f64());
        let shooter = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let shooter_float = x87_store32(f64::from(typed_call!(
            super::FAMILY,
            0x009a_7c40,
            super::combat_utilities::los::float_at_6c(e, crate::word_as(shooter))
        )));
        let own_float = x87_store32(f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_5ce0,
            crate::forms::unplaced_a_009::weapon_reload_time(e, crate::word_as(this))
        )));
        let look = x87_store32(typed_call!(
            super::FAMILY,
            0x0093_1d70,
            super::movement::looking(e, crate::word_as(this))
        ));
        let facing = x87_store32(e.vcall(p, 0x2bc, &args![0u32]).f64());
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        typed_call!(
            super::FAMILY,
            0x009c_3f90,
            super::projectile::fn_009c3f90(
                e,
                crate::word_as(ends),
                crate::word_as(3u32),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                crate::word_as(facing),
                crate::word_as(look),
                crate::word_as(own_float),
                crate::word_as(shooter_float),
                crate::word_as(last)
            )
        );
        let full = f64::from(typed_call!(
            super::FAMILY,
            0x0097_9260,
            super::fields::read_f32_at_d4(e, crate::word_as(this))
        ));
        let used = f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0050_8070,
            crate::forms::fields::read_f32_at_110(e, crate::word_as(this))
        ));
        let length = x87_store32(x87_sub(full, used));
        let scaled = e
            .call(
                POINT_SCALED,
                &args![direction, at(0x1b0), x87_quiet_bits(length)],
            )
            .u32();
        let end = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(position),
                crate::word_as(at(0x1bc)),
                crate::word_as(scaled)
            )
        )
        .addr();
        let words = e.mem.bytes(end, 0xc);
        e.mem.write(at(0x174), &words);
        let filter_word = e.mem.u32(filter);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3f70, crate::cell_refs::reference_lifecycle::initialize_frame_bytes(e, crate::word_as(ray), crate::word_as(filter_word)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3da0, crate::cell_refs::decal_picks::fn_004a3da0(e, crate::word_as(ray), crate::word_as(position)));
        let mut index = 0i32;
        while index < 4 {
            let ray_end = ends + (index as u32) * 0xc;
            let target = e
                .call(POINT_SUBTRACT, &args![ray_end, at(0x1cc), position])
                .u32();
            typed_call!(crate::interface::FAMILY, 0x007f_68a0, crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(e, crate::word_as(ray), crate::word_as(target)));
            let collector = at(0x4f0);
            typed_call!(crate::cell_refs::FAMILY, 0x004a_3a70, crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(collector)));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3fb0,
                crate::cell_refs::lifecycle::clear_p_all_collector(
                    e,
                    crate::word_as(ray),
                    crate::word_as(collector)
                )
            );
            let player = e.mem.u32(PLAYER);
            let player_cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            );
            let player_world = typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(player_cell))
            );
            let mut hit = e.vcall(player_world, 0xc8, &args![ray]).u8() != 0;
            if hit {
                let limit = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
                hit = e
                    .call(RAY_HIT_TEST, &args![ray, this, 0u32, 0u32, 0u32, limit])
                    .u32()
                    != 0;
            }
            if hit {
                result = true;
            }
            let enabled = typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(DEBUG_SETTING))
            );
            if e.mem.u8(enabled) != 0 {
                let one = 1.0f32.to_bits();
                let zero = 0.0f32.to_bits();
                let color = if engine_core::typed_call!(crate::env::FAMILY,0x0063_2ce0,crate::env::cast::pick_result(e,crate::word_as(ray))) != 0 {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_4430,
                        crate::extra_data::records::color_new(
                            e,
                            crate::word_as(at(0x508)),
                            crate::word_as(one),
                            crate::word_as(zero),
                            crate::word_as(zero),
                            crate::word_as(one)
                        )
                    )
                } else {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_4430,
                        crate::extra_data::records::color_new(
                            e,
                            crate::word_as(at(0x51c)),
                            crate::word_as(one),
                            crate::word_as(one),
                            crate::word_as(zero),
                            crate::word_as(one)
                        )
                    )
                };
                let words = e.mem.bytes(color, 0x10);
                let kept = at(0x530);
                e.mem.write(kept, &words);
                let line = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_3890, crate::forms::impact_records::build_segment(e, crate::word_as(position), crate::word_as(kept), crate::word_as(ray_end), crate::word_as(kept), crate::word_as(1u32)); words position, kept, ray_end, kept, 1u32)).u32();
                let time = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(DEBUG_TIME_SETTING)
                    )
                );
                let time = x87_quiet_bits(e.mem.u32(time));
                let tes = e.mem.u32(TES);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8e20,
                    crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                        e,
                        crate::word_as(tes),
                        crate::word_as(line),
                        crate::word_as(time)
                    )
                );
            }
            typed_call!(crate::cell_refs::FAMILY, 0x004a_3bc0, crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector)));
            index += 1;
        }
        result
    })
}

// Typed from 009b3cb0
/// Unnamed in the engine map (`ECX` only): the word at `+0x11c` (`00559450`).
pub fn ignored_object(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0x11c)
    )
}

// Typed from 009b3cd0
#[allow(clippy::too_many_arguments)]
pub fn impact(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    let p = this.addr();
    let shooter = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if u8::from(typed_call!(
        super::FAMILY,
        0x009c_2c80,
        super::projectile::fn_009c2c80(
            e,
            crate::word_as(target),
            crate::word_as(fourth),
            crate::word_as(this),
            crate::word_as(shooter)
        )
    )) == 0
    {
        return false;
    }
    let mut node = p + 0x88;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        if target == e.mem.u32(entry) {
            if target != 0 && e.vcall(target, 0x100, &[]).u8() != 0 {
                return false;
            }
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    u8::from(typed_call!(
        super::FAMILY,
        0x009b_f5a0,
        super::projectile::projectile_add_impact(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(fourth),
            crate::word_as(fifth),
            crate::word_as(sixth)
        )
    )) != 0
}

// Typed from 009b3da0
pub fn particle_size(e: &mut Engine, node: u32) -> f32 {
    let mut size = 0.0f32.to_bits();
    if node == 0 {
        return f32::from_bits(x87_quiet_bits(size));
    }
    let zero = f64::from_bits(e.mem.u64(ZERO));
    if u8::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(RTTI_BS_STRIP_PARTICLE_SYSTEM),
            crate::word_as(node)
        )
    )) != 0
    {
        let mut index = 0u32;
        // `TEST AH,0x44; JP`: the loop goes on only while C3 alone is set (equal to 0.0).
        while x87_load32(size) == zero
            && index
                < typed_call!(
                    crate::forms::FAMILY,
                    0x004d_7d50,
                    crate::forms::methods::get_offset_3(e, crate::word_as(node))
                )
        {
            let modifier = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_7d70,
                crate::forms::inventory_updates::update_list_next(
                    e,
                    crate::word_as(node),
                    crate::word_as(index)
                )
            );
            if modifier != 0
                && u8::from(typed_call!(
                    crate::draw_f::FAMILY,
                    0x0043_b300,
                    crate::draw_f::helpers::is_kind_of(
                        e,
                        crate::word_as(RTTI_NI_PSYS_EMITTER),
                        crate::word_as(modifier)
                    )
                )) != 0
            {
                size = x87_store32(engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e,crate::word_as(modifier)); registers modifier).f64());
            }
            index = index.wrapping_add(1);
        }
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children == 0 {
        return f32::from_bits(x87_quiet_bits(size));
    }
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(children))
        ))
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))
        )
        .addr();
        let child_size = x87_store32(f64::from(typed_call!(
            FAMILY,
            0x009b_3da0,
            particle_size(e, child)
        )));
        // `FCOMPP` of the size against the child's, `TEST AH,0x5; JP`: taken when C0
        // alone is set (the size is below).
        if x87_load32(size) < x87_load32(child_size) {
            size = x87_quiet_bits(child_size);
        }
        index = index.wrapping_add(1);
    }
    f32::from_bits(x87_quiet_bits(size))
}

// Typed from 009b3eb0
pub fn save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let p = this.addr();
    typed_call!(
        super::FAMILY,
        0x009c_4ff0,
        super::projectile::projectile_save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x150),
            4u32,
            0u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x154),
            4u32,
            0u32
        )
    );
}

// Typed from 009b3f00
pub fn load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let p = this.addr();
    typed_call!(
        super::FAMILY,
        0x009c_52f0,
        super::projectile::projectile_load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x150),
            4u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x154),
            4u32
        )
    );
}

// Typed from 009b3f50
pub fn init_load(e: &mut Engine, this: Ptr, buffer: u32) {
    let p = this.addr();
    typed_call!(
        super::FAMILY,
        0x009c_58e0,
        super::projectile::fn_009c58e0(e, crate::word_as(this), crate::word_as(buffer))
    );
    e.mem.set_u32(p + 0x150, 0.0f32.to_bits());
    e.mem.set_u32(p + 0x154, 0.0f32.to_bits());
}

// Typed from 009b4020
#[allow(clippy::too_many_arguments)]
pub fn grenade_construct_with(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    float_a: f32,
    float_b: f32,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x009b_bef0,
        super::projectile::fn_009bbef0(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(point_x),
            crate::word_as(point_y),
            crate::word_as(point_z),
            crate::word_as(x87_quiet_bits(float_a.to_bits())),
            crate::word_as(x87_quiet_bits(float_b.to_bits()))
        )
    );
    e.mem.set_u32(base, GRENADE_VTABLE);
    e.mem.set_u32(base + 0x18, GRENADE_VTABLE_18);
    e.mem.set_u8(base + 0x150, 0);
    e.call(SET_FORM_TYPE, &args![this, 0x3eu32]);
    this
}

// Typed from 009b40d0
pub fn grenade_set_flags(e: &mut Engine, this: Ptr) {
    typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 4u32, 1u8); words this, 4u32, 1u32);
    if typed_call!(crate::cell_refs::FAMILY, 0x0044_4d00, crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 0x400u32); registers this, 0x400u32).u8() != 0 {
        typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 2u32, 1u8); words this, 2u32, 1u32);
        typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 0x100u32, 0u8); words this, 0x100u32, 0u32);
    } else {
        typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 0x100u32, 1u8); words this, 0x100u32, 1u32);
    }
    let shooter = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let mut bounce = false;
    if u8::from(typed_call!(
        crate::dispatch::FAMILY,
        0x004f_d360,
        crate::dispatch::forward::forward_4(e, crate::word_as(shooter))
    )) != 0
    {
        let shooter = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        if u8::from(typed_call!(
            super::FAMILY,
            0x0097_5300,
            super::process_lists::fn_00975300(e, crate::word_as(shooter))
        )) == 0
        {
            let shooter = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            if u8::from(typed_call!(
                crate::dispatch::FAMILY,
                0x005d_e080,
                crate::dispatch::forward::tesscriptfunctions_forward_form_flag_test(
                    e,
                    crate::word_as(shooter)
                )
            )) == 0
            {
                bounce = true;
            }
        }
    }
    typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 0x2000u32, crate::word_as(u32::from(bounce))); words this, 0x2000u32, u32::from(bounce));
    typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 0x8000u32, 1u8); words this, 0x8000u32, 1u32);
    typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 0x4_0000u32, 1u8); words this, 0x4_0000u32, 1u32);
    typed_call!(
        super::FAMILY,
        0x009b_da10,
        super::projectile::fn_009bda10(e, crate::word_as(this))
    );
}

// Typed from 009b41b0
// Translation incomplete: 009b41b0 - the C++ exception-unwinding frame (FS:[0]) is not translated.
/// Unnamed in the engine map (`thiscall`, `RET 4`; a `GrenadeProjectile` update with the
/// frame `time`): nothing when `00440d80` says so. Once older than 1.0 (`00885bd0`; the
/// byte at `+0x150` remembers it), its node gets a new collision key (`00c6a3d0` with
/// `005dbe10`'s key, 1, 0), and, when the shooter has a world space (`004fd3e0`) without
/// water there (`004e75d0`, `005e39b0`), the world space's sound (`00511840`, flags 0x102)
/// plays at its position (slot `+0x1f4`; `BSAudio::GetSoundHandleByFilename`, `0068a7d0`,
/// `BSSoundHandle::Play`). A time limit (the float of `Setting` `0x011cee0c` when the
/// shooter passes `00975300` with `0045cd80` above 0.0 or passes `005de080`, of
/// `0x011cf534` otherwise) that is not 0.0 and is below the age expires it (`009bc8f0`)
/// when the data handler (`0x011c3f2c`, `00469860`) accepts its form (`0084e3a0`). With
/// flag 0x400 and an attached reference (`attached_reference`), it detaches (`009bf190`) and
/// moves to that reference's position (`00575830`). Then `Projectile::CheckExplosion`.
pub fn grenade_update(e: &mut Engine, this: Ptr, time: f32) {
    let p = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    let one = f64::from_bits(e.mem.u64(ONE));
    let zero = f64::from_bits(e.mem.u64(ZERO));
    if e.mem.u8(p + 0x150) == 0
        && f64::from(typed_call!(
            super::FAMILY,
            0x0088_5bd0,
            super::actor_p2_speed::float_d8(e, crate::word_as(this))
        )) > one
    {
        let key = typed_call!(
            crate::scripts::FAMILY,
            0x005d_be10,
            crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
        );
        let node = e.vcall(p, 0x1d0, &[]).u32();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a3d0,
            crate::havok::display_streams::set_request_word(
                e,
                crate::word_as(node),
                crate::word_as(key),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        e.mem.set_u8(p + 0x150, 1);
        let has_world = if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        ) != 0
        {
            let shooter = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(shooter))
            ) != 0
        } else {
            false
        };
        if has_world {
            let dry = e.with_stack(0x40, |e, local| {
                let shooter = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                );
                let world = typed_call!(
                    crate::multibound::FAMILY,
                    0x004f_d3e0,
                    crate::multibound::getters::world_space(e, crate::word_as(shooter))
                );
                let water = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_75d0,
                    crate::cell_refs::reference_updates::copy_water_matrix(
                        e,
                        crate::word_as(world),
                        crate::word_as(local)
                    )
                );
                let water_word = e.mem.u32(water + 0x4);
                typed_call!(
                    crate::forms::FAMILY,
                    0x005e_39b0,
                    crate::forms::run_005e::map_sound_flags(e, crate::word_as(water_word))
                ) == 0
            });
            if dry {
                e.with_stack(0xc, |e, handle| {
                    let shooter = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(this))
                    );
                    let world = typed_call!(
                        crate::multibound::FAMILY,
                        0x004f_d3e0,
                        crate::multibound::getters::world_space(e, crate::word_as(shooter))
                    );
                    let shooter = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(this))
                    );
                    let world_again = typed_call!(
                        crate::multibound::FAMILY,
                        0x004f_d3e0,
                        crate::multibound::getters::world_space(e, crate::word_as(shooter))
                    );
                    let name = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0051_1840,
                        crate::dispatch::forward::forward_to_member_get_location_name(
                            e,
                            crate::word_as(world_again)
                        )
                    );
                    let audio = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_3a70,
                        crate::game_update::readers::audio(e)
                    );
                    typed_call!(
                        crate::audio::FAMILY,
                        0x00ad_7480,
                        crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                            e,
                            crate::word_as(audio),
                            crate::word_as(handle),
                            crate::word_as(name),
                            0x102u32,
                            crate::word_as(world)
                        )
                    );
                    let position = e.vcall(p, 0x1f4, &[]).u32();
                    typed_call!(crate::magic::FAMILY, 0x0068_a7d0, crate::magic::methods::bstempeffectparticle_invoke_bs_sound_handle_set_position(e, crate::word_as(handle), crate::word_as(position)));
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(handle),crate::word_as(0u32)));
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                    );
                });
            }
        }
    }

    let shooter = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let mut limit_setting = None;
    if u8::from(typed_call!(
        super::FAMILY,
        0x0097_5300,
        super::process_lists::fn_00975300(e, crate::word_as(shooter))
    )) != 0
    {
        let shooter = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        if f64::from(typed_call!(
            crate::game_update::FAMILY,
            0x0045_cd80,
            crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(shooter))
        )) > zero
        {
            limit_setting = Some(SETTING_LIMIT_A);
        }
    }
    let limit_setting = match limit_setting {
        Some(setting) => setting,
        None => {
            let shooter = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            if u8::from(typed_call!(
                crate::dispatch::FAMILY,
                0x005d_e080,
                crate::dispatch::forward::tesscriptfunctions_forward_form_flag_test(
                    e,
                    crate::word_as(shooter)
                )
            )) != 0
            {
                SETTING_LIMIT_A
            } else {
                SETTING_LIMIT_B
            }
        }
    };
    let limit = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(limit_setting))
    );
    let limit = x87_quiet_bits(e.mem.u32(limit));
    // `TEST AH,0x44; JNP`: skipped only when equal to 0.0 (C3 alone).
    if x87_load32(limit) != zero {
        let age = f64::from(typed_call!(
            super::FAMILY,
            0x0088_5bd0,
            super::actor_p2_speed::float_d8(e, crate::word_as(this))
        ));
        // `FCOMPP` of the limit against the age, `TEST AH,0x5; JP`: on only when below.
        if x87_load32(limit) < age {
            let form = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let handler = e.mem.u32(DATA_HANDLER);
            if u8::from(typed_call!(
                crate::save::FAMILY,
                0x0046_9860,
                crate::save::refs::is_created_id(e, crate::word_as(handler), crate::word_as(form))
            )) != 0
            {
                typed_call!(
                    super::FAMILY,
                    0x009b_c8f0,
                    super::projectile::fn_009bc8f0(e, crate::word_as(this))
                );
            }
        }
    }
    if typed_call!(crate::cell_refs::FAMILY, 0x0044_4d00, crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 0x400u32); registers this, 0x400u32).u8() != 0
        && typed_call!(FAMILY, 0x009b_4440, attached_reference(e, this)) != 0
    {
        typed_call!(
            super::FAMILY,
            0x009b_f190,
            super::projectile::fn_009bf190(e, crate::word_as(this))
        );
        let attached = typed_call!(FAMILY, 0x009b_4440, attached_reference(e, this));
        let position = e.vcall(attached, 0x1f4, &[]).u32();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5830, crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(e, crate::word_as(this), crate::word_as(position)));
    }
    typed_call!(
        super::FAMILY,
        0x009c_3190,
        super::projectile::projectile_check_explosion(
            e,
            crate::word_as(this),
            crate::word_as(x87_quiet_bits(time.to_bits()))
        )
    );
}

// Typed from 009b4440
/// Unnamed in the engine map (`ECX` only): the word at `+0x100`.
pub fn attached_reference(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x100)
}

// Typed from 009b4460
// Translation incomplete: 009b4460 - the /GS cookie check (00ec408c) is not translated.
/// Unnamed in the engine map (`thiscall`, `RET 0x18`; an impact of a `GrenadeProjectile`):
/// while the array at `0x011f2250` holds 4 items, the node's rigid body (`0043b610`,
/// `006fa820`) that passes `00c8cce0` gets its vector (`00560d80`) multiplied (`multiply_vector`)
/// by `(f, f, f, 0)`, `f = (100 - the player's value 0x23) / 100.0 * 0.9 + 0.1`, and set
/// back (`00561690`). Then, with an empty impact list (`008256d0` on `+0x88`), when
/// `009c2c80` allows it and `Projectile::AddImpact` takes it: a set `target` whose slot
/// `+0x100` is true pushes the node (`TESHavokUtilities::AddVelocity` with the zero point
/// and 1); otherwise, at age 0.0 (`00885bd0`), `bounce` and the byte at `+0x90` set.
/// True then, false otherwise.
#[allow(clippy::too_many_arguments)]
pub fn grenade_impact(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    let p = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, COUNTED_ARRAY)) == 4 {
        let node = e.vcall(p, 0x1d0, &[]).u32();
        let collision = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b610,
            crate::dispatch::scene::collision_object(e, crate::word_as(node))
        )
        .addr();
        if collision != 0 {
            let body = typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
            );
            if body != 0 {
                e.with_stack(0x40, |e, frame| {
                    let word_slot = frame.addr();
                    let vector = frame.addr() + 0x10;
                    let word = typed_call!(crate::forms::FAMILY, 0x0051_7630, crate::forms::operations::query_object_proxy(e, crate::word_as(body)));
                    e.mem.set_u32(word_slot, word);
                    if typed_call!(crate::havok::FAMILY, 0x00c8_cce0, crate::havok::methods::bhkrigidbody_get_limit(e, crate::word_as(word_slot)); registers word_slot).u8() != 0 {
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
                        let mut factor = x87_quiet_bits(e.mem.u32(SCALE_FLOAT));
                        let player = e.mem.u32(PLAYER);
                        let owner = player + 0xa4;
                        let value = e.vcall(owner, 0x8, &args![0x23u32]).i32();
                        let rest = 0x64i32.wrapping_sub(value);
                        let hundred = f64::from_bits(e.mem.u64(HUNDRED));
                        let ratio = x87_div(f64::from(rest), hundred);
                        factor = x87_store32(x87_mul(ratio, x87_m32(factor)));
                        let tenth = f64::from_bits(e.mem.u64(TENTH));
                        factor = x87_store32(x87_add(x87_load32(factor), tenth));
                        let f = x87_quiet_bits(factor);
                        engine_core::typed_call!(crate::scene::FAMILY, 0x004b_4d50, crate::scene::unplaced_a_004::store_four_floats_raw(e, crate::word_as(vector), crate::word_as(f), crate::word_as(f), crate::word_as(f), crate::word_as(0.0f32.to_bits())));
                        let other = typed_call!(
                            crate::collision::FAMILY,
                            0x0056_0d80,
                            crate::collision::body::linear_velocity(e, crate::word_as(body))
                        )
                        .addr();
                        typed_call!(
                            FAMILY,
                            0x009b_4670,
                            multiply_vector(e, Ptr::new(vector), other)
                        );
                        typed_call!(
                            crate::havok::FAMILY,
                            0x0056_1690,
                            crate::havok::keyframe::object_set_linear_velocity(
                                e,
                                crate::word_as(body),
                                crate::word_as(vector)
                            )
                        );
                    }
                });
            }
        }
    }
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x88)
    ) {
        return false;
    }
    let shooter = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if u8::from(typed_call!(
        super::FAMILY,
        0x009c_2c80,
        super::projectile::fn_009c2c80(
            e,
            crate::word_as(target),
            crate::word_as(fourth),
            crate::word_as(this),
            crate::word_as(shooter)
        )
    )) == 0
    {
        return false;
    }
    if u8::from(typed_call!(
        super::FAMILY,
        0x009b_f5a0,
        super::projectile::projectile_add_impact(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(fourth),
            crate::word_as(fifth),
            crate::word_as(sixth)
        )
    )) == 0
    {
        return false;
    }
    if target != 0 && e.vcall(target, 0x100, &[]).u8() != 0 {
        let node = e.vcall(p, 0x1d0, &[]).u32();
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_b8d0,
            crate::env::velocity::change_linear(
                e,
                crate::word_as(node),
                crate::word_as(ZERO_POINT),
                true
            )
        );
    } else {
        let zero = f64::from_bits(e.mem.u64(ZERO));
        // `TEST AH,0x44; JP`: on only when C3 alone is set (equal to 0.0).
        if f64::from(typed_call!(
            super::FAMILY,
            0x0088_5bd0,
            super::actor_p2_speed::float_d8(e, crate::word_as(this))
        )) == zero
        {
            typed_call!(FAMILY, 0x009b_4740, bounce(e, this));
            e.mem.set_u8(p + 0x90, 1);
        }
    }
    true
}

// Typed from 009b4670
pub fn multiply_vector(e: &mut Engine, this: Ptr, other: u32) {
    let load = |e: &Engine, at: u32| -> engine_core::sse::Xmm {
        [
            f32::from_bits(e.mem.u32(at)),
            f32::from_bits(e.mem.u32(at + 4)),
            f32::from_bits(e.mem.u32(at + 8)),
            f32::from_bits(e.mem.u32(at + 12)),
        ]
    };
    let factor = load(e, other);
    let value = load(e, this.addr());
    let product = engine_core::sse::mulps(value, factor);
    for (lane, v) in (0u32..).zip(product.iter()) {
        e.mem
            .set_u32(this.addr().wrapping_add(4 * lane), v.to_bits());
    }
}

// Typed from 009b46c0
pub fn set_light(e: &mut Engine, this: Ptr) {
    let clear = typed_call!(crate::cell_refs::FAMILY, 0x0044_4d00, crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 0x200u32); registers this, 0x200u32).u8() == 0;
    let node = e.vcall(this.addr(), 0x1d0, &[]).u32();
    typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_26e0,
        crate::refr_3d::queries::tes_object_refr_set_light(
            e,
            crate::word_as(this),
            crate::word_as(node),
            crate::word_as(u32::from(clear))
        )
    );
}

// Typed from 009b4700
pub fn collision_step(e: &mut Engine, this: Ptr, first: u32, flag: u8) -> u8 {
    let result = e
        .call(PROJECTILE_COLLIDE, &args![this, first, u32::from(flag)])
        .u8();
    e.vcall(this.addr(), 0x30c, &[]);
    result
}

// Typed from 009b4740
pub fn bounce(e: &mut Engine, this: Ptr) -> bool {
    let p = this.addr();
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x88)
    ) {
        return true;
    }
    let node = e.vcall(p, 0x1d0, &[]).u32();
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x88));
    let impact = e.mem.u32(slot);
    let pause_owner = e.mem.u32(PAUSE_OWNER);
    if u8::from(typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(pause_owner))
    )) != 0
    {
        return true;
    }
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
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr() + 0x80;
        let at = |offset: u32| base - offset;
        let velocity = at(0x14);
        let rotation_point = at(0x20);
        let reflected = at(0x3c);
        let float = x87_store32(typed_call!(
            crate::task_queue::FAMILY,
            0x0087_ce50,
            crate::task_queue::interface::fn_0087ce50(e, crate::word_as(node))
        ));
        let scaled = e
            .call(POINT_SCALED, &args![impact + 0x10, at(0x48), float])
            .u32();
        let moved = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(impact + 0x4),
                crate::word_as(at(0x54)),
                crate::word_as(scaled)
            )
        )
        .addr();
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(moved))
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(rotation_point),
                crate::word_as(0.0f32.to_bits()),
                0u8,
                0u8
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(rotation_point))
        );
        for word in 0..3 {
            let value = e.mem.u32(ZERO_POINT + 4 * word);
            e.mem.set_u32(velocity + 4 * word, value);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, reflected));
        let rotate = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f50,
            crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                e,
                crate::word_as(rotate),
                1u32,
                crate::word_as(reflected)
            )
        );
        let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(
                e,
                crate::word_as(reflected),
                crate::word_as(minus_one)
            )
        );
        { let arg0 = reflected; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        { let arg0 = impact + 0x10; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        let dot = x87_store32(f64::from(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, impact + 0x10, reflected)
        )));
        let along = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(at(0x60)),
                crate::word_as(x87_quiet_bits(dot)),
                crate::word_as(impact + 0x10)
            )
        )
        .addr();
        let difference = e
            .call(POINT_SUBTRACT, &args![along, at(0x6c), reflected])
            .u32();
        let two = x87_quiet_bits(e.mem.u32(TWO_FLOAT));
        typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(at(0x30)),
                crate::word_as(two),
                crate::word_as(difference)
            )
        );
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(reflected),
                crate::word_as(at(0x78)),
                crate::word_as(at(0x30))
            )
        )
        .addr();
        let words = e.mem.bytes(sum, 0xc);
        e.mem.write(velocity, &words);
        let shooter = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let speed = x87_store32(typed_call!(
            crate::pathing::FAMILY,
            0x0069_ef80,
            crate::pathing::search::request_radius(e, crate::word_as(shooter))
        ));
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(velocity), crate::word_as(speed))
        );
        let zero = f64::from_bits(e.mem.u64(ZERO));
        let shooter = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        if f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x006d_2c20,
            crate::pathing::pathfind_accessors::min_distance(e, crate::word_as(shooter))
        )) > zero
        {
            let shooter = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            let extra = x87_store32(f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x006d_2c20,
                crate::pathing::pathfind_accessors::min_distance(e, crate::word_as(shooter))
            )));
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(e, crate::word_as(velocity), crate::word_as(extra))
            );
        }
        engine_core::typed_call!(crate::env::FAMILY, 0x0062_b8d0, crate::env::velocity::change_linear(e,crate::word_as(node),crate::word_as(velocity),true));
    });
    true
}

/// Two points of three words each, kept in a stack block as the code's by-value
/// arguments: their addresses.
fn by_value_points(e: &mut Engine, words: [u32; 6], f: impl FnOnce(&mut Engine, u32, u32)) {
    e.with_stack(0x18, |e, block| {
        for (i, w) in (0u32..).zip(words.iter()) {
            e.mem.set_u32(block.addr().wrapping_add(4 * i), *w);
        }
        f(e, block.addr(), block.addr() + 0xc);
    });
}

// Typed from 009b4950
pub fn contact_callback(e: &mut Engine, this: Ptr, contact: u32) {
    let reference_of = |e: &mut Engine, collidable: u32| -> (u32, u32) {
        let word = typed_call!(
            crate::havok::FAMILY,
            0x0062_4020,
            crate::havok::collision_listener::collidable_root(e, crate::word_as(collidable))
        );
        let object = typed_call!(
            crate::forms::FAMILY,
            0x004b_59f0,
            crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(word))
        );
        let owner = if object != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004b_5a20,
                crate::forms::operations::cast_collision_property(e, crate::word_as(object))
            )
        } else {
            0
        };
        let node = if owner != 0 {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, owner))
        } else {
            0
        };
        let reference = if node != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0056_f930,
                crate::scene::helpers::reference_for_3d(e, crate::word_as(node))
            )
        } else {
            0
        };
        (object, reference)
    };
    let first = e.mem.u32(contact);
    let (first_object, first_reference) = reference_of(e, first);
    let second = e.mem.u32(contact + 0x4);
    let (second_object, second_reference) = reference_of(e, second);
    e.with_stack(0x18, |e, points| {
        let one = points.addr();
        let two = points.addr() + 0xc;
        for word in 0..3 {
            let value = e.mem.u32(ZERO_POINT + 4 * word);
            e.mem.set_u32(one + 4 * word, value);
            e.mem.set_u32(two + 4 * word, value);
        }
        let mut hit = 0u32;
        let mut word_a = 0u32;
        let mut word_b = 0xffff_ffffu32;
        if first_reference != 0 && e.vcall(first_reference, 0x224, &[]).u8() != 0 {
            hit = second_reference;
            let shape = e.mem.u32(contact + 0x10);
            let from = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, shape));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(one), crate::word_as(from))
            );
            let shape = e.mem.u32(contact + 0x10);
            let from = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(shape))
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(two), crate::word_as(from))
            );
            let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(e, crate::word_as(two), crate::word_as(minus_one))
            );
            let collidable = e.mem.u32(contact + 0x4);
            word_a = typed_call!(
                crate::havok::FAMILY,
                0x0062_4020,
                crate::havok::collision_listener::collidable_root(e, crate::word_as(collidable))
            );
            let collidable = e.mem.u32(contact + 0x4);
            word_b = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, collidable));
        } else if second_reference != 0 && e.vcall(second_reference, 0x224, &[]).u8() != 0 {
            hit = first_reference;
            let shape = e.mem.u32(contact + 0x10);
            let from = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(shape))
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(one), crate::word_as(from))
            );
            let shape = e.mem.u32(contact + 0x10);
            let from = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(shape))
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(two), crate::word_as(from))
            );
            let collidable = e.mem.u32(contact);
            word_a = typed_call!(
                crate::havok::FAMILY,
                0x0062_4020,
                crate::havok::collision_listener::collidable_root(e, crate::word_as(collidable))
            );
            let collidable = e.mem.u32(contact);
            word_b = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, collidable));
        }
        e.vcall(
            this.addr(),
            0x32c,
            &args![hit, one, two, word_a, word_b, 0x24u32],
        );
        if hit != 0 && e.vcall(hit, 0x100, &[]).u8() != 0 && first_object != 0 && second_object != 0
        {
            e.mem.set_u32(contact + 0x20, 1);
        }
    });
}

// Typed from 009b4bf0
#[allow(clippy::too_many_arguments)]
pub fn contact_report(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    first_x: u32,
    first_y: u32,
    first_z: u32,
    second_x: u32,
    second_y: u32,
    second_z: u32,
) {
    if object == 0
        || typed_call!(
            crate::magic::FAMILY,
            0x0081_0660,
            crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(object))
        ) == 0
    {
        return;
    }
    let node = typed_call!(
        crate::magic::FAMILY,
        0x0081_0660,
        crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(object))
    );
    let reference = typed_call!(
        crate::scene::FAMILY,
        0x0056_f930,
        crate::scene::helpers::reference_for_3d(e, crate::word_as(node))
    );
    let shape = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1a90,
        crate::havok::camera_caster::contact_shape(e, crate::word_as(object))
    );
    let word = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(shape))
    )
    .addr();
    by_value_points(
        e,
        [first_x, first_y, first_z, second_x, second_y, second_z],
        |e, first, second| {
            e.vcall(
                this.addr(),
                0x32c,
                &args![reference, first, second, word, 0xffff_ffffu32, 0x24u32],
            );
        },
    );
}

// Typed from 009b4c70
pub fn set_motion_when_asked(e: &mut Engine, this: Ptr) {
    let shooter = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let mut set = u8::from(typed_call!(
        crate::dispatch::FAMILY,
        0x005d_e080,
        crate::dispatch::forward::tesscriptfunctions_forward_form_flag_test(
            e,
            crate::word_as(shooter)
        )
    )) != 0;
    if !set {
        let shooter = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        if u8::from(typed_call!(
            super::FAMILY,
            0x0097_5300,
            super::process_lists::fn_00975300(e, crate::word_as(shooter))
        )) != 0
        {
            let zero = f64::from_bits(e.mem.u64(ZERO));
            let shooter = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            set = f64::from(typed_call!(
                crate::game_update::FAMILY,
                0x0045_cd80,
                crate::game_update::tes_settings::world_space_water_height(
                    e,
                    crate::word_as(shooter)
                )
            )) > zero;
        }
    }
    if set {
        let node = e.vcall(this.addr(), 0x1d0, &[]).u32();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(node),
                crate::word_as(5u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 009b4d10
pub fn init_load_byte(e: &mut Engine, this: Ptr, buffer: u32) {
    typed_call!(
        super::FAMILY,
        0x009c_58e0,
        super::projectile::fn_009c58e0(e, crate::word_as(this), crate::word_as(buffer))
    );
    e.mem.set_u8(this.addr() + 0x150, 0);
}
