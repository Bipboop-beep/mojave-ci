use crate::ai::explosion::quiet_f32;
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MobileObject` (Xbox PDB), 0x88 bytes on PC after the TESForm size
    /// difference. Constructor stores and process accesses confirm offsets.
    pub struct MobileObject: 0x88 {
        0x68 pCurrentProcess: Ptr,
        0x6c pTalkingActivator: Ptr,
        0x70 pDialogueItemTarget: Ptr,
        0x78 fSayToFailVoiceTimer: f32,
        0x7c bSpeakingDone: bool,
        0x7d bTalkingToPlayer: bool,
        0x7e bIgnoreChangeAnimationCall: bool,
        0x7f bSoundFileDone: bool,
        0x80 bVoiceFileDone: bool,
        0x81 bTalkingActivator: bool,
        0x82 bInTempChangeList: bool,
        0x83 bDoNotRunSayToCallBack: bool,
        0x84 cSoundCallBackSet: u8,
        0x85 bSoundCallBackSuccess: bool,
        0x86 bUseEmotion: bool,
        0x87 bRunsInLow: bool,
    }
}

// Typed from 00930c70
/// Initializes or reconnects the character controller, optional limb bodies, world state and
/// special actor geometry.
pub fn mobile_object_init_havok(e: &mut Engine, this: Ptr<MobileObject>) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b520,
        crate::cell_refs::scene_effects::tes_object_refr_remove_from_all_water(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let process = e.mem.u32(this.addr() + 0x68);
    if process == 0 {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
        let process = e.mem.u32(this.addr() + 0x68);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 1 {
            return;
        }
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let process = e.mem.u32(this.addr() + 0x68);
    let ordinary_process =
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
            e.mem.u32(this.addr() + 0x68)
        } else {
            0
        };
    if cell != 0
        && !typed_call!(
            crate::game_update::FAMILY,
            0x0045_0ff0,
            crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_23c0,
            crate::cell_refs::methods::tes_test_limit_2(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let world = if cell != 0 {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    let actor = e.vcall(this.addr(), 0x100, &args![]).bool();
    let special = if actor {
        let last_idle = typed_call!(
            crate::ai::FAMILY,
            0x005a_29b0,
            crate::ai::fields::middle_high_process_get_last_idle_played(e, crate::word_as(this))
        )
        .addr();
        if last_idle == 2 || last_idle == 4 {
            return;
        }
        let flag = typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            == 2
            || typed_call!(
                crate::ai::FAMILY,
                0x008a_ad40,
                crate::ai::actor_save_load::keeps_state_on_load(
                    e,
                    crate::word_as(this),
                    crate::word_as(u32::MAX)
                )
            )
            .into_ret()
            .bool();
        let geometry = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(this))
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_c210,
            crate::havok::shape_resources::bhk_ni_collision_object_set_rigid_body_name(
                e,
                crate::word_as(geometry)
            )
        );
        flag
    } else {
        false
    };
    let extras = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let dismemberment = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e8c0,
        crate::extra_data::more_setters::dismemberment(e, crate::word_as(extras))
    )
    .into_ret()
    .u32();
    if dismemberment != 0
        && e.mem.u32(this.addr() + 0x68) != 0
        && e.vcall(this.addr(), 0x1d0, &args![]).u32() != 0
    {
        let count = typed_call!(
            crate::ai::FAMILY,
            0x008b_6800,
            crate::ai::actor_steps::count_at_20(e, crate::word_as(dismemberment))
        )
        .into_ret()
        .u32();
        for index in 0..count {
            let limb_ptr = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1420,
                crate::cell_refs::methods::modelloader_query_array_element_address(
                    e,
                    crate::word_as(dismemberment),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            let limb = e.mem.u8(limb_ptr);
            let process = e.mem.u32(this.addr() + 0x68);
            let body = e.vcall(process, 0x6d0, &args![limb]).u32();
            let object = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(body))
            )
            .into_ret()
            .u32();
            let limb = e.mem.u8(limb_ptr);
            let name = e.mem.u32(0x0119_6d6c + u32::from(limb) * 4);
            e.with_stack(4, |e, name_slot| {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8170,
                    crate::cell_refs::methods::fixed_string_construct(
                        e,
                        crate::word_as(name_slot),
                        crate::word_as(name)
                    )
                );
                let matched = if object != 0 {
                    // `00930eb3..00930ec5`: the name slot is pushed early for the cdecl
                    // 009a3830; the 00413f40 getter in between takes only ECX.
                    let candidate = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3f40,
                        crate::extra_data::records::plane_center(e, crate::word_as(object))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009a_3830,
                        crate::ai::methods::combatstate_get_2(
                            e,
                            crate::word_as(candidate),
                            crate::word_as(name_slot)
                        )
                    )
                    .into_ret()
                    .bool()
                } else {
                    false
                };
                if !matched {
                    let mut rigid_index = 0;
                    loop {
                        let rigid_count = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b480,
                            crate::dispatch::scene::child_count(e, crate::word_as(body))
                        )
                        .into_ret()
                        .u32();
                        if rigid_index >= rigid_count {
                            break;
                        }
                        let rigid = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b4a0,
                            crate::dispatch::scene::child(
                                e,
                                crate::word_as(body),
                                crate::word_as(rigid_index)
                            )
                        )
                        .addr();
                        if rigid != 0 {
                            typed_call!(
                                crate::havok::FAMILY,
                                0x00c6_a200,
                                crate::havok::display_streams::bhk_world_set_disabled(
                                    e,
                                    crate::word_as(rigid),
                                    crate::word_as(1u32),
                                    crate::word_as(1u32),
                                    crate::word_as(1u32)
                                )
                            );
                        }
                        rigid_index = rigid_index.wrapping_add(1);
                    }
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_81b0,
                    crate::cell_refs::operations::fixed_string_destruct(
                        e,
                        crate::word_as(name_slot)
                    )
                );
            });
        }
    }
    let mut controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    if controller.is_null() {
        e.with_stack(0x140, |e, temporary| {
            typed_call!(crate::havok::FAMILY, 0x00c6_da50, crate::havok::character_controller::fn_00c6da50(e, crate::word_as(temporary), crate::word_as(1u32)));
            let geometry = typed_call!(crate::dispatch::FAMILY, 0x0043_fcd0, crate::dispatch::scene::reference_3d(e, crate::word_as(this))).addr();
            typed_call!(crate::ai::FAMILY, 0x008a_c890, crate::ai::actor_life_state::set_word_80(e, crate::word_as(temporary), crate::word_as(geometry)));
            let location = typed_call!(crate::dispatch::FAMILY, 0x0043_6aa0, crate::dispatch::refs::position(e, crate::word_as(this))).addr();
            typed_call!(crate::magic::FAMILY, 0x0081_0510, crate::magic::magic_ball_projectile::fn_00810510(e, crate::word_as(temporary), crate::word_as(location)));
            typed_call!(crate::forms::FAMILY, 0x0085_7230, crate::forms::records::set_tes_save_load_game_m_p_currently_saving_form_header(e, crate::word_as(temporary), crate::word_as(0u32)));
            let scale = quiet_f32(e.vcall(this.addr(), 0x2e4, &args![]).f32());
            typed_call!(crate::magic::FAMILY, 0x0081_0550, crate::magic::magic_ball_projectile::fn_00810550(e, crate::word_as(temporary), crate::word_as(scale)));
            let saved = if actor {
                typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this))
            } else {
                0
            };
            if saved != 0 && e.vcall(this.addr(), 0x21c, &args![]).bool() {
                let saved = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
                let flag = typed_call!(crate::forms::FAMILY, 0x005f_90c0, crate::forms::lifecycle::tescreature_test_form_flags_test(e, crate::word_as(saved))).into_ret().u8();
                typed_call!(crate::ai::FAMILY, 0x0093_14f0, crate::ai::mobile_object::set_byte_97(e, crate::word_as(temporary), crate::word_as(flag)));
                let saved = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
                let flag = typed_call!(crate::forms::FAMILY, 0x005f_90e0, crate::forms::lifecycle::tescreature_test_form_flags_test_2(e, crate::word_as(saved))).into_ret().u8();
                typed_call!(crate::pathing::FAMILY, 0x006e_2b50, crate::pathing::requests::set_cant_open_doors(e, crate::word_as(temporary), crate::word_as(flag)));
                let scale = typed_call!(crate::cell_refs::FAMILY, 0x0056_7400, crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))).into_ret().f32();
                typed_call!(crate::ai::FAMILY, 0x0093_14d0, crate::ai::mobile_object::set_float_ac(e, crate::word_as(temporary), crate::word_as(scale)));
            } else {
                typed_call!(crate::ai::FAMILY, 0x0093_1510, crate::ai::mobile_object::set_byte_96(e, crate::word_as(temporary), crate::word_as(1u32)));
            }
            let allocation = typed_call!(crate::cell_refs::FAMILY, 0x0055_3300, crate::cell_refs::operations::tesobjectcell_query_argument_1(e, crate::word_as(0x650u32))).into_ret().u32();
            controller = if allocation != 0 {
                typed_call!(crate::havok::FAMILY, 0x00c7_41e0, crate::havok::triangle_and_weapon_shapes::support_21_constructs_a_character_controller_sweep::constructs_a_character_controller(e, crate::word_as(allocation), crate::word_as(temporary))).into_ret().ptr()
            } else {
                Ptr::NULL
            };
            if actor && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
                let value = typed_call!(crate::extra_data::FAMILY, 0x0041_81e0, crate::extra_data::access::save_form(e, crate::word_as(this))).into_ret().u32();
                let flag = typed_call!(crate::ai::FAMILY, 0x0089_d5e0, crate::ai::actor_p3::fn_0089d5e0(e, crate::word_as(value + 0x30))).into_ret().u8();
                typed_call!(crate::env::FAMILY, 0x0062_9670, crate::env::loadedareabound::fn_00629670(e, crate::word_as(controller.addr() + 0x410), crate::word_as(0x1000_4000u32), crate::word_as(flag)));
            }
            e.with_stack(4, |e, value| {
                typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(value), crate::word_as(controller)));
                let word = e.mem.u32(value.addr());
                let process = e.mem.u32(this.addr() + 0x68);
                e.vcall(process, 0x290, &args![word]);
            });
            typed_call!(crate::magic::FAMILY, 0x0081_0640, crate::magic::magic_ball_projectile::fn_00810640(e, crate::word_as(controller), crate::word_as(this)));
            let scale = typed_call!(crate::cell_refs::FAMILY, 0x0056_7400, crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))).into_ret().f32();
            typed_call!(crate::ai::FAMILY, 0x0093_1560, crate::ai::mobile_object::set_float_55c(e, crate::word_as(controller), crate::word_as(scale)));
            let flag = typed_call!(crate::forms::FAMILY, 0x0052_5420, crate::forms::fields::tesobjectweap_read_global_u8(e)).into_ret().u8();
            typed_call!(crate::magic::FAMILY, 0x0081_0610, crate::magic::magic_ball_projectile::fn_00810610(e, crate::word_as(controller), crate::word_as(flag)));
            typed_call!(crate::env::FAMILY, 0x0062_9670, crate::env::loadedareabound::fn_00629670(e, crate::word_as(controller.addr() + 0x410), crate::word_as(0x200000u32), crate::word_as(1u32)));
            if ordinary_process != 0 {
                let shape = typed_call!(crate::ai::FAMILY, 0x0093_1580, crate::ai::mobile_object::word_at_434(e, crate::word_as(ordinary_process))).into_ret().u32();
                if shape != 0 {
                    e.with_stack(8, |e, words| {
                        typed_call!(crate::dispatch::FAMILY, 0x0043_b4f0, crate::dispatch::scene::loaded_3d(e, crate::word_as(shape), crate::word_as(words)));
                        let current = e
                            .call(0x0070_c440, &args![controller, words.addr() + 4])
                            .u32();
                        let transformed = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(current))).into_ret().u32();
                        typed_call!(crate::scripts::FAMILY, 0x0059_ce80, crate::scripts::conditions::fn_0059ce80(e, crate::word_as(words), crate::word_as(transformed)));
                        let object = e.mem.u32(words.addr());
                        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_6cb0, crate::havok::melee_casters::apply_filter(e, crate::word_as(shape), crate::word_as(object)));
                    });
                }
            }
            typed_call!(crate::havok::FAMILY, 0x00c6_de10, crate::havok::character_controller::fn_00c6de10(e, crate::word_as(temporary)));
        });
    }
    if world != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x0093_0c50,
            crate::ai::mobile_object::word_18_set(e, crate::word_as(world))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0093_1530,
            crate::ai::mobile_object::set_flag_400000(
                e,
                crate::word_as(controller),
                crate::word_as(1u32)
            )
        );
    }
    if actor && special {
        e.with_stack(4, |e, output| {
            let value = typed_call!(crate::ai::FAMILY, 0x0093_1ed0, crate::ai::movement::controller_word(e, crate::word_as(this), crate::word_as(output))).into_ret().u32();
            let setting = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(value))).into_ret().u32();
            let slot = e.vcall(this.addr(), 0x1d0, &args![]).u32();
            let ragdoll_state = e.mem.u32(this.addr() + 0xb0);
            typed_call!(crate::havok::FAMILY, 0x00ca_2ad0, crate::havok::triangle_and_weapon_shapes::support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state::without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(e, crate::word_as(ragdoll_state), crate::word_as(slot), crate::word_as(setting)));
        });
    }
    let previous_geometry = typed_call!(
        crate::magic::FAMILY,
        0x0081_0660,
        crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
    )
    .into_ret()
    .u32();
    let geometry = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr();
    if previous_geometry != geometry {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_d7a0,
            crate::havok::character_controller::bhk_character_controller_set_ni_object(
                e,
                crate::word_as(controller),
                crate::word_as(geometry)
            )
        );
        e.with_stack(16, |e, quaternion| {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(quaternion),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32)
                )
            );
            e.mem.set_f32(quaternion.addr(), 1.0);
            e.mem.set_f32(quaternion.addr() + 4, 0.0);
            e.mem.set_f32(quaternion.addr() + 8, 0.0);
            let w = quiet_f32(e.global::<f32>(0x0101_622c));
            e.mem.set_f32(quaternion.addr() + 12, w);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let world = if cell != 0 {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_43c0,
                    crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
                )
                .into_ret()
                .u32()
            } else {
                0
            };
            if world != 0
                && typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_ae00,
                    crate::game_update::grid_cell_array::fn_004bae00(e, crate::word_as(world))
                )
                .into_ret()
                .bool()
            {
                e.vcall(controller.addr(), 0xd0, &args![0u32]);
                let object = typed_call!(
                    crate::magic::FAMILY,
                    0x0081_0660,
                    crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_b910,
                    crate::shader::shader_util::wireframe(
                        e,
                        crate::word_as(object),
                        crate::word_as(1u32)
                    )
                );
            }
            let motion = if special { 1u32 } else { 4u32 };
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_a350,
                crate::havok::display_streams::bhk_world_set_motion(
                    e,
                    crate::word_as(geometry),
                    crate::word_as(motion),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            if actor && !e.vcall(this.addr(), 0x22c, &args![0u32]).bool() {
                // JIP LN NVSE's InitRagdollControllerHook (step 3.9-GE, PLAN-3.9 H11) at `0x931384`
                // skips this call for the player when the root node is the one of the last call
                // and a ragdoll controller is there: the seam answers whether it is skipped. One
                // load while the patches are off.
                if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0
                    || e.site(0x0093_1384, &[this.addr(), geometry]).is_none()
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0087_e130,
                        crate::ai::actor_core::create_ragdoll_instance(
                            e,
                            crate::word_as(this),
                            crate::word_as(geometry),
                            crate::word_as(1u32),
                            crate::word_as(1u32),
                            crate::word_as(0u32)
                        )
                    );
                }
                if this.addr() == e.global::<u32>(0x011d_ea3c) && e.mem.u32(this.addr() + 0xac) != 0
                {
                    let ragdoll = e.mem.u32(this.addr() + 0xac);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0087_ea60,
                        crate::ai::actor_core::set_controller_byte_224(
                            e,
                            crate::word_as(ragdoll),
                            crate::word_as(0u32)
                        )
                    );
                    let ragdoll = e.mem.u32(this.addr() + 0xac);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0093_15a0,
                        crate::ai::mobile_object::set_byte_241(
                            e,
                            crate::word_as(ragdoll),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
        });
    }
    let process = e.mem.u32(this.addr() + 0x68);
    if process != 0
        && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0
        && this.addr() != e.global::<u32>(0x011d_ea3c)
        && actor
        // JIP LN NVSE's "Fix immobile creatures free-falling to the ground" (PLAN-3.9 G29, the
        // row and handler are group GX's) replaces the rest of this test and its block
        // (`0x9313EC` to `0x931431`): the seam (words: the actor, the character controller)
        // answers whether it did. One load while the patches are off.
        && (e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0
            || e.site(0x0093_13ec, &[this.addr(), controller.addr()]).is_none())
        && typed_call!(crate::extra_data::FAMILY, 0x0041_81e0, crate::extra_data::access::save_form(e, crate::word_as(this))).into_ret().u32() != 0
        && !typed_call!(crate::ai::FAMILY, 0x0087_eeb0, crate::ai::movement::turret_behavior(e, crate::word_as(this))).into_ret().bool()
    {
        let process = e.mem.u32(this.addr() + 0x68);
        if !typed_call!(
            crate::ai::FAMILY,
            0x008e_5700,
            crate::ai::methods::highprocess_get_shape_phantom(e, crate::word_as(process))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x008e_4e50,
                crate::ai::active_process::attach_shape_phantom(
                    e,
                    crate::word_as(process),
                    crate::word_as(this)
                )
            );
        }
    }
    e.vcall(this.addr(), 0x1fc, &args![0u32]);
    if special {
        let extras = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2b90,
            crate::extra_data::followers::saved_havok_data(e, crate::word_as(extras))
        )
        .into_ret()
        .u32()
            == 0
        {
            let extras = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d6d0,
                crate::extra_data::packages::rag_doll_data(e, crate::word_as(extras))
            )
            .into_ret()
            .u32()
                == 0
            {
                e.with_stack(12, |e, velocity| {
                    let z = quiet_f32(e.global::<f32>(0x0101_2054));
                    typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, velocity, 0.0f32, 0.0f32, z)
                    );
                    engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_b8d0,
                        crate::env::velocity::change_linear(
                            e,
                            crate::word_as(geometry),
                            crate::word_as(velocity),
                            crate::word_as(1u32)
                        )
                    );
                });
            }
        }
    }
}

// Typed from 009344d0
/// Prepares and plays a dialogue sound, optionally loading lip animation, and returns its estimated
/// duration.
#[allow(clippy::too_many_arguments)]
pub fn fn_009344d0(
    e: &mut Engine,
    this: Ptr<MobileObject>,
    filename: Ptr,
    output: Ptr,
    first_process_value: u32,
    second_process_value: u32,
    duration_scale: i32,
    first_target_value: Ptr,
    second_target_value: Ptr,
    target: Ptr,
    update_process: u8,
    voice_mode: u8,
    exit_on_lip_file: u8,
    use_lip_file: u8,
    allow_first_target: u8,
) -> f32 {
    if !typed_call!(
        crate::forms::FAMILY,
        0x0057_4900,
        crate::forms::unplaced_a_005::inventory::ref_byte_at_81(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return 0.0;
    }
    e.with_stack(8, |e, filename_string| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(
                e,
                crate::word_as(filename_string),
                crate::word_as(filename)
            )
        );
        let result = if filename.is_null() {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                .into_ret()
                .ptr::<u8>();
            e.vcall(process.addr(), 0x37c, &args![]);
            e.vcall(this.addr(), 0x2d4, &args![first_process_value]);
            e.vcall(this.addr(), 0x2dc, &args![second_process_value]);
            0.0
        } else {
            e.with_stack(0x200, |e, path| {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                    .into_ret()
                    .ptr::<u8>();
                let mut lip = e.vcall(process.addr(), 0x37c, &args![]).ptr::<u8>();
                e.vcall(this.addr(), 0x2d4, &args![first_process_value]);
                e.vcall(this.addr(), 0x2dc, &args![second_process_value]);
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(path),
                        crate::word_as(0x200u32),
                        crate::word_as(filename)
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0093_4250,
                    crate::ai::mobile_object_dialogue::stop_current_dialogue(
                        e,
                        crate::word_as(this)
                    )
                );
                let player = e.global::<u32>(0x011d_ea3c);
                let is_player = this.addr() == player;
                let play_directly = is_player || voice_mode != 0;
                let distance = typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_23b0,
                    crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                        e,
                        crate::word_as(this),
                        crate::word_as(player),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .f64();
                let distance_limit = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(0x011c_d378u32))
                )
                .into_ret()
                .u32();
                let mut follow_object = Ptr::NULL;
                let current_player = e.global::<u32>(0x011d_ea3c);
                if distance < e.mem.i32(distance_limit) as f64
                    && (!is_player
                        || typed_call!(
                            crate::game_update::FAMILY,
                            0x004e_af60,
                            crate::game_update::readers::third_person(
                                e,
                                crate::word_as(current_player)
                            )
                        )
                        .into_ret()
                        .bool())
                {
                    follow_object = e.vcall(this.addr(), 0x1b8, &args![0u32]).ptr::<u8>();
                }
                if lip.is_null() {
                    let mut continue_after_lip = true;
                    let mut reset_idle = use_lip_file == 0;
                    if use_lip_file != 0 {
                        let process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                                .into_ret()
                                .ptr::<u8>();
                        if e.vcall(process.addr(), 0x378, &args![]).bool() {
                            reset_idle = true;
                        } else if typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004d_5ad0,
                            crate::cell_refs::reference_updates::test_string_copy_into(
                                e,
                                crate::word_as(filename_string)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            if exit_on_lip_file != 0 {
                                let process = typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, this)
                                )
                                .into_ret()
                                .ptr::<u8>();
                                e.vcall(process.addr(), 0x370, &args![1u32]);
                                let process = typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, this)
                                )
                                .into_ret()
                                .ptr::<u8>();
                                e.vcall(process.addr(), 0x154, &args![1u32]);
                                let name_id = typed_call!(
                                    leaf::FAMILY,
                                    0x0055_9450,
                                    leaf::word_at_0(e, filename_string)
                                );
                                typed_call!(
                                    crate::ai::FAMILY,
                                    0x0090_5f30,
                                    crate::ai::process_tasks::ni_pointer_invoke_scope_guard_begin(
                                        e,
                                        crate::word_as(0x011f_11e0u32),
                                        crate::word_as(this),
                                        crate::word_as(name_id)
                                    )
                                );
                                continue_after_lip = false;
                            } else {
                                lip = typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x004d_52d0,
                                    crate::cell_refs::methods::lip_synch_anim_load_from_file(
                                        e,
                                        crate::word_as(filename_string)
                                    )
                                )
                                .into_ret()
                                .ptr::<u8>();
                                if lip.is_null() {
                                    let setting = typed_call!(
                                        crate::game_update::FAMILY,
                                        0x0040_3e20,
                                        crate::game_update::readers::setting_float(
                                            e,
                                            crate::word_as(0x011d_32c4u32)
                                        )
                                    )
                                    .into_ret()
                                    .u32();
                                    let value = e.mem.f32(setting);
                                    e.mem.set_f32(0x011d_951c, quiet_f32(value));
                                }
                                let process = typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, this)
                                )
                                .into_ret()
                                .ptr::<u8>();
                                e.vcall(process.addr(), 0x370, &args![0u32]);
                            }
                        }
                    }
                    if !continue_after_lip {
                        return 0.0;
                    }
                    if reset_idle {
                        let object = e.vcall(this.addr(), 0x1b8, &args![0u32]).ptr::<u8>();
                        if !object.is_null() {
                            e.vcall(object.addr(), 0x124, &args![0x0108_4d70u32]);
                        }
                        let process =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                                .into_ret()
                                .ptr::<u8>();
                        if e.vcall(process.addr(), 0x378, &args![]).bool() {
                            // 0093487b-0093488e: `PUSH 0`, the form id, `ADD ESP,8`.
                            let actor_id =
                                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                            typed_call!(
                                crate::ai::FAMILY,
                                0x0093_5f00,
                                crate::ai::mobile_object_dialogue::say_cancel_callback(
                                    e,
                                    crate::word_as(actor_id),
                                    crate::word_as(0u32)
                                )
                            );
                            let process =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                                    .into_ret()
                                    .ptr::<u8>();
                            e.vcall(process.addr(), 0x374, &args![0u32]);
                        }
                    }
                }
                let idle = e.vcall(this.addr(), 0x1e4, &args![]).ptr::<u8>();
                if !idle.is_null() {
                    if !first_target_value.is_null() || allow_first_target != 0 {
                        let process = e.get(this, MobileObject::pCurrentProcess);
                        let mode = 2 + u32::from(!first_target_value.is_null());
                        e.vcall(
                            process.addr(),
                            0x44,
                            &args![this, first_target_value, mode, 0u32, 1u32, 1u32],
                        );
                    }
                    if !target.is_null() && target.addr() != this.addr() {
                        let actor_eligible = e.vcall(target.addr(), 0xfc, &args![]).bool()
                            || e.vcall(target.addr(), 0x100, &args![]).bool();
                        if actor_eligible {
                            let mut should_move = true;
                            if e.vcall(target.addr(), 0x100, &args![]).bool() {
                                let package = typed_call!(
                                    crate::ai_queries::FAMILY,
                                    0x0093_44a0,
                                    crate::ai_queries::queries::current_package(
                                        e,
                                        crate::word_as(target)
                                    )
                                )
                                .into_ret()
                                .ptr::<()>();
                                if !package.is_null()
                                    && typed_call!(
                                        crate::ai::FAMILY,
                                        0x005f_36f0,
                                        crate::ai::movement::word_at_34(e, crate::word_as(package))
                                    )
                                    .into_ret()
                                    .u32()
                                        != 0
                                {
                                    should_move = false;
                                }
                            }
                            if !second_target_value.is_null() || should_move {
                                let process = typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, target)
                                )
                                .into_ret()
                                .ptr::<u8>();
                                let mode = 2 + u32::from(!second_target_value.is_null());
                                e.vcall(
                                    process.addr(),
                                    0x44,
                                    &args![target, second_target_value, mode, 0u32, 1u32, 1u32],
                                );
                            }
                        }
                    }
                }
                let mut lip_time = 0.0f32;
                if !lip.is_null() {
                    let frames = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, lip));
                    let divisor: f64 = e.global(0x0101_db88);
                    lip_time = (x87_step(frames as f64) / divisor).single();
                    let interval: f32 = e.global(0x0101_df44);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_5930,
                        crate::cell_refs::reference_queries::test_combine(
                            e,
                            crate::word_as(lip),
                            crate::word_as(follow_object),
                            crate::word_as(quiet_f32(interval))
                        )
                    );
                }
                if update_process != 0
                    && !typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<u8>()
                        .is_null()
                {
                    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<u8>();
                    e.vcall(process.addr(), 0x2ec, &args![first_process_value]);
                }
                // JIP LN NVSE's `bVoiceModulationFix` (switch 13; step 3.9-GE, PLAN-3.9 O13) at
                // `0x934AC8`: the seam answers the flags (0x80000 added unless the base form's
                // flag 0x2000 is set). One load while the switch is off.
                let jip = if e.jip_patches()
                    & engine_core::extend::jip_patches::VOICE_MODULATION_FIX
                    != 0
                {
                    e.site(0x0093_4ac8, &[this.addr()])
                } else {
                    None
                };
                let mut flags = jip.unwrap_or(0x104);
                let sound = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_3fa0,
                    crate::forms::run_005e::explosion_id(e, crate::word_as(this))
                )
                .into_ret()
                .ptr::<u8>();
                if !sound.is_null()
                    && !typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, sound))
                        .into_ret()
                        .ptr::<u8>()
                        .is_null()
                {
                    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, sound));
                }
                flags |= if play_directly { 1 } else { 2 };
                e.with_stack(12, |e, instance| {
                    let audio = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_3a70,
                        crate::game_update::readers::audio(e)
                    )
                    .into_ret()
                    .ptr::<u8>();
                    let created = e
                        .call(0x00ad_7480, &args![audio, instance, path, flags, 0u32])
                        .ptr::<u8>();
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8900,
                        crate::extra_data::access::sound_handle_copy(
                            e,
                            crate::word_as(output),
                            crate::word_as(created)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(instance))
                    );
                });
                let audio = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_9060,
                    crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
                ))
                .ptr::<u8>();
                let mut callback_actor = this.cast();
                if !target.is_null() && e.vcall(target.addr(), 0x100, &args![]).bool() {
                    callback_actor = target;
                }
                let actor_id = typed_call!(
                    leaf::FAMILY,
                    0x0084_e3a0,
                    leaf::word_at_c(e, callback_actor)
                );
                let handle_id = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, output));
                engine_core::typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_c050,
                    crate::audio::bsaudiomanager::fn_00adc050(
                        e,
                        crate::word_as(audio),
                        crate::word_as(handle_id),
                        crate::word_as(0x0093_5f00u32),
                        crate::word_as(actor_id)
                    )
                );
                if !play_directly {
                    let position = e.vcall(this.addr(), 0x1f4, &args![]).ptr::<u8>();
                    let x = e.mem.f32(position.addr());
                    let y = e.mem.f32(position.addr() + 4);
                    let z = e.mem.f32(position.addr() + 8);
                    let max =
                        to_float(
                            typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_90d0,
                        crate::cell_refs::methods::tesobjectrefr_query_object_sound_range_max(e)
                    )
                            .into_ret()
                            .f64(),
                        );
                    let min =
                        to_float(
                            typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_90b0,
                        crate::cell_refs::methods::tesobjectrefr_query_object_sound_range_min(e)
                    )
                            .into_ret()
                            .f64(),
                        );
                    typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8be0,
                        crate::bs_audio::handle::set_min_max(
                            e,
                            crate::word_as(output),
                            crate::word_as(min),
                            crate::word_as(max)
                        )
                    );
                    e.call(
                        0x00ad_8b60,
                        &args![output, quiet_f32(x), quiet_f32(y), quiet_f32(z)],
                    );
                    let object = e.vcall(this.addr(), 0x1d0, &args![]).ptr::<u8>();
                    typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8f20,
                        crate::bs_audio::handle::set_object_to_follow(
                            e,
                            crate::word_as(output),
                            crate::word_as(object)
                        )
                    );
                } else {
                    let setting = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(0x011e_060cu32)
                        )
                    )
                    .into_ret()
                    .u32();
                    let factor: f64 = e.global(0x0101_7a40);
                    let attenuation_float = (x87_step(e.mem.f32(setting) as f64) * factor).value();
                    let attenuation = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_62c0,
                        crate::crt::math::ftol2_sse(e, attenuation_float)
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_89b0,
                        crate::bs_audio::handle::set_static_attenuation(
                            e,
                            crate::word_as(output),
                            crate::word_as(attenuation)
                        )
                    );
                }
                let duration = if !lip.is_null() {
                    let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_5a90,
                        crate::cell_refs::run_004d5930::fn_004d5a90(e, crate::word_as(lip))
                    ))
                    .f64();
                    let second = typed_call!(
                        crate::ai::FAMILY,
                        0x008a_2d20,
                        crate::ai::actor_p3::fn_008a2d20(e)
                    )
                    .into_ret()
                    .f64();
                    let thousand: f64 = e.global(0x0101_7b70);
                    let delay = ((x87_step(first) + second) * thousand).single();
                    let delay_ms = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_62c0,
                        crate::crt::math::ftol2_sse(e, delay as f64)
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8870,
                        crate::bs_audio::handle::play_after(
                            e,
                            crate::word_as(output),
                            crate::word_as(delay_ms),
                            crate::word_as(0u32)
                        )
                    );
                    let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_5a90,
                        crate::cell_refs::run_004d5930::fn_004d5a90(e, crate::word_as(lip))
                    ))
                    .f64();
                    let second = typed_call!(
                        crate::ai::FAMILY,
                        0x008a_2d20,
                        crate::ai::actor_p3::fn_008a2d20(e)
                    )
                    .into_ret()
                    .f64();
                    let mut duration = (x87_step(first) + second).single();
                    let zero: f64 = e.global(0x0101_2060);
                    if (lip_time as f64) > zero {
                        duration = to_float(duration as f64 + lip_time as f64);
                    } else if typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8b30,
                        crate::bs_audio::handle::get_duration(e, crate::word_as(output))
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        let milliseconds = typed_call!(
                            crate::bs_audio::FAMILY,
                            0x00ad_8b30,
                            crate::bs_audio::handle::get_duration(e, crate::word_as(output))
                        )
                        .into_ret()
                        .i32();
                        let divisor: f64 = e.global(0x0101_7b70);
                        duration =
                            (x87_step(milliseconds as f64) / divisor + duration as f64).single();
                    } else {
                        let setting = typed_call!(
                            crate::game_update::FAMILY,
                            0x0040_3e20,
                            crate::game_update::readers::setting_float(
                                e,
                                crate::word_as(0x011c_d0bcu32)
                            )
                        )
                        .into_ret()
                        .u32();
                        duration = (x87_step(e.mem.f32(setting) as f64) * duration_scale as f64
                            + duration as f64)
                            .single();
                    }
                    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<u8>();
                    let truncated = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_62c0,
                        crate::crt::math::ftol2_sse(e, delay as f64)
                    )
                    .into_ret()
                    .u32();
                    let clock = typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394u32))
                    )
                    .into_ret()
                    .u32();
                    e.vcall(process.addr(), 0x74c, &args![clock.wrapping_add(truncated)]);
                    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<u8>();
                    e.vcall(process.addr(), 0x744, &args![lip]);
                    duration
                } else {
                    typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8870,
                        crate::bs_audio::handle::play_after(
                            e,
                            crate::word_as(output),
                            crate::word_as(1u32),
                            crate::word_as(0u32)
                        )
                    );
                    let setting = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(0x011c_d0bcu32)
                        )
                    )
                    .into_ret()
                    .u32();
                    to_float(e.mem.f32(setting) as f64 * duration_scale as f64)
                };
                if e.get(this, MobileObject::bTalkingToPlayer) {
                    e.set(this, MobileObject::bSpeakingDone, false);
                }
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                    .into_ret()
                    .ptr::<u8>();
                e.with_stack(12, |e, copied| {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8900,
                        crate::extra_data::access::sound_handle_copy(
                            e,
                            crate::word_as(copied),
                            crate::word_as(output)
                        )
                    );
                    let first = e.mem.u32(copied.addr());
                    let second = e.mem.u32(copied.addr() + 4);
                    let third = e.mem.u32(copied.addr() + 8);
                    e.vcall(process.addr(), 0x490, &args![0u32, first, second, third]);
                });
                if !lip.is_null() {
                    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<u8>();
                    let current = e.vcall(process.addr(), 0x748, &args![]).ptr::<u8>();
                    if current != lip {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004d_5850,
                            crate::cell_refs::destroy::lip_synch_anim_scalar_deleting_destructor(
                                e,
                                crate::word_as(lip),
                                crate::word_as(1u32)
                            )
                        );
                    }
                    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<u8>();
                    e.vcall(process.addr(), 0x380, &args![0u32]);
                    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<u8>();
                    e.vcall(process.addr(), 0x370, &args![0u32]);
                }
                duration
            })
        };
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(filename_string))
        );
        result
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0093_0c70, mobile_object_init_havok(Ptr<MobileObject>)),
        entry!(
            0x0093_44d0,
            fn_009344d0(
                Ptr<MobileObject>,
                Ptr,
                Ptr,
                u32,
                u32,
                i32,
                Ptr,
                Ptr,
                Ptr,
                u8,
                u8,
                u8,
                u8,
                u8,
            ) -> f32
        ),
    ]
}
