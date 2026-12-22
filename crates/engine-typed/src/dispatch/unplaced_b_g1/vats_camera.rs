//! VATS target/camera, projectile load-init, active-effect purge, menu-topic, list sort, and
//! save-manager initialization routines (`008001b0`..`0084fc70`).

use crate::interface::menutopic::MenuTopic;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::super::components::component_element;
use super::super::FAMILY;
use engine_core::typed::leaf;

const TIMER_OBJECT: u32 = 0x011f_6394;
const ON_IDLE_MESSAGE: u32 = 0x0107_8dd4;
const CLEAR_MESSAGE: u32 = 0x0107_8df4;
const ACTOR_MESSAGE: u32 = 0x0107_8e10;
const NO_ACTOR_MESSAGE: u32 = 0x0107_8e44;
const LIST_FULL_MESSAGE: u32 = 0x0107_8e78;

const FADE_SECOND_SETTING: u32 = 0x011d_b694;
const TARGET_DURATION: u32 = 0x011d_b6d8;
const SCAN_LIMIT: u32 = 0x011d_b6e4;
const GLOW_FIRST_SETTING: u32 = 0x011d_b714;
const GLOW_SECOND_SETTING: u32 = 0x011d_b720;
const TARGET_STRENGTH: u32 = 0x011d_b750;
const SCAN_INTERVAL: u32 = 0x011d_b75c;
const GLOW_LEVEL_SETTING: u32 = 0x011d_b778;
const SCAN_GLOW_SETTING: u32 = 0x011d_b79c;
const FADE_FIRST_SETTING: u32 = 0x011d_b7b4;
const BEAM_SETTING: u32 = 0x011d_1758;
const TOPIC_LEVEL_SETTING: u32 = 0x011d_0dc8;

const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const ONE_DOUBLE: u32 = 0x0101_2070;
const HALF_DOUBLE: u32 = 0x0101_1588;
const EFFECT_DURATION: u32 = 0x0101_e2bc;
const NAME_SEPARATOR: u32 = 0x0101_2630;
const SKIN_RTTI: u32 = 0x011f_49d8;
const PLAYER: u32 = 0x011d_ea3c;
const SAVE_LOAD_OBJECT: u32 = 0x011d_e134;
const SAVE_OPTION: u32 = 0x0107_fabc;
const SAVE_CALLBACK: u32 = 0x0085_27d0;

const SHADER_ON: u32 = 0x0120_07fc;
const FADE_PROGRESS: u32 = 0x0120_1f2c;
const FADE_COLOR: u32 = 0x0120_1f30;
const FADE_HELD: u32 = 0x0120_1f40;
const FADE_TEXTURE: u32 = 0x0120_1f44;
const FADE_FIRST: u32 = 0x011a_e614;
const FADE_SECOND: u32 = 0x011a_e618;
const GLOW_TEXTURE: u32 = 0x0120_0818;
const SCAN_WIDTH: u32 = 0x0120_07f0;
const SCAN_GLOW: u32 = 0x011a_e5f8;
const SCAN_PROGRESS: u32 = 0x0120_07f4;
const SCAN_FLAG: u32 = 0x0120_07f8;
const GLOW_OFFSET: u32 = 0x0120_07e8;
const GLOW_HELD: u32 = 0x0120_0810;
const GLOW_COLOR: u32 = 0x0120_0800;
const GLOW_FIRST: u32 = 0x011a_e5ec;
const GLOW_SECOND: u32 = 0x011a_e5e8;
const GLOW_PROGRESS: u32 = 0x011a_e5fc;
const GLOW_LEVEL: u32 = 0x011a_e5f0;
const GLOW_SCALE: u32 = 0x011a_e5f4;
const GLOW_FLAG: u32 = 0x0120_07ec;

// Overridable or still-untyped callees called by address.
const OVERRIDE_LOCK: u32 = 0x004a_0370;
const OVERRIDE_UNLOCK: u32 = 0x004a_03c0;
const OVERRIDE_SWITCH: u32 = 0x004f_15a0;
const OVERRIDE_REPORT: u32 = 0x005b_5e40;
const OVERRIDE_SET_BODY_PART_ENABLED: u32 = 0x005e_4810;
const OVERRIDE_TOPIC_GET_OWNER: u32 = 0x0061_a310;

fn vats_setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let slot = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, setting)
    );
    x87_quiet_bits(e.mem.u32(slot))
}

fn vats_delete_effect(e: &mut Engine, at: u32, array: u32, index: u32) {
    let field = at.wrapping_add(index.wrapping_mul(4)).wrapping_add(array);
    let effect = e.mem.u32(field);
    if effect != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4410,
            crate::cell_refs::destroy::scalar_deleting_destructor_9(e, Ptr::new(effect), 1u32)
        );
    }
    e.mem.set_u32(field, 0);
}

fn vats_switches_parts(e: &Engine, at: u32, flag: u8, mode: u32) -> bool {
    ((e.mem.u8(at + 0x129) != 0 && e.mem.u8(at + 0x2b4) == 0) || flag != 0) && mode != 1
}

fn vats_body_part_node(e: &mut Engine, object: u32, key_slot: u32) -> u32 {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, object)
    );
    let data = e.vcall(base, 0x180, &[]).u32();
    let key = e.mem.u32(key_slot);
    let part = typed_call!(
        crate::forms::FAMILY,
        0x005e_50f0,
        crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
            e,
            Ptr::new(data),
            key as i32
        )
    );
    if part == 0 {
        return 0;
    }
    let root = e.vcall(object, 0x1d0, &[]).u32();
    let name = typed_call!(
        crate::ai_queries::FAMILY,
        0x007f_a950,
        crate::ai_queries::queries::held_package(e, part)
    );
    e.with_stack(4, |e, local| {
        let made = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(e, local, name)
        );
        let node = e.vcall(root, 0x9c, &args![made]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, local)
        );
        node
    })
}

fn vats_system_color_1(e: &mut Engine) -> [u32; 4] {
    e.with_stack(0x10, |e, color| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(e, color.addr(), 0.0, 0.0, 0.0, 0.0)
        );
        let manager = typed_call!(
            crate::interface::FAMILY,
            0x0071_8b60,
            crate::interface::operations::system_color_manager_get_instance(e)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_9060,
            crate::interface::operations::system_color_manager_get_color(e, manager, 1u32, color)
        );
        let at = color.addr();
        [
            e.mem.u32(at),
            e.mem.u32(at + 4),
            e.mem.u32(at + 8),
            e.mem.u32(at + 12),
        ]
    })
}

fn vats_walk_skins(e: &mut Engine, root: u32, other: u8, mut found: impl FnMut(&mut Engine, u32)) {
    let mut i = 0u32;
    while i < u32::from(typed_call!(
        FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, Ptr::new(root))
    )) {
        let child = typed_call!(
            FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, Ptr::new(root), i)
        )
        .addr();
        if child != 0 {
            if typed_call!(
                crate::animation::FAMILY,
                0x0049_10d0,
                crate::animation::anim_object::find_skinned_node(e, Ptr::new(child))
            ) {
                let list = e.vcall(child, 0xc, &[]).u32();
                let mut geometry = e.vcall(child, 0x18, &[]).u32();
                let mut j = 0u32;
                loop {
                    if geometry == 0
                        && (list == 0
                            || j >= u32::from(typed_call!(
                                FAMILY,
                                0x0043_b480,
                                crate::dispatch::scene::child_count(e, Ptr::new(list))
                            )))
                    {
                        break;
                    }
                    if list != 0 {
                        let slot = typed_call!(
                            FAMILY,
                            0x0043_b4a0,
                            crate::dispatch::scene::child(e, Ptr::new(list), j)
                        )
                        .addr();
                        geometry = if slot != 0 {
                            let next = typed_call!(
                                FAMILY,
                                0x0043_b4a0,
                                crate::dispatch::scene::child(e, Ptr::new(list), j)
                            )
                            .addr();
                            e.vcall(next, 0x18, &[]).u32()
                        } else {
                            0
                        };
                        j = j.wrapping_add(1);
                    }
                    let skin = if geometry != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_fad0,
                            crate::cell_refs::operations::ni_pointer_address_of_offset(
                                e,
                                Ptr::new(geometry)
                            )
                        )
                        .addr()
                    } else {
                        0
                    };
                    let instance = typed_call!(
                        FAMILY,
                        0x0065_3270,
                        crate::dispatch::scene::cast_if(e, SKIN_RTTI, skin)
                    );
                    if instance != 0 {
                        found(e, instance);
                    }
                    geometry = 0;
                }
            } else {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(e, Ptr::new(child), other)
                );
            }
        }
        i = i.wrapping_add(1);
    }
}

fn projectile_node_filter(e: &mut Engine, node: u32, out: u32) -> u32 {
    let collision = typed_call!(
        crate::forms::FAMILY,
        0x004b_5260,
        crate::forms::impact_records::find_first_collision_object(e, Ptr::new(node))
    );
    let object = if collision != 0 {
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, Ptr::new(collision))
        )
    } else {
        0
    };
    if object != 0 {
        let source = typed_call!(
            FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, Ptr::new(object), Ptr::new(out))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, source)
        )
    } else {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_be10,
            crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
        )
    }
}

// Typed from 008001b0
/// Destructs the VATS target/effect manager: clears its 16 effect pairs and target slots,
/// releases held pointers at +8/+0x114/+0x2C4/+0x2CC, and runs member/array destructors.
pub fn vats_manager_destruct(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at + 4, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(at + 8), Ptr::new(0))
    );
    for i in 0..0x10u32 {
        e.mem.set_u32(at + 0x1bc + i * 4, 0);
        e.mem.set_u32(at + 0x1fc + i * 4, 0);
        for array in [0x16cu32, 0x12c] {
            if e.mem.u32(at + array + i * 4) != 0 {
                vats_delete_effect(e, at, array, i);
            } else {
                e.mem.set_u32(at + array + i * 4, 0);
            }
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(at + 0x2c4), Ptr::new(0))
    );
    typed_call!(
        FAMILY,
        0x0080_0ed0,
        crate::dispatch::object_callbacks::update_set_pointer(e, this); inline);
    for offset in [0x2ccu32, 0x2c4, 0x114] {
        typed_call!(
            FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, Ptr::new(at + offset))
        );
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(at + 0x14),
            8u32,
            0x20i32,
            0x0080_0190u32
        )
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x0080_0190,
        crate::pathing::path_messages::actor_pathing_message_destruct(e, Ptr::new(at + 4))
    );
}

// Typed from 00800370
/// Advances the VATS effect manager per-frame idle state, wave/scan timers, and occlusion queries.
pub fn vats_manager_on_idle(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 8)) == 0 {
        e.mem.set_u8(at + 0x2b4, 0);
        e.mem.set_u8(at + 0x2b5, 0);
        return;
    }
    let ticks = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, Ptr::new(TIMER_OBJECT))
    );
    let now = x87_store32(f64::from(ticks));
    if e.mem.u8(at + 0x2b4) != 0 {
        typed_call!(
            FAMILY,
            0x0080_0900,
            crate::dispatch::object_callbacks::update_offset(e, this, now)
        );
    } else {
        if e.mem.u8(at + 0x284) != 0 {
            typed_call!(FAMILY, 0x0080_0870, vats_scan_update(e, this, now));
        } else {
            let start = x87_load32(e.mem.u32(at + 0x294));
            if start < x87_load32(now) {
                typed_call!(
                    FAMILY,
                    0x0080_06b0,
                    crate::dispatch::runtime_objects::update_timer_read_2(e, this)
                );
            }
        }
        typed_call!(
            FAMILY,
            0x0080_07b0,
            crate::dispatch::runtime_objects::update_wave(e, this, now)
        );
        if e.mem.u32(at) == 1 && e.mem.u32(at + 0x10) != 0xffff_ffff {
            typed_call!(
                FAMILY,
                0x0080_0820,
                crate::dispatch::runtime_objects::update_wave_2(e, this, now)
            );
        }
    }
    if e.mem.u8(at + 0x298) != 0 {
        typed_call!(
            FAMILY,
            0x0080_0740,
            crate::dispatch::object_callbacks::initialize_offset(e, this, now)
        );
    }
    let object = e.mem.u32(at + 4);
    if object != 0 && e.vcall(object, 0x22c, &args![0u32]).bool() {
        typed_call!(
            FAMILY,
            0x0080_0ac0,
            vats_set_target(e, this, 0u32, 0xffff_ffffu32, 0u8)
        );
    }
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words ON_IDLE_MESSAGE);
    for i in 0..0x10u32 {
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 8)) == 0
            || e.mem.u32(at + 0x16c + i * 4) == 0
            || e.mem.u32(at + 0x12c + i * 4) == 0
        {
            continue;
        }
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        e.call(OVERRIDE_LOCK, &args![lock]);
        e.with_stack(8, |e, words| {
            let first = words.addr() + 4;
            let second = words.addr();
            let effect = e.mem.u32(at + 0x16c + i * 4);
            if typed_call!(
                crate::multibound::FAMILY,
                0x00c4_edf0,
                crate::multibound::portals::query_status(e, Ptr::new(effect), Ptr::new(first), 1u8)
            ) == 0
            {
                return;
            }
            let effect = e.mem.u32(at + 0x12c + i * 4);
            if typed_call!(
                crate::multibound::FAMILY,
                0x00c4_edf0,
                crate::multibound::portals::query_status(
                    e,
                    Ptr::new(effect),
                    Ptr::new(second),
                    1u8
                )
            ) == 0
            {
                return;
            }
            if e.mem.u8(at + 0x1ac + i) != 0 {
                return;
            }
            for array in [0x16cu32, 0x12c] {
                vats_delete_effect(e, at, array, i);
            }
            e.mem.set_u8(at + 0x1ac + i, 1);
            e.mem.set_u8(at + 0x119 + i, 0);
            let value = e.mem.u32(first);
            e.mem.set_u32(at + 0x1bc + i * 4, value);
            let scaled = e.mem.u32(second).wrapping_mul(e.mem.u32(at + 0x2c8));
            e.mem.set_u32(at + 0x1fc + i * 4, scaled);
        });
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        e.call(OVERRIDE_UNLOCK, &args![lock]);
    }
}

// Typed from 00800870
/// Advances the VATS scan progress at +0x28C and schedules the next scan time when it passes the limit.
pub fn vats_scan_update(e: &mut Engine, this: Ptr, now: u32) {
    let at = this.addr();
    let elapsed = x87_store32(x87_sub(x87_load32(now), x87_m32(e.mem.u32(at + 0x288))));
    let progress = x87_div(x87_load32(elapsed), x87_m32(e.mem.u32(at + 0x290)));
    e.mem.set_u32(at + 0x28c, x87_store32(progress));
    let limit_slot = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, SCAN_LIMIT)
    );
    let limit = x87_add(x87_load32(e.mem.u32(limit_slot)), e.mem.f64(ONE_DOUBLE));
    if x87_load32(e.mem.u32(at + 0x28c)) > limit {
        e.mem.set_u8(at + 0x284, 0);
        let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
        let modulus = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, Ptr::new(SCAN_INTERVAL))
        );
        let remainder = random.wrapping_rem(e.mem.i32(modulus));
        let next = x87_add(f64::from(remainder), x87_m32(now));
        e.mem.set_u32(at + 0x294, x87_store32(next));
    }
}

// Typed from 00800a00
/// Writes the visibility ratio for body-part slot `index` to `out`, or `-1.0` when not ready.
pub fn vats_visibility_ratio(e: &mut Engine, this: Ptr, index: u32, out: u32) -> bool {
    let at = this.addr();
    if e.mem.u8(at.wrapping_add(index).wrapping_add(0x1ac)) == 0 {
        let minus_one = e.mem.u32(MINUS_ONE_FLOAT);
        e.mem.set_u32(out, x87_quiet_bits(minus_one));
        return false;
    }
    let slot = at.wrapping_add(index.wrapping_mul(4));
    let count = e.mem.u32(slot + 0x1bc);
    let ratio = if count != 0 {
        x87_div(
            f64::from(e.mem.u32(slot + 0x1fc)),
            f64::from(e.mem.u32(slot + 0x1bc)),
        )
    } else {
        0.0
    };
    e.mem.set_u32(out, x87_store32(ratio));
    true
}

// Typed from 00800a90
/// Clears the active VATS highlight flag at +0x118 after logging the clear message.
pub fn vats_clear_flag(e: &mut Engine, this: Ptr) {
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words CLEAR_MESSAGE);
    e.mem.set_u8(this.addr() + 0x118, 0);
}

// Typed from 00800ac0
/// Selects `actor` and body-part `index` in the VATS effect manager, resetting occlusion queries.
pub fn vats_set_target(e: &mut Engine, this: Ptr, actor: u32, index: u32, flag: u8) {
    let at = this.addr();
    if actor == 0 {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words NO_ACTOR_MESSAGE);
    } else if flag != 0 {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words ACTOR_MESSAGE, actor, index);
    }
    let root = if actor != 0 {
        e.vcall(actor, 0x1d0, &[]).u32()
    } else {
        0
    };
    e.mem.set_u32(at + 0x240, 0);
    if root != typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 8))
        && e.mem.u8(at + 0x2b4) != 0
    {
        e.mem.set_u8(at + 0x2b4, 0);
        e.mem.set_u8(at + 0x2b5, 0);
    }
    if e.mem.u8(at + 0x129) != 0 && e.mem.u8(at + 0x2b4) == 0 && actor != 0 {
        let root = e.vcall(actor, 0x1d0, &[]).u32();
        if root == typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 8)) {
            let strength = vats_setting_bits(e, TARGET_STRENGTH);
            let duration = vats_setting_bits(e, TARGET_DURATION);
            typed_call!(
                FAMILY,
                0x0080_0650,
                crate::dispatch::runtime_objects::update_timer_read(
                    e, this, duration, strength, 1u32
                ); inline);
        }
    }
    e.mem.set_u8(at + 0x118, flag);
    if e.mem.u8(at + 0x118) != 0 {
        e.mem.set_u8(at.wrapping_add(index).wrapping_add(0x119), 1);
    }
    e.mem.set_u32(at + 0x23c, index);
    e.mem.set_u32(at + 4, actor);
    let root = if actor != 0 {
        e.vcall(actor, 0x1d0, &[]).u32()
    } else {
        0
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(at + 8), Ptr::new(root))
    );
    e.mem.set_u8(at.wrapping_add(index).wrapping_add(0x119), 0);
    e.mem.set_u8(at.wrapping_add(index).wrapping_add(0x1ac), 0);
    if index != 0xffff_ffff {
        if e.mem.u32(at.wrapping_add(index.wrapping_mul(4)) + 0x16c) != 0 {
            vats_delete_effect(e, at, 0x16c, index);
        }
        if e.mem.u32(at.wrapping_add(index.wrapping_mul(4)) + 0x12c) != 0 {
            vats_delete_effect(e, at, 0x12c, index);
        }
    }
}

// Typed from 00800d50
/// Appends `actor` and its 3D root to the VATS target slot list (max 31 entries) and clears flag 0x31.
pub fn vats_add_actor(e: &mut Engine, this: Ptr, actor: Ptr) {
    let at = this.addr();
    e.mem.set_u8(at + 0x2b4, 0);
    let mut i = 0i32;
    while i < e.mem.i32(at + 0xc) {
        if e.mem
            .u32(at.wrapping_add((i as u32).wrapping_mul(8)) + 0x14)
            == actor.addr()
        {
            return;
        }
        i += 1;
    }
    if e.mem.i32(at + 0xc).wrapping_add(1) >= 0x20 {
        e.call(OVERRIDE_REPORT, &args![LIST_FULL_MESSAGE]);
        return;
    }
    let count = e.mem.u32(at + 0xc);
    e.mem
        .set_u32(at.wrapping_add(count.wrapping_mul(8)) + 0x14, actor.addr());
    let root = e.vcall(actor.addr(), 0x1d0, &[]).u32();
    let count = e.mem.u32(at + 0xc);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            Ptr::new(at.wrapping_add(count.wrapping_mul(8)) + 0x18),
            Ptr::new(root)
        )
    );
    let count = e.mem.u32(at + 0xc).wrapping_add(1);
    e.mem.set_u32(at + 0xc, count);
    if e.mem.u32(at + 4) == 0 {
        e.mem.set_u32(at + 4, actor.addr());
        let root = e.vcall(actor.addr(), 0x1d0, &[]).u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, Ptr::new(at + 8), Ptr::new(root))
        );
    }
    let count = e.mem.u32(at + 0xc);
    let root = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, at.wrapping_add(count.wrapping_mul(8)) + 0x18)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_91a0,
        crate::shader::base_property::set_tree_flag(e, root, 0x31u32, 0u32)
    );
}

// Typed from 00800e50
/// Selects `actor`'s index in the VATS target list at +0x10, adding it first if not present.
pub fn vats_select_actor(e: &mut Engine, this: Ptr, actor: Ptr) {
    let at = this.addr();
    let mut found = -1i32;
    let mut i = 0i32;
    while i < e.mem.i32(at + 0xc) {
        if e.mem
            .u32(at.wrapping_add((i as u32).wrapping_mul(8)) + 0x14)
            == actor.addr()
        {
            found = i;
        }
        i += 1;
    }
    if found != -1 {
        e.mem.set_u32(at + 0x10, found as u32);
    } else if e.mem.i32(at + 0xc) < 0x20 {
        let count = e.mem.u32(at + 0xc);
        e.mem.set_u32(at + 0x10, count);
        typed_call!(FAMILY, 0x0080_0d50, vats_add_actor(e, this, actor));
    }
}

// Typed from 00801450
/// Accumulates and draws the active VATS target actor and selected body parts into the shader pass.
pub fn vats_draw_target(e: &mut Engine, this: Ptr, flag: u8, mode: u32) {
    let at = this.addr();
    if e.mem.u32(at + 4) == 0 {
        return;
    }
    if vats_switches_parts(e, at, flag, mode) {
        typed_call!(FAMILY, 0x0080_1da0, vats_hide_other_parts(e, this));
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let source = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let actor = e.mem.u32(at + 4);
    let accumulator = typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, Ptr::new(source))
    );
    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0x2cc));
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(e, accumulator, Ptr::new(held))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004f_b0b0,
        crate::forms::bgs_explosion::set_word_90(e, accumulator, 1u32)
    );
    let list = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, Ptr::new(source))
    );
    let mut process = 0;
    let mut node = 0;
    if e.vcall(e.mem.u32(at + 4), 0x100, &[]).bool() {
        process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    }
    if process != 0 {
        let key = e.vcall(actor, 0x1e8, &[]).u32();
        node = e.vcall(process, 0x190, &args![key]).u32();
    }
    if (e.mem.u32(at + 0x23c) == 0xe || mode == 1)
        && e.vcall(e.mem.u32(at + 4), 0x100, &[]).bool()
        && (e.mem.u8(at + 0x2b4) == 0 || flag != 0)
        && node != 0
        && process != 0
    {
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_bee0,
            crate::shader::shader_util::accumulate_scene(e, list, node, accumulator)
        );
    }
    if e.mem.u32(at + 0x23c) != 0xe || mode == 1 {
        let mut restore = false;
        if node != 0 {
            restore = !typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, node)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, Ptr::new(node), 1u8)
            );
        }
        let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 8));
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_bee0,
            crate::shader::shader_util::accumulate_scene(e, list, root, accumulator)
        );
        if e.vcall(e.mem.u32(at + 4), 0x100, &[]).bool() {
            let object = e.mem.u32(at + 4);
            let key_slot = at + 0x23c;
            let part = vats_body_part_node(e, object, key_slot);
            if part != 0 {
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_bee0,
                    crate::shader::shader_util::accumulate_scene(e, list, part, accumulator)
                );
            }
            if e.mem.i32(at + 0x240) > 0 {
                let mut i = 0i32;
                while i < e.mem.i32(at + 0x240) {
                    let key_slot = at.wrapping_add((i as u32).wrapping_mul(4)) + 0x244;
                    let part = vats_body_part_node(e, object, key_slot);
                    if part != 0 {
                        typed_call!(
                            crate::shader::FAMILY,
                            0x00b6_bee0,
                            crate::shader::shader_util::accumulate_scene(
                                e,
                                list,
                                part,
                                accumulator
                            )
                        );
                    }
                    i += 1;
                }
            }
        }
        if node != 0 && restore {
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, Ptr::new(node), 0u8)
            );
        }
    }
    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0x2cc));
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_c0d0,
        crate::draw::drivers::scene_draw(e, list, Ptr::new(held));
        words list, held;
        unused 0u32
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(e, accumulator, Ptr::new(0))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004f_b0b0,
        crate::forms::bgs_explosion::set_word_90(e, accumulator, 0u32)
    );
    if vats_switches_parts(e, at, flag, mode) {
        typed_call!(FAMILY, 0x0080_22c0, vats_restore_parts(e, this));
    }
}

// Typed from 00801880
/// Accumulates and draws every actor in the VATS target slot list, marking the selected slot with flag 0x31.
pub fn vats_draw_list(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if e.mem.i32(at + 0xc) <= 0 {
        return;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let source = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let _actor = e.mem.u32(at + 4);
    let accumulator = typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, Ptr::new(source))
    );
    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0x2cc));
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(e, accumulator, Ptr::new(held))
    );
    let list = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, Ptr::new(source))
    );
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_9bb0,
        crate::draw::packet::hand_camera(e, object, list)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(e, accumulator, list)
    );
    let value = typed_call!(
        crate::draw::FAMILY,
        0x0045_bbe0,
        crate::draw::packet::camera_port(e, list)
    );
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_94a0,
        crate::culling::process::set_frustum(e, Ptr::new(accumulator.addr()), Ptr::new(value))
    );
    let mut selected = None;
    let mut i = 0i32;
    while i < e.mem.i32(at + 0xc) {
        let root = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, at.wrapping_add((i as u32).wrapping_mul(8)) + 0x18)
        );
        if i == e.mem.i32(at + 0x10) {
            typed_call!(
                crate::shader::FAMILY,
                0x00ba_91a0,
                crate::shader::base_property::set_tree_flag(e, root, 0x31u32, 1u32)
            );
            selected = Some(root);
        }
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_bee0,
            crate::shader::shader_util::accumulate_scene(e, list, root, accumulator)
        );
        i += 1;
    }
    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0x2cc));
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_c0d0,
        crate::draw::drivers::scene_draw(e, list, Ptr::new(held));
        words list, held;
        unused 0u32
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(e, accumulator, Ptr::new(0))
    );
    if let Some(root) = selected {
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_91a0,
            crate::shader::base_property::set_tree_flag(e, root, 0x31u32, 0u32)
        );
    }
}

// Typed from 00801ad0
/// Configures the VATS fade image-space shader globals and enables image-space effect 0xB.
pub fn vats_apply_fade_shader(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    texture: u32,
    _unused_3: u32,
    _unused_4: u8,
) {
    let at = this.addr();
    let color = vats_system_color_1(e);
    let value = e.mem.u32(at + 0x2bc);
    e.mem.set_u32(FADE_PROGRESS, x87_quiet_bits(value));
    let value = vats_setting_bits(e, FADE_FIRST_SETTING);
    e.mem.set_u32(FADE_FIRST, value);
    let value = vats_setting_bits(e, FADE_SECOND_SETTING);
    e.mem.set_u32(FADE_SECOND, value);
    for (i, &word) in (0u32..).zip(&color) {
        e.mem.set_u32(FADE_COLOR + 4 * i, word);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, Ptr::new(FADE_HELD), Ptr::new(at + 0x2c4))
    );
    let image = typed_call!(
        crate::scene::FAMILY,
        0x004b_c320,
        crate::scene::helpers::rendered_texture(e, Ptr::new(texture), 0u32)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(FADE_TEXTURE), Ptr::new(image))
    );
    let second = component_element(e, 0xb);
    e.call(OVERRIDE_SWITCH, &args![second, 1u32]);
}

// Typed from 00801bb0
/// Configures the VATS glow image-space shader globals (including scan/pulse modulation) and enables effect 0xA.
pub fn vats_apply_glow_shader(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    texture: u32,
    _unused_3: u32,
    flag: u8,
) {
    let at = this.addr();
    let color = vats_system_color_1(e);
    e.mem.set_u32(SHADER_ON, 1);
    let first = component_element(e, 0xa);
    e.call(OVERRIDE_SWITCH, &args![first, 1u32]);
    let image = typed_call!(
        crate::scene::FAMILY,
        0x004b_c320,
        crate::scene::helpers::rendered_texture(e, Ptr::new(texture), 0u32)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(GLOW_TEXTURE), Ptr::new(image))
    );
    if e.mem.u8(at + 0x284) != 0 {
        let value = vats_setting_bits(e, SCAN_LIMIT);
        e.mem.set_u32(SCAN_WIDTH, value);
        let value = vats_setting_bits(e, SCAN_GLOW_SETTING);
        e.mem.set_u32(SCAN_GLOW, value);
        let value = e.mem.u32(at + 0x28c);
        e.mem.set_u32(SCAN_PROGRESS, x87_quiet_bits(value));
        e.mem.set_u8(SCAN_FLAG, 0);
    } else {
        e.mem.set_u32(SCAN_WIDTH, 0.0f32.to_bits());
        e.mem.set_u32(SCAN_GLOW, 0.0f32.to_bits());
        let value = e.mem.u32(MINUS_ONE_FLOAT);
        e.mem.set_u32(SCAN_PROGRESS, x87_quiet_bits(value));
    }
    e.mem.set_u32(GLOW_OFFSET, 0.0f32.to_bits());
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, Ptr::new(GLOW_HELD), Ptr::new(at + 0x2c4))
    );
    for (i, &word) in (0u32..).zip(&color) {
        e.mem.set_u32(GLOW_COLOR + 4 * i, word);
    }
    let value = vats_setting_bits(e, GLOW_FIRST_SETTING);
    e.mem.set_u32(GLOW_FIRST, value);
    let value = vats_setting_bits(e, GLOW_SECOND_SETTING);
    e.mem.set_u32(GLOW_SECOND, value);
    let sum = x87_add(
        x87_load32(e.mem.u32(GLOW_FIRST)),
        x87_m32(e.mem.u32(at + 0x2ac)),
    );
    e.mem.set_u32(GLOW_FIRST, x87_store32(sum));
    let sum = x87_add(
        x87_load32(e.mem.u32(GLOW_SECOND)),
        x87_m32(e.mem.u32(at + 0x2b0)),
    );
    e.mem.set_u32(GLOW_SECOND, x87_store32(sum));
    if e.mem.u8(at + 0x298) != 0 {
        let half = x87_mul(x87_load32(e.mem.u32(at + 0x2a8)), e.mem.f64(HALF_DOUBLE));
        let scale = x87_add(half, 1.0);
        let value = x87_mul(scale, x87_m32(e.mem.u32(GLOW_FIRST)));
        e.mem.set_u32(GLOW_FIRST, x87_store32(value));
        let scale = x87_add(x87_load32(e.mem.u32(at + 0x2a8)), 1.0);
        let value = x87_mul(scale, x87_m32(e.mem.u32(GLOW_SECOND)));
        e.mem.set_u32(GLOW_SECOND, x87_store32(value));
    }
    let value = e.mem.u32(at + 0x2c0);
    e.mem.set_u32(GLOW_PROGRESS, x87_quiet_bits(value));
    let value = vats_setting_bits(e, GLOW_LEVEL_SETTING);
    e.mem.set_u32(GLOW_LEVEL, value);
    e.mem.set_u32(GLOW_SCALE, 1.0f32.to_bits());
    e.mem.set_u32(GLOW_FLAG, u32::from(flag != 0));
}

// Typed from 00801da0
/// Isolates the targeted body part on the VATS actor by disabling non-selected skin parts and biped slots.
pub fn vats_hide_other_parts(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if !e.vcall(e.mem.u32(at + 4), 0x100, &[]).bool() {
        return;
    }
    if e.mem.u32(at + 0x23c) == 0xe || e.mem.u32(at + 0x23c) == 0xf {
        return;
    }
    let actor = e.mem.u32(at + 4);
    let _selected = e.mem.u32(at + 0x23c);
    let root = e.vcall(e.mem.u32(at + 4), 0x1d0, &[]).u32();
    vats_walk_skins(e, root, 1, |e, instance| {
        let mut part = 0i32;
        while part < 0xf {
            let selected = part as u32 == e.mem.u32(at + 0x23c);
            typed_call!(
                FAMILY,
                0x0080_2220,
                crate::dispatch::methods::set_body_part_enabled_invoke_set_body_part_enabled(
                    e,
                    this,
                    instance,
                    part as u32,
                    u8::from(selected)
                )
            );
            let mut k = 0i32;
            while k < e.mem.i32(at + 0x240) {
                if part as u32
                    == e.mem
                        .u32(at.wrapping_add((k as u32).wrapping_mul(4)) + 0x244)
                {
                    typed_call!(
                        FAMILY,
                        0x0080_2220,
                        crate::dispatch::methods::set_body_part_enabled_invoke_set_body_part_enabled(
                            e,
                            this,
                            instance,
                            part as u32,
                            1u8
                        )
                    );
                }
                k += 1;
            }
            part += 1;
        }
    });
    if actor != 0 && e.mem.u32(at + 0x23c) == 0 {
        let mut part = 0i32;
        while part < 0xf {
            let key_slot = at + 0x23c;
            let node = vats_body_part_node(e, actor, key_slot);
            if node != 0 && part as u32 == e.mem.u32(at + 0x23c) {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(e, Ptr::new(node), 0u8)
                );
            } else if node != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(e, Ptr::new(node), 1u8)
                );
            }
            part += 1;
        }
    }
    let index = e.mem.u32(at + 0x23c);
    if index != 3 && e.mem.u32(at + 0x23c) != 4 {
        typed_call!(
            FAMILY,
            0x0080_2260,
            crate::dispatch::methods::invoke_biped_entry(e, this, actor, 3u32, 0u8)
        );
    }
    if e.mem.u32(at + 0x23c) != 5 && e.mem.u32(at + 0x23c) != 6 {
        typed_call!(
            FAMILY,
            0x0080_2260,
            crate::dispatch::methods::invoke_biped_entry(e, this, actor, 4u32, 0u8)
        );
    }
    if e.mem.u32(at + 0x23c) == 1 || e.mem.u32(at + 0x23c) == 2 {
        return;
    }
    for slot in [0xau32, 0xb, 0xc, 0xd, 9, 0xe, 0xf, 0x10, 1, 0] {
        typed_call!(
            FAMILY,
            0x0080_2260,
            crate::dispatch::methods::invoke_biped_entry(e, this, actor, slot, 0u8)
        );
    }
}

// Typed from 008022c0
/// Re-enables all body-part skin partitions, biped slots, and head nodes after VATS target drawing.
pub fn vats_restore_parts(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if !e.vcall(e.mem.u32(at + 4), 0x100, &[]).bool() {
        return;
    }
    if e.mem.u32(at + 0x23c) == 0xe || e.mem.u32(at + 0x23c) == 0xf {
        return;
    }
    let actor = e.mem.u32(at + 4);
    for slot in [3u32, 4, 0xa, 0xb, 0xc, 0xd, 9, 0xe, 0xf, 0x10, 1, 0] {
        typed_call!(
            FAMILY,
            0x0080_2260,
            crate::dispatch::methods::invoke_biped_entry(e, this, actor, slot, 1u8)
        );
    }
    let _selected = e.mem.u32(at + 0x23c);
    let root = e.vcall(e.mem.u32(at + 4), 0x1d0, &[]).u32();
    vats_walk_skins(e, root, 0, |e, instance| {
        let mut part = 0i32;
        while part < 0xf {
            let p = part as u32;
            e.call(
                OVERRIDE_SET_BODY_PART_ENABLED,
                &args![instance, p & 0xffff, 1u32],
            );
            e.call(
                OVERRIDE_SET_BODY_PART_ENABLED,
                &args![instance, p.wrapping_mul(1000), 1u32],
            );
            e.call(
                OVERRIDE_SET_BODY_PART_ENABLED,
                &args![instance, p + 100, 0u32],
            );
            e.call(
                OVERRIDE_SET_BODY_PART_ENABLED,
                &args![instance, p + 200, 0u32],
            );
            part += 1;
        }
    });
    if actor != 0 && e.mem.u32(at + 0x23c) == 0 {
        let mut part = 0i32;
        while part < 0xf {
            let key_slot = at + 0x23c;
            let node = vats_body_part_node(e, actor, key_slot);
            if node != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(e, Ptr::new(node), 0u8)
                );
            }
            part += 1;
        }
    }
}

// Typed from 008026b0
/// Flushes and deletes pending VATS occlusion queries across all 15 body-part slots.
pub fn vats_flush_queries(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.with_stack(4, |e, out| {
        for i in 0..0xfu32 {
            e.mem.set_u8(at + 0x119 + i, 0);
            e.mem.set_u32(out.addr(), 0);
            for array in [0x12cu32, 0x16c] {
                let field = at + array + i * 4;
                if e.mem.u32(field) != 0 {
                    let effect = e.mem.u32(field);
                    typed_call!(
                        crate::multibound::FAMILY,
                        0x00c4_edf0,
                        crate::multibound::portals::query_status(e, Ptr::new(effect), out, 1u8)
                    );
                    let effect = e.mem.u32(field);
                    if effect != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004a_4410,
                            crate::cell_refs::destroy::scalar_deleting_destructor_9(
                                e,
                                Ptr::new(effect),
                                1u32
                            )
                        );
                    }
                    e.mem.set_u32(field, 0);
                }
            }
        }
    });
}

// Typed from 00802880
/// Formats up to 5 space-separated entry names per batch into a 512-byte stack buffer and passes each to `callback`.
pub fn debug_table_list_names(e: &mut Engine, this: Ptr, callback: u32) {
    let at = this.addr();
    e.with_stack(0x200, |e, buffer| {
        let text = buffer.addr();
        e.mem.set_u8(text, 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, text + 1, 0u32, 0x1ffu32)
        );
        let mut start = 0i32;
        while start < e.mem.i32(at + 0x14) {
            e.mem.set_u8(text, 0);
            let mut n = 0i32;
            while n < 5 && n.wrapping_add(start) < e.mem.i32(at + 0x14) {
                let entry = at
                    .wrapping_add((start.wrapping_add(n) as u32).wrapping_mul(0x44))
                    .wrapping_add(0x20);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        Ptr::new(text),
                        0x200u32,
                        Ptr::new(entry)
                    )
                );
                if start.wrapping_add(n).wrapping_add(1) < e.mem.i32(at + 0x14) {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            Ptr::new(text),
                            0x200u32,
                            Ptr::new(NAME_SEPARATOR)
                        )
                    );
                }
                n += 1;
            }
            e.call(callback, &args![text]);
            start = start.wrapping_add(5);
        }
    });
}

// Typed from 00814d40
/// Finishes load-game initialization for a beam/bolt projectile: collision filter, camera shake, beam visual, and targets.
pub fn beam_projectile_finish_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let at = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x0093_2520,
        crate::ai::mobile_object::finish_init_load_game(e, this, first, Ptr::new(second))
    );
    e.with_stack(0xcc, |e, frame| {
        let ebp = frame.addr() + 0xcc;
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, this)
        );
        if controller != 0 {
            let shooter_reference = typed_call!(
                crate::ai::FAMILY,
                0x0091_85e0,
                crate::ai::operations::middlehighprocess_get_u32(e, at)
            ) != 0
                && {
                    let process = typed_call!(
                        crate::ai::FAMILY,
                        0x0091_85e0,
                        crate::ai::operations::middlehighprocess_get_u32(e, at)
                    );
                    e.vcall(process, 0x2c, &[]).u32() != 0
                };
            let filter = if shooter_reference {
                let process = typed_call!(
                    crate::ai::FAMILY,
                    0x0091_85e0,
                    crate::ai::operations::middlehighprocess_get_u32(e, at)
                );
                let shooter = e.vcall(process, 0x2c, &[]).u32();
                let loaded = e.vcall(shooter, 0x100, &[]).bool();
                let mobile = if loaded { shooter } else { 0 };
                if mobile != 0 {
                    let source = typed_call!(
                        crate::ai::FAMILY,
                        0x0093_1ed0,
                        crate::ai::movement::controller_word(e, Ptr::new(mobile), ebp - 0x90)
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3a20,
                        crate::cell_refs::methods::bgsdecalmanager_get_shift(e, Ptr::new(source))
                    )
                } else {
                    let node = e.vcall(shooter, 0x1d0, &[]).u32();
                    projectile_node_filter(e, node, ebp - 0x94)
                }
            } else {
                let node = e.vcall(at, 0x1d0, &[]).u32();
                projectile_node_filter(e, node, ebp - 0x98)
            };
            engine_core::typed_call!(crate::main_unit::FAMILY, 0x0070_c440, crate::main_unit::activate_pick::fn_0070c440(e, crate::word_as(controller), crate::word_as(ebp - 0x10)));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_39f0,
                crate::cell_refs::methods::bgsdecalmanager_set_mask(e, Ptr::new(ebp - 0x10), 7u32)
            );
            typed_call!(
                crate::scripts::FAMILY,
                0x0059_ce80,
                crate::scripts::conditions::fn_0059ce80(e, Ptr::new(ebp - 0x10), filter)
            );
            let word = e.mem.u32(ebp - 0x10);
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0ff0,
                crate::magic::magic_ball_projectile::bhk_character_controller_set_collision_filter(
                    e,
                    Ptr::new(controller),
                    word
                )
            );
        }
        let shooter = if typed_call!(
            crate::ai::FAMILY,
            0x0091_85e0,
            crate::ai::operations::middlehighprocess_get_u32(e, at)
        ) != 0
        {
            let process = typed_call!(
                crate::ai::FAMILY,
                0x0091_85e0,
                crate::ai::operations::middlehighprocess_get_u32(e, at)
            );
            e.vcall(process, 0x2c, &[]).u32()
        } else {
            0
        };
        if shooter != e.mem.u32(PLAYER) {
            let value = vats_setting_bits(e, BEAM_SETTING);
            typed_call!(
                crate::magic::FAMILY,
                0x0080_fae0,
                crate::magic::magic_ball_projectile::fn_0080fae0(e, f32::from_bits(value))
            );
        }
        let pending = e.mem.u32(at + 0xb0);
        if pending == 0 {
            return;
        }
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xb4)) != 0 {
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xb4));
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(e, Ptr::new(target), Ptr::new(pending))
            );
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xb4));
            typed_call!(
                crate::animation::FAMILY,
                0x004f_0160,
                crate::animation::bip::set_rotation(e, Ptr::new(target), Ptr::new(pending + 0xc))
            );
            let hit = u32::from(e.mem.u32(at + 0xac) != 0);
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xbc)) != 0 {
                let direction = ebp - 0x64;
                let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xbc));
                let object = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, held)
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        Ptr::new(object),
                        Ptr::new(direction),
                        Ptr::new(pending)
                    )
                );
                let scale = x87_quiet_bits(e.mem.u32(at + 0x88));
                let length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, Ptr::new(direction))
                );
                let length = x87_store32(f64::from(length));
                let speed = x87_quiet_bits(e.mem.u32(pending + 0x1c));
                let shown = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xa8));
                typed_call!(
                    crate::shader::FAMILY,
                    0x00bc_28b0,
                    crate::shader::bolt_property::dispatch(
                        e,
                        Ptr::new(shown),
                        f32::from_bits(speed),
                        f32::from_bits(length),
                        f32::from_bits(scale),
                        hit
                    )
                );
                let matrix = ebp - 0x58;
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
                let z = x87_quiet_bits(e.mem.u32(direction + 8));
                e.mem.set_u32(ebp - 0x68, z);
                e.mem.set_u32(direction + 8, 0.0f32.to_bits());
                let flat = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, Ptr::new(direction))
                );
                e.mem.set_u32(ebp - 0x34, x87_store32(f64::from(flat)));
                let flat = x87_quiet_bits(e.mem.u32(ebp - 0x34));
                let z = x87_quiet_bits(e.mem.u32(ebp - 0x68));
                let pitch = typed_call!(
                    crate::crt::FAMILY,
                    0x004b_5550,
                    crate::crt::misc4::atan2_float(e, f32::from_bits(z), f32::from_bits(flat))
                );
                let pitch = x87_store32(-f64::from(pitch));
                let y = x87_quiet_bits(e.mem.u32(direction + 4));
                let x = x87_quiet_bits(e.mem.u32(direction));
                let heading = typed_call!(
                    crate::crt::FAMILY,
                    0x004b_5550,
                    crate::crt::misc4::atan2_float(e, f32::from_bits(x), f32::from_bits(y))
                );
                let heading = x87_store32(f64::from(heading));
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_9780,
                    crate::nimain::matrix3::from_euler_angles_zyx(
                        e,
                        Ptr::new(matrix),
                        f32::from_bits(heading),
                        0.0,
                        f32::from_bits(pitch)
                    )
                );
                let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xb4));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_fa80,
                    crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                        e,
                        Ptr::new(target),
                        Ptr::new(matrix)
                    )
                );
            } else {
                let point = e.vcall(at, 0x1f4, &[]).u32();
                let copy = ebp - 0x78;
                super::super::copy_words(e, point, copy, 3);
                let vector = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        Ptr::new(pending),
                        Ptr::new(ebp - 0xa4),
                        Ptr::new(copy)
                    )
                );
                let length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, vector)
                );
                e.mem.set_u32(ebp - 0x6c, x87_store32(f64::from(length)));
                let scale = x87_quiet_bits(e.mem.u32(at + 0x88));
                let length = x87_quiet_bits(e.mem.u32(ebp - 0x6c));
                let speed = x87_quiet_bits(e.mem.u32(pending + 0x1c));
                let shown = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xa8));
                typed_call!(
                    crate::shader::FAMILY,
                    0x00bc_28b0,
                    crate::shader::bolt_property::dispatch(
                        e,
                        Ptr::new(shown),
                        f32::from_bits(speed),
                        f32::from_bits(length),
                        f32::from_bits(scale),
                        hit
                    )
                );
                let shown = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at + 0xa8));
                if typed_call!(
                    crate::particles::FAMILY,
                    0x00ee_8990,
                    crate::particles::data::answer_false(e, Ptr::new(shown))
                ) || e.mem.u32(at + 0xac) == 2
                {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0081_33d0,
                        crate::magic::magic_bolt_projectile::fn_008133d0(e, this, 2u32)
                    );
                    let controller = typed_call!(
                        crate::ai::FAMILY,
                        0x0093_06d0,
                        crate::ai::mobile_object::char_controller(e, this)
                    );
                    engine_core::typed_call!(crate::main_unit::FAMILY, 0x0070_c440, crate::main_unit::activate_pick::fn_0070c440(e, crate::word_as(controller), crate::word_as(ebp - 0x7c)));
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0081_0f90,
                        crate::magic::magic_ball_projectile::fn_00810f90(
                            e,
                            Ptr::new(ebp - 0x7c),
                            1u8
                        )
                    );
                    let word = e.mem.u32(ebp - 0x7c);
                    let controller = typed_call!(
                        crate::ai::FAMILY,
                        0x0093_06d0,
                        crate::ai::mobile_object::char_controller(e, this)
                    );
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0081_0ff0,
                        crate::magic::magic_ball_projectile::bhk_character_controller_set_collision_filter(
                            e,
                            Ptr::new(controller),
                            word
                        )
                    );
                }
            }
        }
        e.mem.set_u32(at + 0xb0, 0);
        if e.mem.u32(pending + 0x20) != 0 {
            let count = u32::from(e.mem.u16(e.mem.u32(pending + 0x20)));
            let mut i = 0u32;
            while i < count {
                let list = e.mem.u32(pending + 0x20);
                let id = e.mem.u32(list.wrapping_add(i.wrapping_mul(4)) + 4);
                let target = typed_call!(
                    crate::magic::FAMILY,
                    0x0082_5550,
                    crate::magic::magic_target::target_by_form_id(e, id)
                );
                if target != 0 {
                    e.vcall(at, 0x308, &args![target, 0u32]);
                }
                i += 1;
            }
        }
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, Ptr::new(pending))
        );
    });
}

// Typed from 00824110
/// Updates or removes matching active effects of `kind` on a `MagicTarget` once its actor/cell 3D is loaded.
pub fn magic_target_update_effects_of_kind(e: &mut Engine, this: Ptr, kind: u32) {
    let at = this.addr();
    let mut node = e.vcall(at, 0x8, &[]).u32();
    if e.vcall(at, 0xc, &[]).bool() {
        let owner = if at != 0 { at.wrapping_sub(0x94) } else { 0 };
        if owner != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner)) == 0 {
            return;
        }
        let reference = e.vcall(at, 0x4, &[]).u32();
        if e.vcall(reference, 0x1d0, &[]).u32() == 0 {
            return;
        }
        let reference = e.vcall(at, 0x4, &[]).u32();
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, reference)
        ) == 0
        {
            return;
        }
        let reference = e.vcall(at, 0x4, &[]).u32();
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, reference)
        );
        if typed_call!(
            crate::multibound::FAMILY,
            0x0054_5cb0,
            crate::multibound::getters::cell_3d(e, Ptr::new(cell))
        ) == 0
        {
            return;
        }
    }
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            return;
        }
        let mut next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let effect = e.mem.u32(item);
        if effect != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, effect)) == kind
        {
            if typed_call!(
                FAMILY,
                0x0082_4060,
                crate::dispatch::lifecycle::get_field_11(e, Ptr::new(effect))
            ) == 0
            {
                let value = x87_quiet_bits(e.mem.u32(EFFECT_DURATION));
                typed_call!(
                    crate::magic::FAMILY,
                    0x0080_4560,
                    crate::magic::active_effect::fn_00804560(
                        e,
                        Ptr::new(effect),
                        f32::from_bits(value)
                    )
                );
                next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            } else {
                e.vcall(effect, 0x54, &[]);
            }
            if typed_call!(
                crate::interface::FAMILY,
                0x0070_5cf0,
                crate::interface::interface_cpp_p2::fn_00705cf0(e, effect)
            ) != 0
            {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0082_51c0,
                    crate::magic::magic_target::remove_effect(e, Ptr::new(at), effect, false)
                );
            }
        }
        node = next;
    }
}

// Typed from 0083db00
/// Constructs a `MenuTopic` from quest, topic, info, speaker, and refusal flag, populating text and responses.
pub fn menu_topic_construct(
    e: &mut Engine,
    this: Ptr<MenuTopic>,
    quest: u32,
    topic: u32,
    info: u32,
    speaker: u32,
    use_refusal: bool,
) -> Ptr<MenuTopic> {
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, Ptr::new(base))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(base + 0xc))
    );
    e.set(this, MenuTopic::pCurrentResponse, 0);
    e.set(this, MenuTopic::pQuest, 0);
    e.set(this, MenuTopic::pTopic, 0);
    e.set(this, MenuTopic::pInfo, 0);
    e.set(this, MenuTopic::pOrigTopic, topic);
    if typed_call!(
        crate::forms::FAMILY,
        0x0061_9df0,
        crate::forms::unplaced_a_006::topic_flag_bit_0(e, Ptr::new(topic))
    ) {
        e.set(this, MenuTopic::bGeneralTopic, 1);
        e.set(this, MenuTopic::bTopicIsChoice, 0);
    } else {
        e.set(this, MenuTopic::bGeneralTopic, 0);
    }
    e.set(this, MenuTopic::bInfoRefusal, 0);
    e.set(this, MenuTopic::bPersuasion, 0);
    let mut final_quest = quest;
    let mut final_topic = topic;

    if topic != 0 && info != 0 {
        let flag = typed_call!(
            crate::magic::FAMILY,
            0x0061_9b40,
            crate::magic::fields::bs_temp_effect_debris_get_is_foreground_effect(e, Ptr::new(info))
        ) != 0;
        e.set(this, MenuTopic::bTopicIsNew, u8::from(!flag));
        e.set(this, MenuTopic::pInfo, info);
        if use_refusal
            && !typed_call!(
                crate::forms::FAMILY,
                0x0061_f260,
                crate::forms::unplaced_a_006::topic_info_flag_bit_4(e, Ptr::new(info))
            )
        {
            let refusal_topic = typed_call!(
                crate::forms::FAMILY,
                0x0061_a2d0,
                crate::forms::record_values::tes_topic_get_topic(e, 6u32, 0xc_i32)
            )
            .addr();
            let matching = if refusal_topic != 0 {
                let player = e.global::<u32>(PLAYER);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0061_a720,
                    crate::forms::operations::matching_info(
                        e,
                        crate::word_as(refusal_topic),
                        crate::word_as(speaker),
                        crate::word_as(player)
                    )
                )
            } else {
                0
            };
            if matching != 0 {
                e.set(this, MenuTopic::pInfo, matching);
                final_topic = refusal_topic;
                final_quest = typed_call!(
                    crate::forms::FAMILY,
                    0x0061_9d00,
                    crate::forms::unplaced_a_006::topic_find_quest_for_info(
                        e,
                        Ptr::new(final_topic),
                        matching
                    )
                );
            }
            e.set(this, MenuTopic::bInfoRefusal, 1);
        } else {
            let refusal = u8::from(typed_call!(
                crate::forms::FAMILY,
                0x0061_f260,
                crate::forms::unplaced_a_006::topic_info_flag_bit_4(e, Ptr::new(info))
            ));
            e.set(this, MenuTopic::bInfoRefusal, refusal);
        }

        let player = e.global::<u32>(PLAYER);
        let level = e.vcall(player + 0xa4, 8, &args![9u32]).i32();
        let setting = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, Ptr::new(TOPIC_LEVEL_SETTING))
        );
        let topic_text = level <= e.mem.i32(setting)
            && typed_call!(
                FAMILY,
                0x0083_dea0,
                crate::dispatch::methods::query_callee(e, Ptr::new(topic))
            ) != 0;
        if topic_text {
            let text = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, Ptr::new(topic))
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8470,
                crate::extra_data::object_templates::bs_string_t_set(e, base, text)
            );
        } else if typed_call!(
            FAMILY,
            0x0083_de40,
            crate::dispatch::methods::test_callee(e, Ptr::new(info))
        ) {
            let text = typed_call!(
                crate::forms::FAMILY,
                0x0046_10d0,
                crate::forms::unplaced_members::member_28(e, info)
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8470,
                crate::extra_data::object_templates::bs_string_t_set(e, base, text)
            );
        } else {
            let text = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, Ptr::new(topic + 0x18))
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    Ptr::new(base),
                    Ptr::new(text),
                    0u32
                )
            );
        }
        e.with_stack(8, |e, stripped| {
            let text = typed_call!(
                FAMILY,
                0x0083_d8b0,
                crate::dispatch::object_callbacks::initialize(e, Ptr::new(base), stripped); inline);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8470,
                crate::extra_data::object_templates::bs_string_t_set(e, base, text.addr())
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, stripped)
            );
        });

        if e.get(this, MenuTopic::bGeneralTopic) == 0 {
            let mut choice = 0u8;
            let current_info = e.get(this, MenuTopic::pInfo);
            if typed_call!(
                crate::ai::FAMILY,
                0x009e_32d0,
                crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                    e,
                    Ptr::new(current_info)
                )
            ) != 0
            {
                let current_info = e.get(this, MenuTopic::pInfo);
                let object = typed_call!(
                    crate::ai::FAMILY,
                    0x009e_32d0,
                    crate::ai::fields::detailedactorpathhandler_read_u32_at_38(
                        e,
                        Ptr::new(current_info)
                    )
                );
                let list = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, object)
                );
                if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                    choice = 1;
                }
            }
            e.set(this, MenuTopic::bTopicIsChoice, choice);
        }
        if typed_call!(
            FAMILY,
            0x0083_de60,
            crate::dispatch::methods::get_limit(e, Ptr::new(topic))
        ) {
            e.set(this, MenuTopic::bPersuasion, 1);
        }
        let current_info = e.get(this, MenuTopic::pInfo);
        let info_quest = typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, Ptr::new(current_info))
        );
        let current_info = e.get(this, MenuTopic::pInfo);
        let owner_topic = e.call(OVERRIDE_TOPIC_GET_OWNER, &args![current_info]).u32();
        let current_info = e.get(this, MenuTopic::pInfo);
        if final_quest == info_quest && final_topic == owner_topic {
            typed_call!(
                FAMILY,
                0x0083_df80,
                menu_topic_build_responses(
                    e,
                    this,
                    final_quest,
                    final_topic,
                    current_info,
                    speaker
                )
            );
        } else {
            typed_call!(
                FAMILY,
                0x0083_df80,
                menu_topic_build_responses(e, this, info_quest, owner_topic, current_info, speaker)
            );
        }
    }

    e.set(this, MenuTopic::pTopic, final_topic);
    e.set(this, MenuTopic::pQuest, final_quest);
    this
}

// Typed from 0083dec0
/// Destructs a `MenuTopic`, deleting owned response entries for non-general topics and freeing its list and string.
pub fn menu_topic_destruct(e: &mut Engine, this: Ptr<MenuTopic>) {
    let base = this.addr();
    if e.get(this, MenuTopic::bGeneralTopic) == 0 {
        let list = base.wrapping_add(0xc);
        while list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let item = e.mem.u32(slot);
            if item != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0083_c720,
                    crate::interface::dialogue_item::fn_0083c720(e, Ptr::new(item), 1u32)
                );
            }
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, Ptr::new(list))
            );
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, Ptr::new(base + 0xc))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, Ptr::new(base))
    );
}

// Typed from 0083df80
/// Clones the info's response data list and constructs `DialogueResponse` objects appended to the topic's list.
pub fn menu_topic_build_responses(
    e: &mut Engine,
    this: Ptr<MenuTopic>,
    quest: u32,
    topic: u32,
    info: u32,
    speaker: u32,
) {
    let base = this.addr();
    e.with_stack(4, |e, data| {
        typed_call!(
            crate::forms::FAMILY,
            0x0044_dee0,
            crate::forms::fields::construct_zero_word(e, data)
        );
        let current_info = e.get(this, MenuTopic::pInfo);
        typed_call!(
            FAMILY,
            0x0061_e760,
            crate::dispatch::forward::spellitem_forward(e, Ptr::new(current_info), data)
        );
        let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, data.addr()));
        let mut count = 0u32;
        while node != 0 {
            if typed_call!(
                FAMILY,
                0x0083_e0a0,
                crate::dispatch::forward::forward_to_member_10(e, Ptr::new(node))
            ) != 0
                && (e.get(this, MenuTopic::bGeneralTopic) == 0 || count == 0)
            {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x2cu32)
                )
                .addr();
                let response = if block != 0 {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0083_d280,
                        crate::interface::dialogue_response::dialogue_response_constructor(
                            e,
                            Ptr::new(block),
                            quest,
                            topic,
                            info,
                            speaker,
                            node
                        )
                    )
                    .addr()
                } else {
                    0
                };
                e.with_stack(4, |e, item| {
                    e.mem.set_u32(item.addr(), response);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            Ptr::new(base + 0xc),
                            item
                        )
                    );
                });
                count = count.wrapping_add(1);
            }
            node = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, node));
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0061_f440,
            crate::forms::unplaced_a_006::topic_info_clear_responses(e, data)
        );
    });
}

// Typed from 0083fd60
/// Sorts a `BSSimpleList` using a stack-allocated pointer array and `compare`, rebuilding the list nodes.
pub fn bs_simple_list_sort(e: &mut Engine, this: Ptr, compare: u32) {
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(this))
    ))
    .u32();
    let size = count.wrapping_mul(4).wrapping_add(4);
    e.with_stack(size.wrapping_add(15) & !15, |e, block| {
        let items = block.addr();
        if items == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x007a_8790,
                crate::interface::interface_ranges::fn_007a8790(e, this, compare)
            );
            return;
        }
        let mut node = this.addr();
        let mut index: i32 = 0;
        while index < count as i32 {
            let item = e.mem.u32(node);
            e.mem
                .set_u32(items.wrapping_add((index as u32).wrapping_mul(4)), item);
            index = index.wrapping_add(1);
            node = e.mem.u32(node.wrapping_add(4));
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0076_53f0,
            crate::interface::interface_ranges::fn_007653f0(
                e,
                this,
                Ptr::new(items),
                compare,
                count as i32
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, this)
        );
        let mut node = this.addr();
        let mut previous = 0u32;
        let mut index: i32 = 0;
        while index < count as i32 {
            let item_address = items.wrapping_add((index as u32).wrapping_mul(4));
            if index > 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 8u32)
                )
                .addr();
                node = if block != 0 {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0047_0440,
                        crate::scene::containers::node_new(
                            e,
                            Ptr::new(block),
                            Ptr::new(item_address)
                        )
                    )
                    .addr()
                } else {
                    0
                };
            } else {
                let item = e.mem.u32(item_address);
                e.mem.set_u32(node, item);
                e.mem.set_u32(node.wrapping_add(4), 0);
            }
            if previous != 0 {
                e.mem.set_u32(previous.wrapping_add(4), node);
            }
            previous = node;
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 0084fbe0
/// Compares two save-file entries in descending 64-bit timestamp order (-1 if first newer, 1 if older, 0 if equal).
pub fn save_entry_compare_desc(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    e.with_stack(0x10, |e, locals| {
        let l = locals.addr();
        typed_call!(
            FAMILY,
            0x0084_fc50,
            crate::dispatch::lifecycle::initialize_field_2c(e, first, Ptr::new(l + 8))
        );
        typed_call!(
            FAMILY,
            0x0084_fc50,
            crate::dispatch::lifecycle::initialize_field_2c(e, second, Ptr::new(l))
        );
        if e.mem.u32(l + 0xc) > e.mem.u32(l + 4) {
            -1
        } else if e.mem.u32(l + 0xc) < e.mem.u32(l + 4) {
            1
        } else if e.mem.u32(l + 8) > e.mem.u32(l) {
            -1
        } else {
            i32::from(e.mem.u32(l + 8) < e.mem.u32(l))
        }
    })
}

// Typed from 0084fc70
/// Allocates and registers the save/load singleton at `011de134`, queries `-SAVE-`, and installs callback `008527d0`.
pub fn save_load_manager_init(e: &mut Engine) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x38u32)
    )
    .addr();
    let object = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0084_fda0,
            crate::dispatch::lifecycle::bs_string_t_construct(e, Ptr::new(block))
        )
        .addr()
    };
    e.mem.set_u32(SAVE_LOAD_OBJECT, object);
    let utility = typed_call!(
        crate::crt::FAMILY,
        0x00af_2e50,
        crate::crt::platform::save_data_utility(e)
    )
    .addr();
    let answer = e
        .vcall(utility, 0x0c, &args![SAVE_OPTION, 0u32, 0u32])
        .u32();
    let object = e.mem.u32(SAVE_LOAD_OBJECT);
    e.mem
        .set_u8(object.wrapping_add(0x1c), u8::from(answer != 0));
    let utility = typed_call!(
        crate::crt::FAMILY,
        0x00af_2e50,
        crate::crt::platform::save_data_utility(e)
    )
    .addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_8040,
        crate::ai::records::low_process_set_generic_location(
            e,
            Ptr::new(utility),
            Ptr::new(SAVE_CALLBACK)
        )
    );
}

#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_01b0, vats_manager_destruct(Ptr)),
        entry!(0x0080_0370, vats_manager_on_idle(Ptr)),
        entry!(0x0080_0870, vats_scan_update(Ptr, u32)),
        entry!(0x0080_0a00, vats_visibility_ratio(Ptr, u32, u32) -> bool),
        entry!(0x0080_0a90, vats_clear_flag(Ptr)),
        entry!(0x0080_0ac0, vats_set_target(Ptr, u32, u32, u8)),
        entry!(0x0080_0d50, vats_add_actor(Ptr, Ptr)),
        entry!(0x0080_0e50, vats_select_actor(Ptr, Ptr)),
        entry!(0x0080_1450, vats_draw_target(Ptr, u8, u32)),
        entry!(0x0080_1880, vats_draw_list(Ptr)),
        entry!(0x0080_1ad0, vats_apply_fade_shader(Ptr, u32, u32, u32, u8)),
        entry!(0x0080_1bb0, vats_apply_glow_shader(Ptr, u32, u32, u32, u8)),
        entry!(0x0080_1da0, vats_hide_other_parts(Ptr)),
        entry!(0x0080_22c0, vats_restore_parts(Ptr)),
        entry!(0x0080_26b0, vats_flush_queries(Ptr)),
        entry!(0x0080_2880, debug_table_list_names(Ptr, u32)),
        entry!(0x0081_4d40, beam_projectile_finish_load_game(Ptr, u32, u32)),
        entry!(0x0082_4110, magic_target_update_effects_of_kind(Ptr, u32)),
        entry!(0x0083_db00, menu_topic_construct(Ptr<MenuTopic>, u32, u32, u32, u32, bool) -> Ptr<MenuTopic>),
        entry!(0x0083_dec0, menu_topic_destruct(Ptr<MenuTopic>)),
        entry!(0x0083_df80, menu_topic_build_responses(Ptr<MenuTopic>, u32, u32, u32, u32)),
        entry!(0x0083_fd60, bs_simple_list_sort(Ptr, u32)),
        entry!(0x0084_fbe0, save_entry_compare_desc(Ptr, Ptr) -> i32),
        entry!(0x0084_fc70, save_load_manager_init()),
    ]
}
