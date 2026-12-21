use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 009ac9c0
/// Optionally creates an explosion, applies the game entry point damage
/// multiplier, attaches actor cause and performs the post-creation callbacks.
// open: compiler SEH cleanup for allocated explosion and actor-cause temporaries is not modeled.
#[allow(clippy::too_many_arguments)]
pub fn fn_009ac9c0(
    e: &mut Engine,
    definition: Ptr,
    owner: Ptr,
    actor_cause: Ptr,
    cell: Ptr,
    x: u32,
    y: u32,
    z: u32,
    m00: u32,
    m01: u32,
    m02: u32,
    m10: u32,
    m11: u32,
    m12: u32,
    m20: u32,
    m21: u32,
    m22: u32,
) -> Ptr {
    let player = Ptr::new(e.global::<u32>(0x011d_ea3c));
    let mut damage_multiplier = 1.0f32;
    let mut explosion = Ptr::new(0);

    if !definition.is_null() {
        // 9ac9fd, 9aca2e: the owner given to the constructor (9acb53) is this local,
        // the projectile's shooter when slot 0x224 says the owner is a projectile.
        let mut constructor_owner = owner;
        if !owner.is_null() {
            if e.vcall(owner.addr(), 0x224, &args![]).bool() {
                // 009aca23..009aca58: JIP's G30 (a fix) reads the shooter at +0xFC and runs the
                // entry point for any actor shooter with the projectile's weapon; the seam
                // answers the multiplier (words: the projectile, the multiplier's bits). One
                // load while JIP is not installed.
                let jip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                    e.site(0x009a_ca23, &[owner.addr(), damage_multiplier.to_bits()])
                } else {
                    None
                };
                let shooter = match jip {
                    Some(multiplier) => {
                        damage_multiplier = f32::from_bits(multiplier);
                        Ptr::new(e.mem.u32(owner.addr() + 0xfc))
                    }
                    None => typed_call!(
                        crate::setup::FAMILY,
                        0x0087_4480,
                        crate::setup::pass::word_fc(e, crate::word_as(owner))
                    )
                    .into_ret()
                    .ptr::<()>(),
                };
                constructor_owner = shooter;
                if jip.is_none() && shooter == player {
                    let entry_value = typed_call!(
                        crate::scene::FAMILY,
                        0x0047_6c90,
                        crate::scene::frame::word_at_f8(e, crate::word_as(owner))
                    )
                    .into_ret()
                    .u32();
                    e.with_stack(4, |e, output| {
                        e.mem.set_f32(output.addr(), damage_multiplier);
                        e.call(0x005e_58f0, &args![0x48u32, player, entry_value, output]);
                        damage_multiplier = e.mem.f32(output.addr());
                    });
                }
            } else if owner == player {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player))
                    .into_ret()
                    .ptr::<()>();
                let saved_object = if process.is_null() {
                    0
                } else {
                    e.vcall(process.addr(), 0x148, &args![]).u32()
                };
                let entry_value = if saved_object == 0 {
                    0
                } else {
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, saved_object))
                };
                e.with_stack(4, |e, output| {
                    e.mem.set_f32(output.addr(), damage_multiplier);
                    e.call(0x005e_58f0, &args![0x48u32, player, entry_value, output]);
                    damage_multiplier = e.mem.f32(output.addr());
                });
            }
        }

        let allocation = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x104u32))
        )
        .into_ret()
        .ptr::<()>();
        if !allocation.is_null() {
            explosion = typed_call!(
                crate::ai::FAMILY,
                0x009a_c200,
                crate::ai::explosion::explosion_ctor_ov2(
                    e,
                    crate::word_as(allocation),
                    crate::word_as(definition),
                    crate::word_as(constructor_owner),
                    crate::word_as(cell),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(m00),
                    crate::word_as(m01),
                    crate::word_as(m02),
                    crate::word_as(m10),
                    crate::word_as(m11),
                    crate::word_as(m12),
                    crate::word_as(m20),
                    crate::word_as(m21),
                    crate::word_as(m22)
                )
            )
            .into_ret()
            .ptr();
        }

        // 9ac9f7 JZ 9acb9f: a null definition skips this scaling. A failed allocation
        // does not (9acb82 reaches it with a null explosion).
        let base_damage = typed_call!(
            crate::forms::FAMILY,
            0x0064_4930,
            crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(explosion))
        )
        .into_ret()
        .f32();
        let scaled_damage = quiet_f32(((base_damage as f64) * (damage_multiplier as f64)) as f32);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_7880,
            crate::magic::effect_setting::set_float_94(
                e,
                crate::word_as(explosion),
                crate::word_as(scaled_damage)
            )
        );
    }

    if !explosion.is_null() {
        let current_owner: Ptr = typed_call!(
            crate::ai::FAMILY,
            0x009a_cce0,
            crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(explosion))
        )
        .into_ret()
        .ptr();
        if !current_owner.is_null() {
            let attached_actor_cause = if e.vcall(current_owner.addr(), 0x100, &args![]).bool() {
                let allocation = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0x1cu32))
                )
                .into_ret()
                .ptr::<()>();
                if allocation.is_null() {
                    0
                } else {
                    let owner: Ptr = typed_call!(
                        crate::ai::FAMILY,
                        0x009a_cce0,
                        crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(explosion))
                    )
                    .into_ret()
                    .ptr();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0066_e010,
                        crate::forms::component_queries::construct(
                            e,
                            crate::word_as(allocation),
                            crate::word_as(owner)
                        )
                    )
                    .addr()
                }
            } else {
                let current_owner: Ptr = typed_call!(
                    crate::ai::FAMILY,
                    0x009a_cce0,
                    crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(explosion))
                )
                .into_ret()
                .ptr();
                e.vcall(current_owner.addr(), 0x168, &args![]).u32()
            };
            e.vcall(explosion.addr(), 0x164, &args![attached_actor_cause]);
        }

        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_c7d0,
            crate::cell_refs::refr_members::set_fade_node_reference(
                e,
                crate::word_as(explosion),
                crate::word_as(actor_cause)
            )
        );
        if !actor_cause.is_null()
            && typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_2c80,
                crate::refr_3d::queries::fn_00572c80(e, crate::word_as(actor_cause))
            )
            .into_ret()
            .bool()
        {
            e.vcall(actor_cause.addr(), 0x48, &args![4u32]);
        }
        if !typed_call!(
            crate::ai::FAMILY,
            0x008c_7aa0,
            crate::ai::actor_update::thread_is_special(e)
        )
        .into_ret()
        .bool()
        {
            e.vcall(explosion.addr(), 0x304, &args![]);
        } else {
            // 009accb2: `004537b0` takes no stack word (plain RET); the pushed explosion
            // is the word of `0087ae60` (RET 4).
            let process = typed_call!(
                crate::ai::FAMILY,
                0x0045_37b0,
                crate::ai::actor_update::current_object(e)
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_ae60,
                crate::task_queue::interface::fn_0087ae60(
                    e,
                    crate::word_as(process),
                    crate::word_as(explosion)
                )
            );
        }
    }
    explosion
}

// Typed from 009acd60
/// `Explosion::Initialize` (Xbox PDB): creates the high process if absent,
/// computes explosion power and image-space effects, initializes water and
/// 3D, spawns its impact placed object, attaches the reference, starts sound,
/// and registers a newly created process. The PC disassembly fixes the call order and all pending stack
/// arguments. The debug-scope TLS pair has no gameplay state.
// open: compiler SEH cleanup for the high process and sound temporaries.
pub fn explosion_initialize(e: &mut Engine, this: Ptr) {
    let scene_manager = e.global::<u32>(0x011d_df38);
    let scene_mode = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(scene_manager))
    )
    .into_ret()
    .bool();
    let needs_process = e.mem.u32(this.addr() + 0x68) == 0;
    if needs_process {
        let allocation = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x46cu32))
        )
        .into_ret()
        .ptr::<()>();
        let process = if allocation.is_null() {
            Ptr::NULL
        } else {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_7510,
                crate::ai::high_process::high_process_high_process(e, crate::word_as(allocation))
            ))
            .ptr::<()>()
        };
        e.mem.set_u32(this.addr() + 0x68, process.addr());
    }

    e.with_stack(0xb0, |e, frame| {
        let difference = Ptr::<()>::new(frame.addr() + 0x10);
        let world_position = e.vcall(this.addr(), 0x1f4, &args![]).ptr::<()>();
        let player = e.global::<u32>(0x011d_ea3c);
        let player_position = e.vcall(player, 0x1f4, &args![]).ptr::<()>();
        let distance_vector = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(player_position),
                crate::word_as(difference),
                crate::word_as(world_position)
            )
        )
        .into_ret()
        .ptr::<()>();
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(distance_vector))
        )
        .into_ret()
        .f32();
        let radius = typed_call!(
            crate::forms::FAMILY,
            0x0064_4930,
            crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))
        )
        .into_ret()
        .f32();
        let power = typed_call!(
            crate::forms::FAMILY,
            0x0064_7920,
            crate::forms::impact_records::combat_formulas_calc_explosion_power(
                e,
                crate::word_as(radius),
                crate::word_as(distance)
            )
        )
        .into_ret()
        .f32();
        let threshold = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0520u32))
        )
        .into_ret()
        .ptr::<()>();
        let in_face = e.mem.f32(threshold.addr()) < power && e.mem.u8(this.addr() + 0xd8) == 0;
        if in_face {
            // 009acec6: JIP's G124 (its own) gives no image space while its hit effects are
            // off; the seam answers it (no words), no answer calls the exe's getter. One load
            // while JIP is not installed.
            let jip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
                e.site(0x009a_cec6, &[])
            } else {
                None
            };
            let modifier: Ptr = match jip {
                Some(modifier) => Ptr::new(modifier),
                None => engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009a_d630,
                    crate::ai::methods::tes_image_space_modifier_get_explosion_in_face(e)
                ))
                .ptr(),
            };
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_99a0,
                crate::cell_refs::scene_effects::form_trigger(
                    e,
                    crate::word_as(modifier),
                    crate::word_as(1.0f32),
                    crate::word_as(0u32)
                )
            );
        }

        typed_call!(
            crate::ai::FAMILY,
            0x009b_2940,
            crate::ai::explosion::fn_009b2940(e, crate::word_as(this))
        )
        .into_ret()
        .bool();
        // Keep this through the registry so Initialize's existing regression
        // doubles can still isolate its 3D initialization branch.
        typed_call!(
            crate::ai::FAMILY,
            0x009a_d670,
            crate::ai::explosion::explosion_init_3d(e, crate::word_as(this))
        );
        let distant = typed_call!(
            crate::ai::FAMILY,
            0x009a_d5f0,
            crate::ai::actor_step::without_cell(e, crate::word_as(this))
        )
        .into_ret()
        .bool();
        if distant {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_cd00,
                crate::ai::methods::explosion_attach_distant(e, crate::word_as(this))
            );
        } else {
            if !scene_mode {
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                // Folded 004fd380 reads BGSExplosion::pImpactPlacedObject
                // (Xbox PDB), at PC +0x70.
                let impact_placed_object = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004f_d380,
                    crate::cell_refs::records::tes_world_space_get_parent_world_simple(
                        e,
                        crate::word_as(base)
                    )
                )
                .addr();
                if impact_placed_object != 0 {
                    // Three zero pushes precede this no-argument getter and
                    // belong to 004698a0 (RET 0x20), not to the getter.
                    let worldspace = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_5d70,
                        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                            e,
                            crate::word_as(this)
                        )
                    )
                    .into_ret()
                    .u32();
                    let cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    let rotation = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0043_0830,
                        crate::extra_data::objects::angles_of(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
                    let base = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    let impact_placed_object = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004f_d380,
                        crate::cell_refs::records::tes_world_space_get_parent_world_simple(
                            e,
                            crate::word_as(base)
                        )
                    )
                    .addr();
                    let data_handler = e.global::<u32>(0x011c_3f2c);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0046_98a0,
                        crate::forms::plugin_loading::place_reference_in_world(
                            e,
                            crate::word_as(data_handler),
                            crate::word_as(impact_placed_object),
                            crate::word_as(position),
                            crate::word_as(rotation),
                            crate::word_as(cell),
                            crate::word_as(worldspace),
                            crate::word_as(0u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                }

                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                let radiation_radius = e.inline_helper().call(0x009a_d5a0, &args![base]).f32();
                let zero = e.global::<f64>(0x0101_2060);
                if radiation_radius as f64 > zero {
                    let base = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    let radiation = typed_call!(
                        crate::ai::FAMILY,
                        0x008d_01e0,
                        crate::ai::run_008cfbc0::speed(e, crate::word_as(base))
                    )
                    .into_ret()
                    .f32();
                    let zero = e.global::<f64>(0x0101_2060);
                    if radiation as f64 > zero {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x009b_13a0,
                            crate::ai::explosion::fn_009b13a0(e, crate::word_as(this))
                        );
                        let base = typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_81e0,
                            crate::extra_data::access::save_form(e, crate::word_as(this))
                        )
                        .into_ret()
                        .u32();
                        let radius = e.inline_helper().call(0x009a_d5a0, &args![base]).f32();
                        let extra = typed_call!(
                            crate::scripts::FAMILY,
                            0x005d_43c0,
                            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                                e,
                                crate::word_as(this)
                            )
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_2220,
                            crate::extra_data::followers::set_radius(
                                e,
                                crate::word_as(extra),
                                crate::word_as(radius)
                            )
                        );
                        e.vcall(this.addr(), 0x48, &args![0x4000_0000u32]);
                    }
                }
            }

            typed_call!(
                crate::ai::FAMILY,
                0x009b_1260,
                crate::ai::methods::explosion_attach_light(e, crate::word_as(this))
            );
            e.vcall(this.addr(), 0x1c4, &args![]);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if cell != 0 {
                if !scene_mode {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_ca90,
                        crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                            e,
                            crate::word_as(cell),
                            crate::word_as(this)
                        )
                    );
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_8230,
                    crate::cell_refs::scene_effects::tes_object_cell_add_reference(
                        e,
                        crate::word_as(cell),
                        crate::word_as(this),
                        crate::word_as(0u32)
                    )
                );
            }

            let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
            if node != 0 {
                let threshold = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0520u32))
                )
                .into_ret()
                .u32();
                let close = e.mem.f32(threshold) < power && e.mem.u8(this.addr() + 0xd8) == 0;
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(node),
                        crate::word_as(u32::from(close))
                    )
                );
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_97a0,
                    crate::cell_refs::components::tesobjectcell_query_argument(
                        e,
                        crate::word_as(cell)
                    )
                )
                .addr()
                    != 0
                {
                    let scene = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_97a0,
                        crate::cell_refs::components::tesobjectcell_query_argument(
                            e,
                            crate::word_as(cell)
                        )
                    )
                    .addr();
                    e.vcall(scene, 0xdc, &args![node, 1u32]);
                }
            }
            let scene = if node == 0 {
                0
            } else {
                e.vcall(node, 0xc, &args![]).u32()
            };
            let object = if scene == 0 {
                0
            } else {
                e.vcall(scene, 0x10, &args![]).u32()
            };
            if object != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_6ab0,
                    crate::forms::operations::bgsdestructibleobjectform_update_offset(
                        e,
                        crate::word_as(object)
                    )
                );
            }
            let age = typed_call!(
                crate::scene::FAMILY,
                0x004b_6220,
                crate::scene::unplaced_a_004::lookup_text_key_time(
                    e,
                    crate::word_as(node),
                    crate::word_as(0x0102_054cu32),
                    crate::word_as(0x0103_275cu32)
                )
            )
            .into_ret()
            .f32();
            e.mem.set_f32(this.addr() + 0x90, quiet_f32(age));
        }

        if !scene_mode {
            let actor = e.vcall(this.addr(), 0x168, &args![]).u32();
            if actor != 0 {
                let process = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, actor));
                if process != 0 {
                    let process = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, actor));
                    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, process)) != 0 {
                        let process =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, actor));
                        let saved =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, process));
                        let exploded = typed_call!(
                            crate::dispatch::FAMILY,
                            0x009a_d610,
                            crate::dispatch::refs::word_cc(e, crate::word_as(this))
                        )
                        .into_ret()
                        .ptr::<()>();
                        let base = typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_81e0,
                            crate::extra_data::access::save_form(e, crate::word_as(this))
                        )
                        .into_ret()
                        .u32();
                        // The exploded reference and 2 were pushed before
                        // this no-argument getter; both belong to slot FC.
                        let sound_level = typed_call!(
                            crate::forms::FAMILY,
                            0x004f_b810,
                            crate::forms::bgs_explosion::get_sound_level_value(
                                e,
                                crate::word_as(base)
                            )
                        )
                        .into_ret()
                        .u32();
                        let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
                        let xyz = [
                            e.mem.u32(position),
                            e.mem.u32(position + 4),
                            e.mem.u32(position + 8),
                        ];
                        e.vcall(
                            saved,
                            0xfc,
                            &[
                                process,
                                xyz[0],
                                xyz[1],
                                xyz[2],
                                sound_level,
                                2,
                                exploded.addr(),
                            ],
                        );
                    }
                }
            }

            e.inline_helper().call(0x009b_1090, &args![this]);
            let first_valid = typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(this.addr() + 0xac))
            )
            .into_ret()
            .bool();
            // 009ad2c5: JIP's G125 (its own) skips the shake while its hit effects are off; the
            // seam answers 1 to skip (words: the explosion). One load while JIP is not
            // installed.
            let skip_shake = |e: &mut Engine| {
                e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
                    && e.site(0x009a_d2c5, &[this.addr()])
                        .is_some_and(|skip| skip & 0xff != 0)
            };
            if (first_valid
                || typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8ce0,
                    crate::bs_audio::handle::is_valid(e, crate::word_as(this.addr() + 0xb8))
                )
                .into_ret()
                .bool())
                && !skip_shake(e)
            {
                let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
                let setting = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0280u32))
                )
                .into_ret()
                .u32();
                let shake =
                    ((e.mem.f32(this.addr() + 0x94) as f64) * (e.mem.f32(setting) as f64)) as f32;
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008d_1960,
                    crate::ai::camera_shake::shake(
                        e,
                        crate::word_as(shake),
                        crate::word_as(position)
                    )
                );
            }

            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if cell != 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x004f_b970,
                    crate::forms::fields::read_u8_at_d9(e, crate::word_as(this))
                )
                .into_ret()
                .bool()
            {
                let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
                let mut xyz = [
                    e.mem.u32(position),
                    e.mem.u32(position + 4),
                    e.mem.u32(position + 8),
                ];
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                xyz[2] = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_71e0,
                    crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                        e,
                        crate::word_as(cell)
                    )
                )
                .into_ret()
                .f32()
                .to_bits();
                let radius = typed_call!(
                    crate::forms::FAMILY,
                    0x0064_4930,
                    crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))
                )
                .into_ret()
                .f32();
                let setting = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0da4u32))
                )
                .into_ret()
                .u32();
                let effect_radius = ((radius as f64) / e.mem.f32(setting) as f64) as f32;
                let matrix = Ptr::<()>::new(frame.addr() + 0x54);
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
                let heading = quiet_f32(
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_4240,
                        crate::cell_refs::operations::query_elapsed_time_owner(e)
                    )
                    .into_ret()
                    .f32(),
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_0c90,
                    crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                        e,
                        crate::word_as(matrix),
                        crate::word_as(heading)
                    )
                );
                // MOVSD.REP captures the by-value matrix before either
                // callback below can alter its stack storage.
                let matrix_words: Vec<_> = (0..9)
                    .map(|index| e.mem.u32(matrix.addr() + index * 4))
                    .collect();
                let particle = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(0x011d_0ce4u32))
                )
                .into_ret()
                .u32();
                let player = e.global::<u32>(0x011d_ea3c);
                let world = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
                )
                .into_ret()
                .u32();
                let mut effect_args = vec![world, 1.0f32.to_bits(), particle];
                effect_args.extend(matrix_words);
                effect_args.extend(xyz);
                effect_args.extend([effect_radius.to_bits(), 7, 0]);
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_9210,
                    crate::magic::temp_effects::bs_temp_effect_particle_create(
                        e,
                        crate::word_as(effect_args[0]),
                        crate::word_as(effect_args[1]),
                        crate::word_as(effect_args[2]),
                        crate::word_as(effect_args[3]),
                        crate::word_as(effect_args[4]),
                        crate::word_as(effect_args[5]),
                        crate::word_as(effect_args[6]),
                        crate::word_as(effect_args[7]),
                        crate::word_as(effect_args[8]),
                        crate::word_as(effect_args[9]),
                        crate::word_as(effect_args[10]),
                        crate::word_as(effect_args[11]),
                        crate::word_as(effect_args[12]),
                        crate::word_as(effect_args[13]),
                        crate::word_as(effect_args[14]),
                        crate::word_as(effect_args[15]),
                        crate::word_as(effect_args[16]),
                        crate::word_as(effect_args[17])
                    )
                );

                let handle = Ptr::<()>::new(frame.addr() + 0x38);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a250,
                    crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
                );
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                )
                .into_ret()
                .u32();
                let temporary = Ptr::<()>::new(frame.addr() + 4);
                let sound = e
                    .call(
                        0x00ad_7550,
                        &args![audio, temporary, 0x0108_f10cu32, 0x102u32],
                    )
                    .u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(handle),
                        crate::word_as(sound)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
                );
                if typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8ce0,
                    crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
                )
                .into_ret()
                .bool()
                {
                    let sound_xyz = xyz.map(|bits| quiet_f32(f32::from_bits(bits)).to_bits());
                    e.call(
                        0x00ad_8b60,
                        &[handle.addr(), sound_xyz[0], sound_xyz[1], sound_xyz[2]],
                    );
                    typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8830,
                        crate::bs_audio::handle::play(
                            e,
                            crate::word_as(handle),
                            crate::word_as(0u32)
                        )
                    );
                }
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            }
        }

        let debug_setting = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0a78u32))
        )
        .into_ret()
        .u32();
        if e.mem.i32(debug_setting) > 0 {
            let color = Ptr::<()>::new(frame.addr() + 0x74);
            let alpha = quiet_f32(e.global::<f32>(0x0102_3934));
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(color),
                    crate::word_as(1.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(alpha)
                )
            );
            let size = quiet_f32(e.global::<f32>(0x0101_84f4));
            let point = typed_call!(
                crate::forms::FAMILY,
                0x004b_29b0,
                crate::forms::impact_records::make_tri_point(
                    e,
                    crate::word_as(size),
                    crate::word_as(color),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(point))
            );
            let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(point),
                    crate::word_as(position)
                )
            );
            let duration = quiet_f32(e.global::<f32>(0x0101_7b78));
            let tes = e.global::<u32>(0x011d_ea10);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8e20,
                crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                    e,
                    crate::word_as(tes),
                    crate::word_as(point),
                    crate::word_as(duration)
                )
            );
        }

        if needs_process {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_d450,
                crate::ai::process_lists::add_reference(
                    e,
                    crate::word_as(0x011e_0e80u32),
                    crate::word_as(this),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        let script_setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(0x011c_7ae8u32))
        )
        .into_ret()
        .u32();
        if e.mem.u8(script_setting) != 0 {
            let value = Ptr::<()>::new(frame.addr());
            e.mem.set_u32(value.addr(), this.addr());
            typed_call!(
                crate::main_unit::FAMILY,
                0x0076_b660,
                crate::main_unit::methods::ni_t_pointer_list_base_add_head(
                    e,
                    crate::word_as(0x011c_7b8cu32),
                    crate::word_as(value)
                )
            );
        }
    });
}

// Typed from 009ad670
/// `Explosion::Init3D` (Xbox PDB): sets the loaded scene node and its scale,
/// builds debug blast-radius nodes and liquid actions when enabled, refreshes
/// the cell's Havok world, and starts the node's animation. The clone loop
/// rereads the debug setting each iteration, as the PC code does.
// open: compiler SEH cleanup for allocated shapes, actions, rigid-body cinfo,
// and cloning state on exceptions is not represented by the engine runtime.
pub fn explosion_init_3d(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr(), 0x1c8, &args![0u32]);
    let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
    if node == 0 {
        return;
    }

    let mut scale = 1.0f32;
    if typed_call!(
        crate::ai::FAMILY,
        0x009a_d5f0,
        crate::ai::actor_step::without_cell(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        let scene = e.vcall(node, 0xc, &args![]).u32();
        let fade = if scene == 0 {
            0
        } else {
            e.vcall(scene, 0x10, &args![]).u32()
        };
        if fade != 0 {
            let range = quiet_f32(e.global::<f32>(0x0101_6970));
            typed_call!(
                crate::culling::FAMILY,
                0x00b4_dfd0,
                crate::culling::fade::set_range(
                    e,
                    crate::word_as(fade),
                    crate::word_as(range),
                    crate::word_as(range)
                )
            );
        }
    }

    let debug_count = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0fe4u32))
    )
    .into_ret()
    .u32();
    if e.mem.i32(debug_count) == 0 {
        let radius_node = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(node),
                crate::word_as(0x0108_f1a8u32)
            )
        )
        .addr();
        if radius_node != 0 {
            let radius = typed_call!(
                crate::forms::FAMILY,
                0x0064_4930,
                crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))
            )
            .into_ret()
            .f64();
            let world_radius = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c490,
                crate::cell_refs::fields::modelloader_member_address_at_58(
                    e,
                    crate::word_as(radius_node)
                )
            )
            .addr();
            let world_radius = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(world_radius))
            )
            .into_ret()
            .f64();
            scale = quiet_f32((radius / world_radius) as f32);
        } else {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let display = if e.call(0x0047_4cb0, &args![base]).u32() == 0 {
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(base + 0x30)
                    )
                )
                .into_ret()
                .u32()
            } else {
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                e.vcall(base, 0x130, &args![]).u32()
            };
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
            e.call(0x005b_5e40, &args![0x0108_f16cu32, id, display]);
        }
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(
            e,
            crate::word_as(node),
            crate::word_as(quiet_f32(scale))
        )
    );
    let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );

    e.with_stack(0x240, |e, frame| {
        let frame = frame.addr();
        let rotation = frame + 0x1d0;
        let angles = typed_call!(crate::extra_data::FAMILY, 0x0043_0830, crate::extra_data::objects::angles_of(e, crate::word_as(this))).into_ret().u32();
        let xyz = [
            quiet_f32(f32::from_bits(e.mem.u32(angles))).to_bits(),
            quiet_f32(f32::from_bits(e.mem.u32(angles + 4))).to_bits(),
            quiet_f32(f32::from_bits(e.mem.u32(angles + 8))).to_bits(),
        ];
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        typed_call!(crate::nimain::FAMILY, 0x00a5_9780, crate::nimain::matrix3::from_euler_angles_zyx(e, crate::word_as(rotation), crate::word_as(xyz[2]), crate::word_as(xyz[1]), crate::word_as(xyz[0])));
        typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(node), crate::word_as(rotation)));

        let debug_count = typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0fe4u32))).into_ret().u32();
        if e.mem.i32(debug_count) > 1 {
            let large_scale = quiet_f32(e.global::<f32>(0x011a_5810));
            let base = typed_call!(crate::extra_data::FAMILY, 0x0041_81e0, crate::extra_data::access::save_form(e, crate::word_as(this))).into_ret().u32();
            typed_call!(crate::pathing::FAMILY, 0x006d_3b00, crate::pathing::pathfind_request_fields::set_target_radius(e, crate::word_as(base), crate::word_as(large_scale)));
            let lifetime = quiet_f32(e.global::<f32>(0x011a_580c));
            e.mem.set_f32(this.addr() + 0x8c, lifetime);

            let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            for word in 0..3 {
                let component = e.mem.u32(position + word * 4);
                e.mem.set_u32(frame + 0x1c4 + word * 4, component);
            }
            let name = typed_call!(crate::cell_refs::FAMILY, 0x0044_8a80, crate::cell_refs::fields::modelloader_read_addon_node_name(e)).into_ret().u32();
            let extra = typed_call!(crate::scene::FAMILY, 0x00a5_bdd0, crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(name))).addr();
            if extra != 0 {
                typed_call!(crate::forms::FAMILY, 0x0051_9230, crate::forms::operations::clear_2(e, crate::word_as(extra), crate::word_as(0x10u32), crate::word_as(1u32)));
            }

            let mut index = 0i32;
            loop {
                let debug_count = typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0fe4u32))).into_ret().u32();
                if index >= e.mem.i32(debug_count) {
                    break;
                }
                let cloning = frame + 0x19c;
                typed_call!(crate::cell_refs::FAMILY, 0x004a_d050, crate::cell_refs::operations::bipedanim_query_argument(e, crate::word_as(cloning), crate::word_as(1.0f32)));
                let raw = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))).into_ret().u32();
                let collision = if raw == 0 {
                    0
                } else {
                    typed_call!(crate::scene::FAMILY, 0x00a5_ecb0, crate::scene::node::node_new(e, crate::word_as(raw), crate::word_as(0u32))).addr()
                };

                let random_coordinate = |e: &mut Engine| {
                    let source = typed_call!(crate::forms::FAMILY, 0x0047_6c00, crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)).addr();
                    let random = typed_call!(crate::scene::FAMILY, 0x004d_fec0, crate::scene::unplaced_a_004::rng_signed_unit(e, crate::word_as(source))).into_ret().f64();
                    random * e.global::<f64>(0x0102_0758)
                };
                let x = quiet_f32((random_coordinate(e) + e.global::<f64>(0x0102_f070)) as f32);
                let y = quiet_f32(random_coordinate(e) as f32);
                let z = quiet_f32(random_coordinate(e) as f32);
                typed_call!(crate::forms::FAMILY, 0x004b_c1f0, crate::forms::run_004baf10::fn_004bc1f0(e, crate::word_as(collision), crate::word_as(z), crate::word_as(y), crate::word_as(x)));

                let raw = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))).into_ret().u32();
                let collision_object = if raw == 0 {
                    0
                } else {
                    typed_call!(crate::cell_refs::FAMILY, 0x0056_d580, crate::cell_refs::havok_members::collision_object_new(e, crate::word_as(raw), crate::word_as(collision))).addr()
                };
                let raw = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))).into_ret().u32();
                let shape = if raw == 0 {
                    0
                } else {
                    let radius = quiet_f32(e.global::<f32>(0x0102_918c));
                    typed_call!(crate::cell_refs::FAMILY, 0x0056_e950, crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(e, crate::word_as(raw), crate::word_as(radius), crate::word_as(1u32))).addr()
                };

                let cinfo = frame + 0x80;
                typed_call!(crate::havok::FAMILY, 0x00c8_f510, crate::havok::components::bhk_rigid_body_cinfo_construct(e, crate::word_as(cinfo)));
                let damping = quiet_f32(e.global::<f32>(0x0101_712c));
                typed_call!(crate::forms::FAMILY, 0x0050_7610, crate::forms::unplaced_a_004::set_float_b0(e, crate::word_as(cinfo), crate::word_as(damping)));
                typed_call!(crate::pathing::FAMILY, 0x006e_4340, crate::pathing::cover_request::set_max_height_change(e, crate::word_as(cinfo), crate::word_as(0.0f32)));
                typed_call!(crate::cell_refs::FAMILY, 0x0056_d360, crate::cell_refs::havok_members::cinfo_set_byte_d4(e, crate::word_as(cinfo), crate::word_as(1u32)));
                typed_call!(crate::forms::FAMILY, 0x0050_76c0, crate::forms::unplaced_a_004::set_float_c0(e, crate::word_as(cinfo), crate::word_as(1.0f32)));
                let seed = typed_call!(crate::scripts::FAMILY, 0x005d_be10, crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)).into_ret().u32();
                let string = typed_call!(crate::havok::FAMILY, 0x0062_2290, crate::havok::cell_mopp::pack3(e, crate::word_as(cinfo - 4), crate::word_as(4u32), crate::word_as(seed), crate::word_as(0u32))).addr();
                let string_value =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
                typed_call!(crate::refr_3d::FAMILY, 0x0056_f0f0, crate::refr_3d::collision::fn_0056f0f0(e, crate::word_as(cinfo), crate::word_as(string_value)));
                typed_call!(crate::refr_3d::FAMILY, 0x0056_f110, crate::refr_3d::collision::fn_0056f110(e, crate::word_as(cinfo), crate::word_as(shape)));

                let raw = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x1cu32))).into_ret().u32();
                let body = if raw == 0 {
                    0
                } else {
                    typed_call!(crate::cell_refs::FAMILY, 0x0056_d380, crate::cell_refs::havok_members::rigid_body_new(e, crate::word_as(raw), crate::word_as(cinfo))).addr()
                };
                typed_call!(crate::havok::FAMILY, 0x00c6_b980, crate::havok::shape_resources::bhk_ni_collision_object_set_world_object(e, crate::word_as(collision_object), crate::word_as(body)));
                e.vcall(node, 0xdc, &args![collision, 1u32]);

                let raw = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0xb8u32))).into_ret().u32();
                let value_node = if raw == 0 {
                    0
                } else {
                    typed_call!(crate::scene::FAMILY, 0x00c4_3660, crate::scene::value_node::construct(e, crate::word_as(raw))).addr()
                };
                typed_call!(crate::cell_refs::FAMILY, 0x0054_68d0, crate::cell_refs::fields::tesobjectcell_write_u32_at_b0(e, crate::word_as(value_node), crate::word_as(0xeu32)));
                e.vcall(collision, 0xdc, &args![value_node, 1u32]);

                let action_data = frame + 0x44;
                e.inline_helper().call(0x009a_e0f0, &args![action_data]);
                let target = typed_call!(crate::dispatch::FAMILY, 0x004a_e750, crate::dispatch::scene::character_proxy(e, crate::word_as(body))).into_ret().u32();
                e.mem.set_u32(action_data + 4, target);
                for (offset, address) in [
                    (0x08, 0x011a_5808),
                    (0x0c, 0x011a_5804),
                    (0x10, 0x011a_5800),
                    (0x14, 0x011a_57fc),
                ] {
                    let value = e.global::<f32>(address);
                    e.mem.set_f32(action_data + offset, quiet_f32(value));
                }
                let raw = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x40u32))).into_ret().u32();
                let action = if raw == 0 {
                    0
                } else {
                    e.inline_helper()
                        .call(0x009a_e140, &args![raw, action_data])
                        .u32()
                };
                typed_call!(crate::havok::FAMILY, 0x00c8_ef80, crate::havok::ragdoll_motion::add_act_con(e, crate::word_as(body), crate::word_as(action)));
                typed_call!(crate::cell_refs::FAMILY, 0x0056_d730, crate::cell_refs::operations::tesobjectrefr_invoke(e, crate::word_as(cinfo)));
                typed_call!(crate::cell_refs::FAMILY, 0x004a_d270, crate::cell_refs::operations::ni_cloning_process_destructor(e, crate::word_as(cloning)));
                index = index.wrapping_add(1);
            }
            refresh_explosion_havok(e, this, node, frame + 0x28);
        }

        refresh_explosion_havok(e, this, node, frame + 0x18);
        let scene = e.vcall(node, 0xc, &args![]).u32();
        if scene != 0 {
            let scene = e.vcall(node, 0xc, &args![]).u32();
            if typed_call!(crate::cell_refs::FAMILY, 0x0057_84b0, crate::cell_refs::methods::tes_object_refr_has_addon_flags(e, crate::word_as(scene))).into_ret().bool() {
                let scene = e.vcall(node, 0xc, &args![]).u32();
                typed_call!(crate::cell_refs::FAMILY, 0x0057_8060, crate::cell_refs::scene_effects::tes_object_refr_add_master_particle_addon_nodes(e, crate::word_as(scene)));
            }
        }

        let cell = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this))).into_ret().u32();
        if cell != 0 {
            let cell = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this))).into_ret().u32();
            let world = typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))).into_ret().u32();
            if world != 0 {
                let cell = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this))).into_ret().u32();
                let world = typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))).into_ret().u32();
                if typed_call!(crate::game_update::FAMILY, 0x004b_ae00, crate::game_update::grid_cell_array::fn_004bae00(e, crate::word_as(world))).into_ret().bool() {
                    let cell = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this))).into_ret().u32();
                    let world = typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))).into_ret().u32();
                    e.vcall(world, 0xd8, &args![node, 1u32]);
                    typed_call!(crate::forms::FAMILY, 0x004b_6f90, crate::forms::impact_records::prepare_object_with_no_lighting_recurse(e, crate::word_as(node)));
                }
            }
        }

        let mut controller = typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(node))).addr();
        if controller == 0 {
            let scene = e.vcall(node, 0xc, &args![]).u32();
            if scene != 0 && typed_call!(crate::multibound::FAMILY, 0x0045_bc00, crate::multibound::getters::node_child(e, crate::word_as(scene), crate::word_as(0u32))).into_ret().u32() != 0 {
                let scene = typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(scene), crate::word_as(0u32))).addr();
                controller = typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(scene))).addr();
            }
        }
        let mut manager = 0;
        while controller != 0 {
            if typed_call!(crate::draw_f::FAMILY, 0x0043_b300, crate::draw_f::helpers::is_kind_of(e, crate::word_as(0x011f_36acu32), crate::word_as(controller))).into_ret().bool()
            {
                manager = controller;
                break;
            }
            controller = typed_call!(crate::dispatch::FAMILY, 0x004a_8a90, crate::dispatch::scene::next_controller(e, crate::word_as(controller))).into_ret().u32();
        }
        if manager != 0 {
            let sequence_name = typed_call!(crate::scripts::FAMILY, 0x005c_1490, crate::scripts::fields::tesscriptfunctions_read_area_effect_sequence_name(e)).into_ret().u32();
            let sequence = typed_call!(crate::forms::FAMILY, 0x0047_a520, crate::forms::bgsopencloseform::fn_0047a520(e, crate::word_as(manager), crate::word_as(sequence_name))).into_ret().u32();
            if sequence != 0 {
                typed_call!(crate::animation::FAMILY, 0x0048_fef0, crate::animation::anim_object::deactivate_all(e, crate::word_as(manager), crate::word_as(0.0f32)));
                typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1.0f32), crate::word_as(0.0f32), crate::word_as(0u32)));
                typed_call!(crate::game_update::FAMILY, 0x0047_aa40, crate::game_update::cell_frame::manager_set_active(e, crate::word_as(manager), crate::word_as(1u32)));
                typed_call!(crate::animation::FAMILY, 0x0049_54c0, crate::animation::anim_object::reset_last_scaled_time(e, crate::word_as(sequence)));
                let duration = typed_call!(crate::forms::FAMILY, 0x0050_7e10, crate::forms::fields::read_f32_at_8c(e, crate::word_as(this))).into_ret().f64();
                let sequence_end = typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))).into_ret().f64();
                if duration < sequence_end {
                    let sequence_end = typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))).into_ret().f64();
                    typed_call!(crate::magic::FAMILY, 0x0081_0550, crate::magic::magic_ball_projectile::fn_00810550(e, crate::word_as(this), crate::word_as(quiet_f32(sequence_end as f32))));
                }
                return;
            }
        }
        typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(node)));
    });
}

/// Repeats the game's cell/world callback sequence. Both sites construct a
/// zero point and pass it to the node helper between the world calls.
fn refresh_explosion_havok(e: &mut Engine, this: Ptr, node: u32, point: u32) {
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if cell == 0 {
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_9f50,
        crate::havok::display_streams::bhk_world_update_position(
            e,
            crate::word_as(node),
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(point),
            crate::word_as(0.0f32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point))
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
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
    e.vcall(world, 0xd0, &args![node, 1u32, 1u32, 0u32, 1u32]);
}

// Typed from 009ae5d0
/// On the first frame, reports the first target to the process-list callback.
/// Processes targets after the explosion's age advances, updates radiation
/// and scale while not underwater, and asks the base explosion to finish when
/// both expiration comparisons pass.
pub fn fn_009ae5d0(e: &mut Engine, this: Ptr, _unused_1: u32) {
    if e.mem.u32(this.addr() + 0xe4) == 0 {
        let mut target = 0;
        let targets = this.addr() + 0xa4;
        if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, targets)) {
            let value = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, targets));
            let record = e.mem.u32(value);
            target = e.mem.u32(record);
        }
        let owner = typed_call!(
            crate::ai::FAMILY,
            0x009a_cce0,
            crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
        )
        .addr();
        typed_call!(
            crate::ai::FAMILY,
            0x008d_0600,
            crate::ai::process_lists::print_lists(
                e,
                crate::word_as(0x011e_0e80u32),
                crate::word_as(owner),
                crate::word_as(target)
            )
        );
    }

    // 9ae642 TEST AH,0x41, JP skips: the build time +0x90 above the age or unordered. So
    // this runs at equality, and with both 0 on the very first update (009ae580 adds the
    // frame time only after this call).
    let age = typed_call!(
        crate::forms::FAMILY,
        0x0051_b8e0,
        crate::forms::fallout_shared::float_88(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let build_time = e.mem.f32(this.addr() + 0x90);
    if build_time <= age && e.mem.u8(this.addr() + 0xd5) == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x009a_fcc0,
            crate::ai::combat_behavior::explosion_update_global(e, crate::word_as(this))
        );
    }

    let frame_count = e.mem.u32(this.addr() + 0xe4).wrapping_add(1);
    e.mem.set_u32(this.addr() + 0xe4, frame_count);
    if !typed_call!(
        crate::ai::FAMILY,
        0x009a_d5f0,
        crate::ai::actor_step::without_cell(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x009b_13a0,
            crate::ai::explosion::fn_009b13a0(e, crate::word_as(this))
        );
        light_fade(e, this);
    }

    let now = typed_call!(
        crate::forms::FAMILY,
        0x0051_b8e0,
        crate::forms::fallout_shared::float_88(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let expiration = typed_call!(
        crate::forms::FAMILY,
        0x0050_7e10,
        crate::forms::fields::read_f32_at_8c(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    if expiration < now {
        let now = typed_call!(
            crate::forms::FAMILY,
            0x0051_b8e0,
            crate::forms::fallout_shared::float_88(e, crate::word_as(this))
        )
        .into_ret()
        .f32();
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let base_expiration = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3cc0,
            crate::cell_refs::records::get_tes_water_form_f_fresnel_amount(e, crate::word_as(base))
        )
        .into_ret()
        .f32();
        if base_expiration < now {
            typed_call!(
                crate::dispatch::FAMILY,
                0x009a_c9a0,
                crate::dispatch::forward::explosion_call_slot_c4(e, crate::word_as(this))
            );
        }
    }
}

/// The explosion's update (`009ae5d0`) at `0x9AE68C`: its light's fade (`009b1320`). JIP LN NVSE's G97 (group GK's
/// row and handler, a fix row: the call becomes `SetExplosionLightFadeHook`) answers the seam with the explosion and
/// sets the fade itself; one load while JIP's fixes are not in.
fn light_fade(e: &mut Engine, this: Ptr) {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x009a_e68c, &[this.addr()]).is_some()
    {
        return;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009b_1320,
        crate::ai::explosion::fn_009b1320(e, crate::word_as(this))
    );
}

// Typed from 009afaf0
/// Initializes the fixed-buffer contact collector.
// open: compiler SEH cleanup after constructor failure is not modeled.
pub fn fn_009afaf0(e: &mut Engine, this: Ptr, buffer: u32, capacity: u32) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_1060,
        crate::havok::camera_caster::cd_point_collector_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), 0x0108_f288);
    for offset in [8, 12, 16, 20] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + offset)
        );
    }
    for (offset, value) in [(8, buffer), (12, buffer), (16, capacity), (20, 0)] {
        e.call(0x0053_7e90, &args![this.addr() + offset, value]);
    }
    this
}

// Typed from 009b1320
/// Scales the current light by the age/lifetime fade, clamped through the exe helpers.
pub fn fn_009b1320(e: &mut Engine, this: Ptr) {
    let member = this.addr() + 0xc4;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member)) != 0 {
        let age = typed_call!(
            crate::forms::FAMILY,
            0x0051_b8e0,
            crate::forms::fallout_shared::float_88(e, crate::word_as(this))
        )
        .into_ret()
        .f32() as f64;
        let scaled = (x87_step(age) * e.global::<f64>(0x0101_1590)).value();
        let lifetime = typed_call!(
            crate::forms::FAMILY,
            0x0050_7e10,
            crate::forms::fields::read_f32_at_8c(e, crate::word_as(this))
        )
        .into_ret()
        .f32() as f64;
        let factor = (1.0 - scaled / lifetime) as f32;
        let factor = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(1.0f32), crate::word_as(factor))
        )
        .into_ret()
        .f32();
        let factor = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32), crate::word_as(factor))
        )
        .into_ret()
        .f32();
        let light = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member));
        typed_call!(
            crate::forms::FAMILY,
            0x0050_dd20,
            crate::forms::methods::update_after_change(
                e,
                crate::word_as(light),
                crate::word_as(factor)
            )
        );
    }
}

// Typed from 009b13a0
/// Updates ExtraRadiation from positive BGSExplosionData::fRadiationRads and
/// fRadiationDissipationTime (Xbox PDB), setting the reference change flag.
pub fn fn_009b13a0(e: &mut Engine, this: Ptr) {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let rads = typed_call!(
        crate::ai::FAMILY,
        0x008d_01e0,
        crate::ai::run_008cfbc0::speed(e, crate::word_as(base))
    )
    .into_ret()
    .f32();
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let duration = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_3cc0,
        crate::cell_refs::records::get_tes_water_form_f_fresnel_amount(e, crate::word_as(base))
    )
    .into_ret()
    .f32();
    let zero = e.global::<f64>(0x0101_2060);
    if rads as f64 > zero && duration as f64 > zero {
        let age = typed_call!(
            crate::forms::FAMILY,
            0x0051_b8e0,
            crate::forms::fallout_shared::float_88(e, crate::word_as(this))
        )
        .into_ret()
        .f32() as f64;
        let mut scaled = ((x87_step(1.0) - x87_step(age) / duration as f64) * rads as f64).single();
        // TEST AH,0x41; JP skips the replacement for unordered or strictly greater.
        if scaled as f64 <= zero {
            scaled = e.global::<f32>(0x0101_3ea4);
        }
        let member = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2350,
            crate::extra_data::followers::set_radiation(
                e,
                crate::word_as(member),
                crate::word_as(scaled)
            )
        );
        e.vcall(this.addr(), 0x48, &args![0x4000_0000u32]);
    }
}

// Typed from 009b1450
/// Retains the explosion at the current process level or when its cell is loaded;
/// otherwise invokes its scalar destructor and reports false.
pub fn fn_009b1450(e: &mut Engine, this: Ptr) -> bool {
    let process = e.mem.u32(this.addr() + 0x68);
    let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
    let visible = node != 0 || {
        let manager = e.global::<u32>(0x011c_3b3c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_5750,
            crate::cell_refs::reference_queries::model_loader_has_queued_reference(
                e,
                crate::word_as(manager),
                crate::word_as(this)
            )
        )
        .into_ret()
        .bool()
    };
    let desired = if visible && {
        let tes = e.global::<u32>(0x011d_ea10);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(tes),
                crate::word_as(cell),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
    } {
        0
    } else {
        3
    };
    if level != desired && desired != 0 {
        if !this.is_null() {
            e.vcall(this.addr(), 0x10, &args![1u32]);
        }
        false
    } else {
        true
    }
}

/// FLD/FSTP quiets a signaling single-precision NaN without changing its payload.
fn quiet_f32(value: f32) -> f32 {
    let bits = value.to_bits();
    f32::from_bits(
        if bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0 {
            bits | 0x0040_0000
        } else {
            bits
        },
    )
}

// Typed from 009ac200
/// `Explosion::Explosion_ov2` (Xbox PDB). RET 0x3c consumes three pointers,
/// the three position words and nine orientation words. PC 009ac2fc takes
/// position at EBP+0x14; 009ac310 copies the matrix from EBP+0x20;
/// 009ac544 returns with RET 0x3c.
// open: compiler SEH cleanup after constructor failure is not modeled.
#[allow(clippy::too_many_arguments)]
pub fn explosion_ctor_ov2(
    e: &mut Engine,
    this: Ptr,
    definition: Ptr,
    owner: Ptr,
    cell: Ptr,
    x: u32,
    y: u32,
    z: u32,
    m00: u32,
    m01: u32,
    m02: u32,
    m10: u32,
    m11: u32,
    m12: u32,
    m20: u32,
    m21: u32,
    m22: u32,
) -> Ptr {
    typed_call!(
        crate::ai::FAMILY,
        0x0092_eb50,
        crate::ai::mobile_object::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), 0x0108_ee04);
    e.mem.set_u32(this.addr() + 0x18, 0x0108_edf8);
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + 0xa0),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + 0xa4))
    );
    for offset in [0xac, 0xb8] {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(this.addr() + offset))
        );
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + 0xc4),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f730,
        crate::extra_data::arrays::actor_cause_handle_new(
            e,
            crate::word_as(this.addr() + 0xd0),
            crate::word_as(0u32)
        )
    );
    for offset in [0xe8, 0xf4] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + offset)
        );
    }
    e.mem.set_u32(this.addr() + 0x68, 0);
    e.mem.set_u32(this.addr() + 0xc8, owner.addr());
    typed_call!(
        crate::ai::FAMILY,
        0x0093_0700,
        crate::ai::mobile_object::set_parent_cell(e, crate::word_as(this), crate::word_as(cell))
    );
    e.with_stack(12, |e, position| {
        for (index, bits) in [x, y, z].into_iter().enumerate() {
            e.mem.set_u32(position.addr() + index as u32 * 4, bits);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(this),
                crate::word_as(position)
            )
        );
    });
    typed_call!(
        crate::refr_3d::FAMILY,
        0x0056_fa90,
        crate::refr_3d::collision::tes_object_refr_set_orientation(
            e,
            crate::word_as(this),
            crate::word_as(m00),
            crate::word_as(m01),
            crate::word_as(m02),
            crate::word_as(m10),
            crate::word_as(m11),
            crate::word_as(m12),
            crate::word_as(m20),
            crate::word_as(m21),
            crate::word_as(m22)
        )
    );
    e.mem.set_u8(this.addr() + 0xd8, 0);
    if !definition.is_null() {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5690,
            crate::cell_refs::operations::tes_object_refr_set_object_reference(
                e,
                crate::word_as(this),
                crate::word_as(definition)
            )
        );
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .ptr::<()>();
        let radius = typed_call!(
            crate::forms::FAMILY,
            0x0047_7900,
            crate::forms::inventory_updates::bgs_explosion_get_radius_bs_units(
                e,
                crate::word_as(base)
            )
        )
        .into_ret()
        .f32();
        e.mem.set_f32(this.addr() + 0x94, radius);
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .ptr::<()>();
        let radius = quiet_f32(e.inline_helper().call(0x009a_c550, &args![base]).f32());
        e.mem.set_f32(this.addr() + 0x98, radius);
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let flag = typed_call!(
            crate::forms::FAMILY,
            0x0047_7950,
            crate::forms::bgs_explosion::get_data(e, crate::word_as(base), crate::word_as(0x40u32))
        )
        .into_ret()
        .u8();
        e.mem.set_u8(this.addr() + 0xd8, flag);
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_7950,
            crate::forms::bgs_explosion::get_data(e, crate::word_as(base), crate::word_as(2u32))
        )
        .into_ret()
        .bool()
        {
            let mut words = vec![this.addr()];
            for index in 0..9 {
                words.push(e.global::<u32>(0x011a_9448 + index * 4));
            }
            engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa90,
                crate::refr_3d::collision::tes_object_refr_set_orientation(
                    e,
                    crate::word_as(words[0]),
                    crate::word_as(words[1]),
                    crate::word_as(words[2]),
                    crate::word_as(words[3]),
                    crate::word_as(words[4]),
                    crate::word_as(words[5]),
                    crate::word_as(words[6]),
                    crate::word_as(words[7]),
                    crate::word_as(words[8]),
                    crate::word_as(words[9])
                )
            );
        }
    }
    e.mem.set_u32(this.addr() + 0xe4, 0);
    let lifetime = quiet_f32(e.global::<f32>(0x0101_7718));
    e.mem.set_f32(this.addr() + 0x8c, lifetime);
    e.mem.set_f32(this.addr() + 0x90, 0.0);
    e.mem.set_f32(this.addr() + 0x88, 0.0);
    e.mem.set_f32(this.addr() + 0x9c, 1.0);
    for offset in [0xa0, 0xc4] {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(this.addr() + offset),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.addr() + 0xd0),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this.addr() + 0xe0, 0);
    for offset in [0xd4, 0xd5, 0xd6, 0xd7, 0xd9] {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    let caster = if !owner.is_null() && e.vcall(owner.addr(), 0x100, &args![]).bool() {
        0
    } else {
        let allocation = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x24u32))
        )
        .into_ret()
        .u32();
        if allocation == 0 {
            0
        } else {
            typed_call!(
                crate::magic::FAMILY,
                0x0082_5ad0,
                crate::magic::non_actor_magic::non_actor_magic_caster_construct(
                    e,
                    crate::word_as(allocation),
                    crate::word_as(this)
                )
            )
            .addr()
        }
    };
    e.mem.set_u32(this.addr() + 0xdc, caster);
    for offset in [0xe8, 0xf4] {
        for component in [0, 4, 8] {
            let bits = e.global::<u32>(0x011f_426c + component);
            e.mem.set_u32(this.addr() + offset + component, bits);
        }
    }
    let damage = quiet_f32(e.global::<f32>(0x0101_2054));
    e.mem.set_f32(this.addr() + 0x100, damage);
    this
}

// Typed from 009b0e00
/// Finds a reference's target record, setting only currently zero flag bytes,
/// or appends a newly allocated record. The native null-allocation dereference
/// is retained.
// open: compiler SEH cleanup after record/list construction failure is not modeled.
pub fn fn_009b0e00(e: &mut Engine, this: Ptr, reference: Ptr, first: u8, second: u8) -> Ptr {
    let mut node = this.addr().wrapping_add(0xa4);
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let record = e.mem.u32(slot);
        if record != 0 && e.mem.u32(record) == reference.addr() {
            for (offset, value) in [(4, first), (5, second)] {
                if value != 0 && e.mem.u8(record + offset) == 0 {
                    e.mem.set_u8(record + offset, value);
                }
            }
            return Ptr::new(record);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let allocation = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
    )
    .into_ret()
    .ptr::<()>();
    let record = if allocation.is_null() {
        allocation
    } else {
        e.inline_helper()
            .call(0x009b_0f40, &args![allocation])
            .ptr::<()>()
    };
    e.mem.set_u32(record.addr(), reference.addr());
    e.mem.set_u8(record.addr() + 4, first);
    e.mem.set_u8(record.addr() + 5, second);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), record.addr());
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(this.addr() + 0xa4),
                crate::word_as(slot)
            )
        );
        Ptr::new(e.mem.u32(slot.addr()))
    })
}

/// The owner's skill for an explosion's bonus (`009b0f80`, `0x9B1033`: the actor value owner +0xA4,
/// slot 0xC with the weapon's skill).
fn explosion_skill(e: &mut Engine, owner: u32, value: u32) -> f32 {
    e.vcall(owner + 0xa4, 0xc, &args![value]).f32()
}

// Typed from 009b0f80
/// Computes and caches explosion damage. FCOMP's C0 test also recomputes NaN.
/// Weapon actor-value scaling rounds at both explicit single-precision stores.
pub fn fn_009b0f80(e: &mut Engine, this: Ptr) -> f32 {
    let cached = e.mem.f32(this.addr() + 0x100);
    let threshold = e.global::<f64>(0x0101_2060);
    if matches!(
        (cached as f64).partial_cmp(&threshold),
        None | Some(std::cmp::Ordering::Less)
    ) {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let damage = typed_call!(
            crate::forms::FAMILY,
            0x0064_79e0,
            crate::forms::entry_conditions::query_value_of(e, crate::word_as(base))
        )
        .into_ret()
        .f32();
        e.mem.set_f32(this.addr() + 0x100, damage);
        let owner: Ptr = typed_call!(
            crate::ai::FAMILY,
            0x009a_cce0,
            crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
        )
        .into_ret()
        .ptr();
        if !owner.is_null() {
            let actor_owner: Ptr = typed_call!(
                crate::ai::FAMILY,
                0x009a_cce0,
                crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
            )
            .into_ret()
            .ptr();
            if e.vcall(actor_owner.addr(), 0x100, &args![]).bool() {
                // Native code checks LastBoundWeapon, then reloads pOwner and
                // calls LastBoundWeapon again before applying actor-value scaling.
                if !typed_call!(
                    crate::ai::FAMILY,
                    0x009b_0900,
                    crate::ai::fields::explosion_read_u32_at_e0(e, crate::word_as(this))
                )
                .into_ret()
                .ptr::<()>()
                .is_null()
                {
                    let owner: Ptr = typed_call!(
                        crate::ai::FAMILY,
                        0x009a_cce0,
                        crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
                    )
                    .into_ret()
                    .ptr();
                    let weapon: Ptr = typed_call!(
                        crate::ai::FAMILY,
                        0x009b_0900,
                        crate::ai::fields::explosion_read_u32_at_e0(e, crate::word_as(this))
                    )
                    .into_ret()
                    .ptr();
                    let value = typed_call!(
                        crate::ai::FAMILY,
                        0x008d_85e0,
                        crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
                    )
                    .into_ret()
                    .u32();
                    let skill = explosion_skill(e, owner.addr(), value);
                    let additive = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(0x011c_ece8u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    let factor = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(0x011c_f350u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    let multiplier = (x87_step(skill as f64)
                        * e.global::<f64>(0x0101_6408)
                        * e.mem.f32(factor) as f64
                        + e.mem.f32(additive) as f64)
                        .single();
                    let result =
                        ((e.mem.f32(this.addr() + 0x100) as f64) * (multiplier as f64)) as f32;
                    e.mem.set_f32(this.addr() + 0x100, result);
                }
            }
        }
    }
    e.mem.f32(this.addr() + 0x100)
}

// Typed from 009afef0
/// Pushes eligible rigid bodies from the phantom into the explosion's force
/// list. The two native collision-layer lookups are kept as address calls;
/// their internal Havok object representation is outside this unit.
pub fn fn_009afef0(e: &mut Engine, this: Ptr) {
    let phantom = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0xa0)
    );
    if phantom != 0 {
        // 009aff0f: the pushed 0x20 is the word of `00477950` (RET 4).
        let form_data = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let always_process = typed_call!(
            crate::forms::FAMILY,
            0x0047_7950,
            crate::forms::bgs_explosion::get_data(
                e,
                crate::word_as(form_data),
                crate::word_as(0x20u32)
            )
        )
        .into_ret()
        .bool();
        let mut index = 0u32;
        loop {
            let phantom = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, this.addr() + 0xa0)
            );
            let array: Ptr = typed_call!(
                crate::ai::FAMILY,
                0x009a_fed0,
                crate::ai::lifecycle::explosion_query_in_order(
                    e,
                    crate::word_as(Ptr::<()>::new(phantom))
                )
            )
            .into_ret()
            .ptr();
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, array));
            if index >= count {
                break;
            }

            let phantom = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, this.addr() + 0xa0)
            );
            let array: Ptr = typed_call!(
                crate::ai::FAMILY,
                0x009a_fed0,
                crate::ai::lifecycle::explosion_query_in_order(
                    e,
                    crate::word_as(Ptr::<()>::new(phantom))
                )
            )
            .into_ret()
            .ptr();
            let slot = typed_call!(
                crate::env::FAMILY,
                0x0062_9ab0,
                crate::env::loadedareabound::fn_00629ab0(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            )
            .addr();
            let collidable = e.mem.u32(slot);
            let owner = typed_call!(
                crate::forms::FAMILY,
                0x004b_59f0,
                crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(collidable))
            )
            .into_ret()
            .u32();
            let collision_layer = typed_call!(
                crate::forms::FAMILY,
                0x004b_5a80,
                crate::forms::operations::globalfunc_query_3(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            let layer = if collision_layer == 0 {
                0
            } else {
                e.with_stack(4, |e, out| {
                    let filter = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b4f0,
                        crate::dispatch::scene::loaded_3d(
                            e,
                            crate::word_as(collision_layer),
                            crate::word_as(out)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::havok::FAMILY,
                        0x0043_b4d0,
                        crate::havok::filter::layer_of(e, crate::word_as(filter))
                    )
                    .into_ret()
                    .u32()
                })
            };

            let owner_layer = if collision_layer == 0 {
                None
            } else {
                Some(
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0051_7630,
                        crate::forms::operations::query_object_proxy(
                            e,
                            crate::word_as(collision_layer)
                        )
                    )
                    .into_ret()
                    .u32(),
                )
            };
            let eligible_layer = owner_layer.is_some_and(|value| value < 4) || layer == 0x14;
            if always_process || layer == 0x1d {
                let havok_body = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5a20,
                    crate::forms::operations::cast_collision_property(e, crate::word_as(owner))
                )
                .into_ret()
                .u32();
                let entity = if havok_body == 0 {
                    0
                } else {
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, havok_body))
                };
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(entity))
                )
                .into_ret()
                .u32();
                let exploded_reference = e.mem.u32(this.addr() + 0xcc);
                if !always_process || reference == exploded_reference {
                    let is_actor = reference != 0 && e.vcall(reference, 0x100, &args![]).bool();
                    let skipped_idle = is_actor
                        && typed_call!(
                            crate::ai::FAMILY,
                            0x005a_29b0,
                            crate::ai::fields::middle_high_process_get_last_idle_played(
                                e,
                                crate::word_as(reference)
                            )
                        )
                        .addr()
                            == 1;
                    if !skipped_idle && eligible_layer {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x009b_0920,
                            crate::ai::explosion::fn_009b0920(
                                e,
                                crate::word_as(this),
                                crate::word_as(collision_layer)
                            )
                        );
                    }
                }
            } else if eligible_layer {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009b_0920,
                    crate::ai::explosion::fn_009b0920(
                        e,
                        crate::word_as(this),
                        crate::word_as(collision_layer)
                    )
                );
            }
            index = index.wrapping_add(1);
        }
    }
    e.mem.set_u8(this.addr() + 0xd7, 1);
}

// Typed from 009b0920
/// Applies linear and angular impulses to a non-null rigid body when the
/// explosion's force magnitude is strictly above the global threshold.
/// Intermediate x87 values are rounded where the native code stores floats.
pub fn fn_009b0920(e: &mut Engine, this: Ptr, rigid_body: Ptr) {
    if rigid_body.is_null() {
        return;
    }
    let data = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let mut magnitude = typed_call!(
        crate::ai::FAMILY,
        0x009b_0bd0,
        crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(Ptr::<()>::new(data)))
    )
    .into_ret()
    .f32();
    if !matches!(
        (magnitude as f64).partial_cmp(&e.global::<f64>(0x0101_2060)),
        Some(std::cmp::Ordering::Greater)
    ) {
        return;
    }

    // The exe's locals: the target vector at EBP-0x20, the direction at EBP-0x2c, the position
    // at EBP-0x38, the two filter out words at EBP-0x3c (009b09c6) and EBP-0x58 (009b0a6d), the
    // impulse at EBP-0x70 and its scaled copy at EBP-0x64, the torque at EBP-0x7c, the angular
    // product at EBP-0x94 (`EBP + 0xffffff6c`, 009b0b9d) and the scaled torque at EBP-0x88
    // (`EBP + 0xffffff78`, 009b0b8f). Each gets a slot of its own here, in another order; no
    // local is reached through another's address.
    e.with_stack(0xbc, |e, frame| {
        let target_vector = Ptr::<()>::new(frame.addr());
        let direction = Ptr::<()>::new(frame.addr() + 0x20);
        let position = Ptr::<()>::new(frame.addr() + 0x38);
        let impulse = Ptr::<()>::new(frame.addr() + 0x70);
        let torque = Ptr::<()>::new(frame.addr() + 0x7c);
        let scaled_impulse = Ptr::<()>::new(frame.addr() + 0x64);
        let angular_intermediate = Ptr::<()>::new(frame.addr() + 0xa4);
        let scaled_torque = Ptr::<()>::new(frame.addr() + 0xb0);
        let output = Ptr::<()>::new(frame.addr() + 0x98);
        let second_output = Ptr::<()>::new(frame.addr() + 0x9c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target_vector));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        let target_vector_object = e
            .vcall(rigid_body.addr(), 0xf0, &args![target_vector])
            .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(direction),
                crate::word_as(target_vector_object)
            )
        );

        let position_vector = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(direction),
                crate::word_as(position),
                crate::word_as(position_vector)
            )
        );
        // 009b09be: the normalise runs on the local (`LEA ECX,[EBP-0x38]`), not on the pointer
        // `00439ef0` answers.
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(position))
        );

        let filter = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(
                e,
                crate::word_as(rigid_body),
                crate::word_as(output)
            )
        )
        .addr();
        if typed_call!(
            crate::havok::FAMILY,
            0x0062_4070,
            crate::havok::filter::biped_layer(e, crate::word_as(filter))
        )
        .into_ret()
        .bool()
        {
            let coordinate = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_51b0,
                crate::cell_refs::methods::bgsprimitive_get_stride(
                    e,
                    crate::word_as(position),
                    crate::word_as(2u32)
                )
            )
            .into_ret()
            .u32();
            let adjustment = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0e70u32))
            )
            .into_ret()
            .u32();
            let adjusted = e.mem.f32(coordinate) + e.mem.f32(adjustment);
            e.mem.set_f32(coordinate, adjusted);
        }

        let mut actor_cause = false;
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x009a_d610,
            crate::dispatch::refs::word_cc(e, crate::word_as(this))
        )
        .into_ret()
        .ptr::<()>()
        .is_null()
        {
            let proxy = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_e750,
                crate::dispatch::scene::character_proxy(e, crate::word_as(rigid_body))
            )
            .into_ret()
            .u32();
            let body = typed_call!(
                crate::forms::FAMILY,
                0x004b_5a20,
                crate::forms::operations::cast_collision_property(e, crate::word_as(proxy))
            )
            .into_ret()
            .u32();
            let node = if body == 0 {
                0
            } else {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, body))
            };
            let reference = typed_call!(
                crate::scene::FAMILY,
                0x0056_f930,
                crate::scene::helpers::reference_for_3d(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            if reference != 0
                && reference
                    == typed_call!(
                        crate::dispatch::FAMILY,
                        0x009a_d610,
                        crate::dispatch::refs::word_cc(e, crate::word_as(this))
                    )
                    .into_ret()
                    .ptr()
                    .addr()
            {
                let filter = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4f0,
                    crate::dispatch::scene::loaded_3d(
                        e,
                        crate::word_as(rigid_body),
                        crate::word_as(second_output)
                    )
                )
                .addr();
                if typed_call!(
                    crate::havok::FAMILY,
                    0x0043_b4d0,
                    crate::havok::filter::layer_of(e, crate::word_as(filter))
                )
                .into_ret()
                .u32()
                    == 0x14
                {
                    e.vcall(rigid_body.addr(), 0xe4, &args![1u32]);
                }
                let scale = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0dbc_u32))
                )
                .into_ret()
                .u32();
                magnitude *= e.mem.f32(scale);
                actor_cause = true;
            }
        }

        magnitude = e
            .call(0x0062_b520, &args![magnitude, rigid_body, 1u32])
            .f32();
        if !actor_cause {
            let maximum = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0c9cu32))
            )
            .into_ret()
            .u32();
            magnitude = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(magnitude),
                    crate::word_as(e.mem.f32(maximum))
                )
            )
            .into_ret()
            .f32();
        }

        let linear_scale = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011c_ff64u32))
        )
        .into_ret()
        .u32();
        // 009b0afa: the setting's value is read before either multiply.
        let linear_scale = e.mem.f32(linear_scale);
        let scaled_direction = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(position),
                crate::word_as(impulse),
                crate::word_as(magnitude)
            )
        );
        let scaled_direction = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(scaled_direction.addr()),
                crate::word_as(scaled_impulse),
                crate::word_as(linear_scale)
            )
        );
        e.inline_helper()
            .call(0x009b_0bf0, &args![rigid_body, scaled_direction.addr()]);

        // 009b0b26..009b0b7a: three `RandomFloat(lower, 1)` draws (00476b70, the lower bound
        // read from 01012054 before each). Each result is stored into the argument slot left
        // on the stack, so the first draw is the last word of `00416870` (z, stored at +8 at
        // 0041688e), the second y and the third x: MSVC evaluates the arguments right to left.
        let draw = |e: &mut Engine| {
            let lower = e.global::<f32>(0x0101_2054);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(
                    e,
                    crate::word_as(lower),
                    crate::word_as(1.0f32)
                )
            )
            .into_ret()
            .f32()
        };
        let z = draw(e);
        let y = draw(e);
        let x = draw(e);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, torque, x, y, z)
        );
        let angular_scale = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011d_02ecu32))
        )
        .into_ret()
        .u32();
        // 009b0b8a: the setting's value is read before either multiply.
        let angular_scale = e.mem.f32(angular_scale);
        let angular_magnitude = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(torque),
                crate::word_as(angular_intermediate),
                crate::word_as(magnitude)
            )
        );
        let scaled_torque = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(angular_magnitude.addr()),
                crate::word_as(scaled_torque),
                crate::word_as(angular_scale)
            )
        );
        e.inline_helper()
            .call(0x009b_0c90, &args![rigid_body, scaled_torque.addr()]);
    });
}

// Typed from 009b1510
/// Adds a body-part sample for actor targets when fewer than two samples exist
/// or the distance is strictly less than their minimum. Unordered comparisons
/// do not replace the minimum or admit the sample.
pub fn fn_009b1510(e: &mut Engine, this: Ptr, target: Ptr, object: Ptr, distance: f32) {
    if target.is_null() {
        return;
    }
    let actor = e.mem.u32(target.addr());
    if actor == 0 || !e.vcall(actor, 0x100, &args![]).bool() {
        return;
    }
    let mut node = target.addr() + 8;
    let mut count = 0i32;
    let mut minimum = 0;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        count = count.wrapping_add(1);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let record = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if minimum == 0 || e.mem.f32(record + 4) < e.mem.f32(minimum + 4) {
            minimum = record;
        }
    }
    if count < 2 || minimum == 0 || distance < e.mem.f32(minimum + 4) {
        let name = e.vcall(object.addr(), 0xc, &args![]).u32();
        let part = typed_call!(
            crate::ai::FAMILY,
            0x008b_3ef0,
            crate::ai::actor_dismember::hit_location_for_node(
                e,
                crate::word_as(actor),
                crate::word_as(name)
            )
        )
        .into_ret()
        .i32();
        if part != -1 && part != 0xe {
            typed_call!(
                crate::ai::FAMILY,
                0x009b_1630,
                crate::ai::explosion::fn_009b1630(
                    e,
                    crate::word_as(this),
                    crate::word_as(target),
                    crate::word_as(part),
                    crate::word_as(quiet_f32(distance))
                )
            );
        }
    }
}

// Typed from 009b1630
/// Selects the minimum-distance record while traversing, stopping when that
/// selected record matches the requested part. With fewer than two traversed
/// records it allocates, even when the first record already matched.
pub fn fn_009b1630(e: &mut Engine, _this: Ptr, target: Ptr, part: i32, distance: f32) {
    let mut node = target.addr().wrapping_add(8);
    let mut count = 0i32;
    let mut selected = 0;
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && (selected == 0 || e.mem.i32(selected) != part)
    {
        count = count.wrapping_add(1);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let record = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if selected == 0
            || e.mem.f32(record + 4) < e.mem.f32(selected + 4)
            || e.mem.i32(selected) == part
        {
            selected = record;
        }
    }
    if selected == 0 || count < 2 {
        selected = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
        )
        .into_ret()
        .u32();
        e.mem.set_i32(selected, part);
        e.mem.set_f32(selected + 4, quiet_f32(distance));
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), selected);
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(target.addr() + 8),
                    crate::word_as(slot)
                )
            );
        });
    } else {
        e.mem.set_i32(selected, part);
        e.mem.set_f32(selected + 4, quiet_f32(distance));
    }
}

// Typed from 009b22c0
/// Loads version-gated explosion fields, resolves the weapon and actor-cause
/// forms, and restores the target-processing flags from the frame counter.
// open: compiler SEH cleanup for a partially initialized actor-cause allocation is not modeled.
pub fn fn_009b22c0(e: &mut Engine, this: Ptr, buffer: Ptr) {
    e.call(0x0093_2a00, &args![this, buffer]);
    for (offset, size) in [
        (0x88, 4),
        (0x8c, 4),
        (0x94, 4),
        (0x98, 4),
        (0xd4, 1),
        (0xe4, 4),
        (0x90, 4),
    ] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(size)
            )
        );
    }
    let version = e.vcall(buffer.addr(), 0, &args![]).u8();
    if version > 13 {
        for (offset, size) in [(0x9c, 4), (0xd8, 1), (0xd9, 1), (0xe8, 0xc), (0xf4, 0xc)] {
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(this.addr() + offset),
                    crate::word_as(size)
                )
            );
        }
    }
    if e.vcall(buffer.addr(), 0, &args![]).u8() > 19 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + 0x100),
                crate::word_as(4u32)
            )
        );
    }

    for offset in [0xc8, 0xcc] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset)
            )
        );
    }
    // 009b244f: `008648a0` takes no stack word (plain RET); the three words pushed
    // before it are the last three of the cdecl `__RTDynamicCast` (`00ec43fb`).
    let form = typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    let weapon = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(0x0118_3028u32),
            crate::word_as(0x0118_3998u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    e.mem.set_u32(this.addr() + 0xe0, weapon);

    e.with_stack(4, |e, actor_cause_id| {
        e.mem.set_u32(actor_cause_id.addr(), u32::MAX);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(actor_cause_id),
                crate::word_as(4u32)
            )
        );
        let actor_cause = typed_call!(
            crate::forms::FAMILY,
            0x0066_e330,
            crate::forms::actorcause::actor_cause_get_actor_cause_by_id(
                e,
                crate::word_as(e.mem.u32(actor_cause_id.addr()))
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f780,
            crate::extra_data::arrays::actor_cause_assign(
                e,
                crate::word_as(this.addr() + 0xd0),
                crate::word_as(actor_cause)
            )
        );
    });

    e.with_stack(1, |e, has_actor_cause| {
        e.mem.set_u8(has_actor_cause.addr(), 1);
        if e.vcall(buffer.addr(), 0, &args![]).u8() > 6 {
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(has_actor_cause),
                    crate::word_as(1u32)
                )
            );
        }
        if e.mem.u8(has_actor_cause.addr()) == 0 {
            return;
        }

        let mut actor_cause = e.mem.u32(this.addr() + 0xdc);
        if actor_cause == 0 {
            let allocation = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x24u32))
            )
            .into_ret()
            .u32();
            actor_cause = if allocation == 0 {
                0
            } else {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0082_5ad0,
                    crate::magic::non_actor_magic::non_actor_magic_caster_construct(
                        e,
                        crate::word_as(allocation),
                        crate::word_as(this)
                    )
                )
                .addr()
            };
            e.mem.set_u32(this.addr() + 0xdc, actor_cause);
        }
        for offset in [0x18, 0x1c, 0x20] {
            typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(actor_cause.wrapping_add(offset))
                )
            );
        }
    });

    if e.mem.i32(this.addr() + 0xe4) > 0 {
        for offset in [0xd5, 0xd6, 0xd7] {
            e.mem.set_u8(this.addr() + offset, 1);
        }
    }
}

// Typed from 009b2790
/// Resets transient explosion flags, actor cause and vectors, then destroys
/// every non-null target and removes every list entry.
pub fn fn_009b2790(e: &mut Engine, this: Ptr, value: u32) {
    typed_call!(
        crate::ai::FAMILY,
        0x0093_2f60,
        crate::ai::mobile_object::reset_voice_ov2(e, crate::word_as(this), crate::word_as(value))
    );
    for offset in 0xd4..=0xd7 {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.addr() + 0xd0),
            crate::word_as(0u32)
        )
    );
    e.mem.set_f32(this.addr() + 0x9c, 1.0);
    for offset in [0xd8, 0xd9] {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    for offset in [0xe8, 0xf4] {
        for component in [0, 4, 8] {
            let bits = e.global::<u32>(0x011f_426c + component);
            e.mem.set_u32(this.addr() + offset + component, bits);
        }
    }
    let list = this.addr() + 0xa4;
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let target = e.mem.u32(slot);
        if target != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_c910,
                crate::ai::destroy::explosion_scalar_deleting_destructor_2(
                    e,
                    crate::word_as(Ptr::<()>::new(target)),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 009b2940
/// Tests whether the explosion overlaps a water surface or a water reference,
/// then ORs that result into `Explosion::bUnderWater` (Xbox PDB, PC `+0xD9`).
/// The embedded array descriptor at EBP-0x4B0, its 0x400-byte storage at
/// EBP-0x4A4 and the neighboring vector locals retain their native locations
/// in one raw stack region; only compiler SEH cleanup is omitted.
// open: compiler SEH cleanup for the stack contact collector.
pub fn fn_009b2940(e: &mut Engine, this: Ptr) -> bool {
    let mut underwater = false;
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0e34u32))
    )
    .into_ret()
    .ptr::<()>();
    let margin = e.mem.f32(setting.addr());
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .ptr::<()>();

    if !typed_call!(
        crate::ai::FAMILY,
        0x009a_d5f0,
        crate::ai::actor_step::without_cell(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
        && !cell.is_null()
    {
        let bounds = e.vcall(this.addr(), 0x1f4, &args![]).ptr::<()>();
        let radius = typed_call!(
            crate::forms::FAMILY,
            0x0064_4930,
            crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))
        )
        .into_ret()
        .f32();
        let top_z =
            (x87_step(radius as f64) * margin as f64 + e.mem.f32(bounds.addr() + 8) as f64).value();
        let water_height = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_71e0,
            crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                e,
                crate::word_as(cell)
            )
        )
        .into_ret()
        .f32();

        if water_height as f64 > top_z {
            underwater = true;
        } else {
            let world = typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            )
            .into_ret()
            .ptr::<()>();
            let low_process = if world.is_null() {
                Ptr::NULL
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_1c80,
                    crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(world))
                )
                .into_ret()
                .ptr::<()>()
            };
            let contact_collector = if low_process.is_null() {
                Ptr::NULL
            } else {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0062_86d0,
                    crate::ai::methods::low_process_get_number_of_items_activated(
                        e,
                        crate::word_as(low_process)
                    )
                )
                .into_ret()
                .ptr::<()>()
            };

            if !contact_collector.is_null() {
                e.with_stack(0x4d0, |e, stack| {
                    // Native locals reach EBP-0x4d0 for the final double.
                    // Keep the collector's established frame base at EBP-4cc.
                    let frame = Ptr::<()>::new(stack.addr() + 4);
                    // EBP-0x4b0 is the 12-byte array object. Its backing
                    // storage starts at EBP-0x4a4 and spans 0x400 bytes.
                    let collector = Ptr::<()>::new(frame.addr() + 0x1c);
                    let first_scaled = Ptr::<()>::new(frame.addr() + 0x478);
                    let first_vector = Ptr::<()>::new(frame.addr() + 0x46c);
                    let second_scaled = Ptr::<()>::new(frame.addr() + 0x460);
                    let second_vector = Ptr::<()>::new(frame.addr() + 0x454);
                    let first_collector_vector = Ptr::<()>::new(frame.addr() + 0x42c);
                    let second_collector_vector = Ptr::<()>::new(frame.addr() + 0x43c);

                    let first = typed_call!(
                        crate::pathing::FAMILY,
                        0x004a_3760,
                        crate::pathing::point::scaled(
                            e,
                            crate::word_as(first_scaled),
                            crate::word_as(1.0f32),
                            crate::word_as(0x011a_9490u32)
                        )
                    );
                    let position = e.vcall(this.addr(), 0x1f4, &args![]).ptr::<()>();
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9ef0,
                        crate::pathing::point::subtract(
                            e,
                            crate::word_as(position),
                            crate::word_as(first_vector),
                            crate::word_as(first.addr())
                        )
                    );

                    let second = typed_call!(
                        crate::pathing::FAMILY,
                        0x004a_3760,
                        crate::pathing::point::scaled(
                            e,
                            crate::word_as(second_scaled),
                            crate::word_as(1.0f32),
                            crate::word_as(0x011a_9490u32)
                        )
                    );
                    let position = e.vcall(this.addr(), 0x1f4, &args![]).ptr::<()>();
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9e90,
                        crate::pathing::point::add(
                            e,
                            crate::word_as(position),
                            crate::word_as(second_vector),
                            crate::word_as(second.addr())
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_7c10,
                        crate::cell_refs::methods::extradataobjects_construct_2(
                            e,
                            crate::word_as(first_collector_vector)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004a_3e00,
                        crate::dispatch::math::havok_vector(
                            e,
                            crate::word_as(first_collector_vector),
                            crate::word_as(first_vector)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004a_3e00,
                        crate::dispatch::math::havok_vector(
                            e,
                            crate::word_as(second_collector_vector),
                            crate::word_as(second_vector)
                        )
                    );

                    typed_call!(
                        crate::ai::FAMILY,
                        0x009b_2e30,
                        crate::ai::lifecycle::explosion_query_field_c(
                            e,
                            crate::word_as(collector),
                            crate::word_as(0u32)
                        )
                    );
                    e.vcall(
                        contact_collector.addr(),
                        0x44,
                        &args![first_collector_vector, collector],
                    );

                    let mut index = 0u32;
                    while !underwater {
                        let count =
                            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, collector))
                                .into_ret()
                                .i32();
                        if (index as i32) >= count {
                            break;
                        }
                        let entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x0062_6660,
                            crate::havok::report_entries::element(
                                e,
                                crate::word_as(collector),
                                crate::word_as(index)
                            )
                        ))
                        .ptr::<()>();
                        let collidable_slot = Ptr::<()>::new(entry.addr() + 4);
                        let collidable_source = Ptr::<()>::new(e.mem.u32(collidable_slot.addr()));
                        let collidable: Ptr = typed_call!(
                            crate::ai::FAMILY,
                            0x009b_2c90,
                            crate::ai::methods::explosion_get_offset_2(
                                e,
                                crate::word_as(collidable_source)
                            )
                        )
                        .into_ret()
                        .ptr();
                        let av_object = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5820,
                            crate::forms::file_records::get_av_object_for_collidable(
                                e,
                                crate::word_as(collidable)
                            )
                        )
                        .into_ret()
                        .ptr::<()>();
                        let reference = typed_call!(
                            crate::scene::FAMILY,
                            0x0056_f930,
                            crate::scene::helpers::reference_for_3d(e, crate::word_as(av_object))
                        )
                        .into_ret()
                        .ptr::<()>();
                        if !reference.is_null() {
                            let form = typed_call!(
                                leaf::FAMILY,
                                0x007a_f430,
                                leaf::word_at_20(e, reference)
                            )
                            .into_ret()
                            .ptr::<()>();
                            if typed_call!(
                                crate::dispatch::FAMILY,
                                0x0040_1170,
                                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                            )
                            .into_ret()
                            .u32()
                                == 0x23
                            {
                                let explosion_position =
                                    e.vcall(this.addr(), 0x1f4, &args![]).ptr::<()>();
                                let explosion_top = (x87_step(
                                    typed_call!(
                                        crate::forms::FAMILY,
                                        0x0064_4930,
                                        crate::forms::fields::combatformulas_read_f32_at_94(
                                            e,
                                            crate::word_as(this)
                                        )
                                    )
                                    .into_ret()
                                    .f32() as f64,
                                ) * margin as f64
                                    + e.mem.f32(explosion_position.addr() + 8) as f64)
                                    .value();
                                e.mem.set_f64(frame.addr() - 4, explosion_top);
                                let water_position =
                                    e.vcall(reference.addr(), 0x1f4, &args![]).ptr::<()>();
                                if e.mem.f32(water_position.addr() + 8) as f64 > explosion_top {
                                    underwater = true;
                                }
                            }
                        }
                        index = index.wrapping_add(1);
                    }
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x009b_2db0,
                        crate::dispatch::forward::explosion_forward_3(e, crate::word_as(collector))
                    );
                });
            }
        }
    }

    let underwater_byte = u8::from(underwater);
    let stored = e.mem.u8(this.addr() + 0xd9) | underwater_byte;
    e.mem.set_u8(this.addr() + 0xd9, stored);
    underwater
}

// Typed from 009b2ed0
/// `hkAlgorithm::quickSortRecursive<hkpRootCdPoint,...>` (Xbox PDB).
/// Copies the middle record as pivot, partitions through the game's comparator,
/// recursively sorts the left range and iterates the right range.
pub fn fn_009b2ed0(e: &mut Engine, records: Ptr, mut first: i32, last: i32, state: u8) {
    e.with_stack(0x104, |e, temporary| {
        let pivot = temporary;
        let swap = Ptr::<()>::new(temporary.addr() + 0x80);
        let comparator = Ptr::<()>::new(temporary.addr() + 0x100);
        e.mem.set_u8(comparator.addr(), state);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1c40,
            crate::havok::camera_caster::construct_contact(e, crate::word_as(pivot))
        );
        loop {
            let mut low = first;
            let mut high = last;
            let middle = first.wrapping_add(last) >> 1;
            let address = |index: i32| {
                Ptr::<()>::new(
                    records
                        .addr()
                        .wrapping_add((index as u32).wrapping_mul(0x70)),
                )
            };
            typed_call!(
                crate::havok::FAMILY,
                0x0062_12c0,
                crate::havok::camera_caster::root_cd_point_assign(
                    e,
                    crate::word_as(pivot),
                    crate::word_as(address(middle))
                )
            );
            loop {
                while e
                    .inline_helper()
                    .call(0x009b_3080, &args![comparator, address(low), pivot])
                    .bool()
                {
                    low = low.wrapping_add(1);
                }
                while e
                    .inline_helper()
                    .call(0x009b_3080, &args![comparator, pivot, address(high)])
                    .bool()
                {
                    high = high.wrapping_sub(1);
                }
                if high >= low {
                    if high != low {
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x0062_1c40,
                            crate::havok::camera_caster::construct_contact(e, crate::word_as(swap))
                        );
                        typed_call!(
                            crate::havok::FAMILY,
                            0x0062_12c0,
                            crate::havok::camera_caster::root_cd_point_assign(
                                e,
                                crate::word_as(swap),
                                crate::word_as(address(high))
                            )
                        );
                        typed_call!(
                            crate::havok::FAMILY,
                            0x0062_12c0,
                            crate::havok::camera_caster::root_cd_point_assign(
                                e,
                                crate::word_as(address(high)),
                                crate::word_as(address(low))
                            )
                        );
                        typed_call!(
                            crate::havok::FAMILY,
                            0x0062_12c0,
                            crate::havok::camera_caster::root_cd_point_assign(
                                e,
                                crate::word_as(address(low)),
                                crate::word_as(swap)
                            )
                        );
                    }
                    high = high.wrapping_sub(1);
                    low = low.wrapping_add(1);
                }
                if low > high {
                    break;
                }
            }
            if first < high {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009b_2ed0,
                    crate::ai::explosion::fn_009b2ed0(
                        e,
                        crate::word_as(records),
                        crate::word_as(first),
                        crate::word_as(high),
                        crate::word_as(state)
                    )
                );
            }
            if low >= last {
                break;
            }
            first = low;
        }
    });
}

// The 009ae6e0 frame is 16-byte aligned and its live locals span
// EBP-0x928..EBP-0x14. Keep all collector and callback temporaries at
// their PC offsets: several callees retain pointers into this frame.
#[allow(dead_code)]
struct ExplosionEffectFrame {
    ebp: u32,
}

#[allow(dead_code)]
fn copy_explosion_point(e: &mut Engine, destination: u32, source: u32) {
    for offset in [0, 4, 8] {
        e.mem
            .set_u32(destination + offset, e.mem.u32(source + offset));
    }
}

#[allow(dead_code)]
fn explosion_debug_contact(e: &mut Engine, frame: &ExplosionEffectFrame) {
    let colour = quiet_f32(e.global::<f32>(0x0102_3934));
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(frame.point(0xe8)),
            crate::word_as(1.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(colour)
        )
    );
    let radius = quiet_f32(e.global::<f32>(0x0101_6088));
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x004b_29b0,
        crate::forms::impact_records::make_tri_point(
            e,
            crate::word_as(radius),
            crate::word_as(frame.point(0xe8)),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(marker))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(
            e,
            crate::word_as(marker),
            crate::word_as(frame.point(0xcc))
        )
    );
    let duration = quiet_f32(e.global::<f32>(0x0101_7b78));
    let world: u32 = e.global(0x011d_ea10);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8e20,
        crate::cell_refs::tes_p2::tes_add_temp_debug_object(
            e,
            crate::word_as(world),
            crate::word_as(marker),
            crate::word_as(duration)
        )
    );

    let duration = quiet_f32(e.global::<f32>(0x0101_7b78));
    let scaled = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(frame.point(0xd8)),
            crate::word_as(frame.point(0xf8)),
            crate::word_as(duration)
        )
    )
    .addr();
    let endpoint = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(frame.point(0xcc)),
            crate::word_as(frame.point(0x104)),
            crate::word_as(scaled)
        )
    )
    .addr();
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x004b_3890,
        crate::forms::impact_records::build_segment(
            e,
            crate::word_as(frame.point(0xcc)),
            crate::word_as(frame.point(0xe8)),
            crate::word_as(endpoint),
            crate::word_as(frame.point(0xe8)),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32();
    let world: u32 = e.global(0x011d_ea10);
    let duration = quiet_f32(e.global::<f32>(0x0101_7b78));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8e20,
        crate::cell_refs::tes_p2::tes_add_temp_debug_object(
            e,
            crate::word_as(world),
            crate::word_as(marker),
            crate::word_as(duration)
        )
    );
}

#[allow(dead_code)]
fn explosion_scan_contact(
    e: &mut Engine,
    this: Ptr,
    frame: &ExplosionEffectFrame,
    object_3d: u32,
    found: &mut bool,
) {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, frame.point(0x194))
    );
    let source = typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, frame.point(0x180))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(
            e,
            crate::word_as(frame.point(0x194)),
            crate::word_as(source)
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, frame.point(0x1a0))
    );
    let source = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(frame.point(0x180)))
    )
    .addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3970,
        crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(
            e,
            crate::word_as(frame.point(0x1a0)),
            crate::word_as(source)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a70,
        crate::cell_refs::operations::bgsdecalmanager_construct(
            e,
            crate::word_as(frame.point(0x4c0))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(frame.point(0x570)))
    );

    let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
    copy_explosion_point(e, frame.at(0x57c), position);
    let endpoint = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(frame.point(0x194)),
            crate::word_as(frame.point(0x588)),
            crate::word_as(frame.point(0x57c))
        )
    )
    .addr();
    let two = quiet_f32(e.global::<f32>(0x0101_62c0));
    typed_call!(
        crate::pathing::FAMILY,
        0x004a_3760,
        crate::pathing::point::scaled(
            e,
            crate::word_as(frame.point(0x594)),
            crate::word_as(two),
            crate::word_as(endpoint)
        )
    );
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(frame.point(0x594)))
    )
    .into_ret()
    .f64();
    let one: f64 = e.global(0x0101_2070);
    if length < one {
        let scale = quiet_f32(e.global::<f32>(0x0101_e57c));
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(frame.point(0x1a0)),
                crate::word_as(frame.point(0x5a0)),
                crate::word_as(scale)
            )
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_78c0,
            crate::cell_refs::tes::fn_004578c0(
                e,
                crate::word_as(frame.point(0x57c)),
                crate::word_as(scaled)
            )
        );
        let scale = quiet_f32(e.global::<f32>(0x0101_e340));
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(frame.point(0x1a0)),
                crate::word_as(frame.point(0x5ac)),
                crate::word_as(scale)
            )
        )
        .addr();
        copy_explosion_point(e, frame.at(0x594), scaled);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3da0,
        crate::cell_refs::decal_picks::fn_004a3da0(
            e,
            crate::word_as(frame.point(0x570)),
            crate::word_as(frame.point(0x57c))
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007f_68a0,
        crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
            e,
            crate::word_as(frame.point(0x570)),
            crate::word_as(frame.point(0x594))
        )
    );
    let phantom = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0xa0)
    );
    let data = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4f0,
        crate::dispatch::scene::loaded_3d(
            e,
            crate::word_as(phantom),
            crate::word_as(frame.point(0x5b0))
        )
    )
    .addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f70,
        crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
            e,
            crate::word_as(frame.point(0x570)),
            crate::word_as(e.mem.u32(data))
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3fb0,
        crate::cell_refs::lifecycle::clear_p_all_collector(
            e,
            crate::word_as(frame.point(0x570)),
            crate::word_as(frame.point(0x4c0))
        )
    );
    e.mem.set_u32(frame.at(0x5b4), 0x24);
    e.mem.set_u8(frame.at(0x5b5), 0);

    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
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
    if world != 0 {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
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
        if e.vcall(world, 0xc8, &args![frame.point(0x570)]).bool() {
            let mut ray_index = 0i32;
            let mut stop = false;
            let mut ray_found = false;
            while !stop && !ray_found {
                let ray_hits = typed_call!(
                    crate::ai::FAMILY,
                    0x008c_dd90,
                    crate::ai::run_008caa70::word_at_a8(e, crate::word_as(frame.point(0x570)))
                )
                .into_ret()
                .u32();
                let hits = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(ray_hits))
                )
                .addr();
                let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits))
                    .into_ret()
                    .i32();
                if ray_index >= count {
                    break;
                }
                let ray_hits = typed_call!(
                    crate::ai::FAMILY,
                    0x008c_dd90,
                    crate::ai::run_008caa70::word_at_a8(e, crate::word_as(frame.point(0x570)))
                )
                .into_ret()
                .u32();
                let hits = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(ray_hits))
                )
                .addr();
                let row = typed_call!(
                    crate::forms::FAMILY,
                    0x004a_46b0,
                    crate::forms::methods::get_stride(
                        e,
                        crate::word_as(hits),
                        crate::word_as(ray_index)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_6c30,
                    crate::pathing::navmesh_misc::copy_assign_54(
                        e,
                        crate::word_as(frame.point(0x630)),
                        crate::word_as(row)
                    )
                );
                let collidable = e.mem.u32(frame.at(0x5e0));
                let hit_object = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5820,
                    crate::forms::file_records::get_av_object_for_collidable(
                        e,
                        crate::word_as(collidable)
                    )
                )
                .into_ret()
                .u32();
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(hit_object))
                )
                .into_ret()
                .u32();
                if hit_object == object_3d {
                    ray_found = true;
                    let mut last_part = -1i32;
                    for part_index in 0..8 {
                        let part = e.mem.i32(frame.at(0x610) + part_index * 4);
                        if part == -1 {
                            break;
                        }
                        last_part = part;
                    }
                    let shape = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b540,
                        crate::dispatch::scene::handle_3d(e, crate::word_as(collidable))
                    )
                    .into_ret()
                    .u32();
                    let probe = typed_call!(
                        crate::dispatch::FAMILY,
                        0x008c_71b0,
                        crate::dispatch::refs::store_word(
                            e,
                            crate::word_as(frame.point(0x644)),
                            crate::word_as(shape)
                        )
                    )
                    .addr();
                    let shape_kind = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3a20,
                        crate::cell_refs::methods::bgsdecalmanager_get_shift(
                            e,
                            crate::word_as(probe)
                        )
                    )
                    .into_ret()
                    .i32();
                    if shape_kind == 1 {
                        let world: u32 = e.global(0x011d_ea10);
                        let part = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_7880,
                            crate::cell_refs::tes::fn_00457880(
                                e,
                                crate::word_as(world),
                                crate::word_as(frame.point(0x194))
                            )
                        )
                        .into_ret()
                        .u32();
                        e.mem.set_u32(frame.at(0x5b4), part);
                    } else {
                        let container =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, collidable));
                        let shape = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004a_3a40,
                            crate::cell_refs::methods::bgsdecalmanager_get(
                                e,
                                crate::word_as(container)
                            )
                        )
                        .into_ret()
                        .u32();
                        if shape != 0 {
                            let part = typed_call!(
                                crate::havok::FAMILY,
                                0x00c8_4f10,
                                crate::havok::methods::bhkshape_get_slot(
                                    e,
                                    crate::word_as(shape),
                                    crate::word_as(last_part)
                                )
                            )
                            .into_ret()
                            .u32();
                            e.mem.set_u32(frame.at(0x5b4), part);
                        }
                    }
                } else if reference == 0 || !e.vcall(reference, 0x100, &args![]).bool() {
                    stop = true;
                }
                ray_index += 1;
            }
            if ray_found {
                explosion_hit_effect(e, this, frame, found);
            }
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3bc0,
        crate::cell_refs::operations::bgsdecalmanager_destruct_2(
            e,
            crate::word_as(frame.point(0x4c0))
        )
    );
}

#[allow(dead_code)]
fn explosion_debug_hit(e: &mut Engine, this: Ptr, frame: &ExplosionEffectFrame) {
    let colour = quiet_f32(e.global::<f32>(0x0102_3934));
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(frame.point(0x65c)),
            crate::word_as(0.0f32),
            crate::word_as(1.0f32),
            crate::word_as(0.0f32),
            crate::word_as(colour)
        )
    );
    let radius = quiet_f32(e.global::<f32>(0x0101_712c));
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x004b_29b0,
        crate::forms::impact_records::make_tri_point(
            e,
            crate::word_as(radius),
            crate::word_as(frame.point(0x65c)),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(marker))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(
            e,
            crate::word_as(marker),
            crate::word_as(this.addr() + 0xe8)
        )
    );
    let duration = quiet_f32(e.global::<f32>(0x0101_7b78));
    let world: u32 = e.global(0x011d_ea10);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8e20,
        crate::cell_refs::tes_p2::tes_add_temp_debug_object(
            e,
            crate::word_as(world),
            crate::word_as(marker),
            crate::word_as(duration)
        )
    );

    let scale = quiet_f32(e.global::<f32>(0x0101_7868));
    let scaled = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(this.addr() + 0xf4),
            crate::word_as(frame.point(0x66c)),
            crate::word_as(scale)
        )
    )
    .addr();
    let endpoint = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(this.addr() + 0xe8),
            crate::word_as(frame.point(0x678)),
            crate::word_as(scaled)
        )
    )
    .addr();
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x004b_3890,
        crate::forms::impact_records::build_segment(
            e,
            crate::word_as(this.addr() + 0xe8),
            crate::word_as(frame.point(0x65c)),
            crate::word_as(endpoint),
            crate::word_as(frame.point(0x65c)),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32();
    let world: u32 = e.global(0x011d_ea10);
    let duration = quiet_f32(e.global::<f32>(0x0101_7b78));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8e20,
        crate::cell_refs::tes_p2::tes_add_temp_debug_object(
            e,
            crate::word_as(world),
            crate::word_as(marker),
            crate::word_as(duration)
        )
    );
}

#[allow(dead_code)]
fn explosion_hit_effect(e: &mut Engine, this: Ptr, frame: &ExplosionEffectFrame, found: &mut bool) {
    copy_explosion_point(e, this.addr() + 0xe8, frame.at(0x194));
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(this.addr() + 0xf4),
            crate::word_as(0x011f_426cu32)
        )
    )
    .into_ret()
    .bool()
    {
        copy_explosion_point(e, this.addr() + 0xf4, frame.at(0x1a0));
    }
    let debug_level_slot = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0a78u32))
    )
    .into_ret()
    .u32();
    if e.mem.i32(debug_level_slot) > 1 {
        explosion_debug_hit(e, this, frame);
    }
    *found = true;

    let part = e.mem.u32(frame.at(0x5b4));
    let attack = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let effect = typed_call!(
        crate::forms::FAMILY,
        0x004f_b7d0,
        crate::forms::bgs_explosion::impact_entry_of_explosion(
            e,
            crate::word_as(attack),
            crate::word_as(part)
        )
    )
    .into_ret()
    .u32();
    if effect == 0 {
        return;
    }
    let mut allow_hit_sound = true;
    let lighting = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    )
    .into_ret()
    .u32();
    let vector = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(lighting))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(frame.point(0x194)),
            crate::word_as(frame.point(0x68c)),
            crate::word_as(vector)
        )
    );
    if !typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    )
    .into_ret()
    .bool()
    {
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(frame.point(0x68c)))
        )
        .into_ret()
        .f64();
        let limit_pointer = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011c_e26cu32))
        )
        .into_ret()
        .u32();
        let limit = e.mem.f32(limit_pointer);
        if !matches!(
            (limit as f64).partial_cmp(&distance),
            Some(std::cmp::Ordering::Less)
        ) {
            let forty = quiet_f32(e.global::<f32>(0x0101_e340));
            let lighting = typed_call!(
                crate::forms::FAMILY,
                0x0052_4c90,
                crate::forms::methods::tesobjectweap_read_global(e)
            )
            .into_ret()
            .u32();
            let p = frame.at(0x194);
            let point = [e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8)];
            if !typed_call!(
                crate::scene::FAMILY,
                0x004b_61d0,
                crate::scene::unplaced_a_004::test_point_in_frustum(
                    e,
                    crate::word_as(point[0]),
                    crate::word_as(point[1]),
                    crate::word_as(point[2]),
                    crate::word_as(lighting),
                    crate::word_as(forty)
                )
            )
            .into_ret()
            .bool()
            {
                allow_hit_sound = false;
            }
        } else {
            allow_hit_sound = false;
        }
    } else {
        allow_hit_sound = false;
    }
    let location = typed_call!(
        crate::multibound::FAMILY,
        0x0067_33e0,
        crate::multibound::getters::word_at_48(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    if location != 0 {
        explosion_emit_decals(e, this, frame, effect, location);
    }
    if allow_hit_sound && e.mem.u8(this.addr() + 0xd9) == 0 {
        explosion_play_hit_sound(e, this, frame, effect);
    }
    explosion_play_effect_sounds(e, this, frame, effect);
}

#[allow(dead_code)]
fn explosion_emit_decals(
    e: &mut Engine,
    this: Ptr,
    frame: &ExplosionEffectFrame,
    effect: u32,
    location: u32,
) {
    let minimum = quiet_f32(
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_40c0,
            crate::cell_refs::operations::query_offset_2(e, crate::word_as(effect))
        )
        .into_ret()
        .f32(),
    );
    let maximum = quiet_f32(
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_40a0,
            crate::cell_refs::operations::query_offset(e, crate::word_as(effect))
        )
        .into_ret()
        .f32(),
    );
    let magnitude = quiet_f32(
        typed_call!(
            crate::forms::FAMILY,
            0x0047_6b70,
            crate::forms::operations::random_float(
                e,
                crate::word_as(maximum),
                crate::word_as(minimum)
            )
        )
        .into_ret()
        .f32(),
    );
    let caster = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2a70,
        crate::havok::decal_caster::cached_caster(
            e,
            crate::word_as(magnitude),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_33c0,
        crate::havok::decal_caster::choose_layers(e, crate::word_as(caster), crate::word_as(0u32))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_1a10,
        crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
            e,
            crate::word_as(caster),
            crate::word_as(8u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_1a10,
        crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
            e,
            crate::word_as(caster),
            crate::word_as(0x1du32),
            crate::word_as(0u32)
        )
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let world = if cell == 0 {
        0
    } else {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
        .into_ret()
        .u32()
    };
    if world == 0 {
        return;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x0062_31a0,
        crate::havok::decal_caster::decal_caster_add(
            e,
            crate::word_as(caster),
            crate::word_as(world)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008a_ff30,
        crate::ai::actor_melee::collector_new(e, crate::word_as(frame.point(0x7c8)))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x0062_3090,
        crate::havok::decal_caster::pair_records(
            e,
            crate::word_as(caster),
            crate::word_as(frame.point(0x194)),
            crate::word_as(frame.point(0x7c8))
        )
    );
    let iterator = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(frame.point(0x7c8)))
    )
    .into_ret()
    .u32();
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, iterator))
        .into_ret()
        .i32();
    let heading = quiet_f32(
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4240,
            crate::cell_refs::operations::query_elapsed_time_owner(e)
        )
        .into_ret()
        .f32(),
    );
    let random_maximum = quiet_f32(e.global::<f32>(0x0101_e570));
    let random = quiet_f32(
        typed_call!(
            crate::forms::FAMILY,
            0x0047_6b70,
            crate::forms::operations::random_float(
                e,
                crate::word_as(0.0f32),
                crate::word_as(random_maximum)
            )
        )
        .into_ret()
        .f32(),
    );
    let random = typed_call!(
        crate::crt::FAMILY,
        0x0040_6cc0,
        crate::crt::game_wrappers::floor_float_copy(e, crate::word_as(random))
    )
    .into_ret()
    .f64();
    let random_mode = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, random)
    )
    .into_ret()
    .u32() as u8;
    for index in 0..count {
        explosion_decal_for_hit(
            e,
            this,
            frame,
            effect,
            location,
            magnitude,
            heading,
            random_mode,
            index,
        );
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_9900,
        crate::havok::lifecycle::destruct_3(e, crate::word_as(frame.point(0x7c8)))
    );
}

#[allow(dead_code)]
#[allow(clippy::too_many_arguments)]
fn explosion_decal_for_hit(
    e: &mut Engine,
    this: Ptr,
    frame: &ExplosionEffectFrame,
    effect: u32,
    location: u32,
    magnitude: f32,
    heading: f32,
    random_mode: u8,
    index: i32,
) {
    let iterator = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(frame.point(0x7c8)))
    )
    .into_ret()
    .u32();
    let hit = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_e150,
        crate::env::trap::element_address(e, crate::word_as(iterator), crate::word_as(index))
    );
    let object = e.mem.u32(hit + 8);
    if object == 0 {
        return;
    }
    let mut part = e.mem.u32(frame.at(0x5b4));
    let iterator = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(frame.point(0x7c8)))
    )
    .into_ret()
    .u32();
    let hit = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_e150,
        crate::env::trap::element_address(e, crate::word_as(iterator), crate::word_as(index))
    );
    let material = e.mem.u32(hit + 12);
    if material == u32::MAX {
        let pointer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
        let shape = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a40,
            crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(pointer))
        )
        .into_ret()
        .u32();
        if shape == 0 {
            return;
        }
        part = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_05a0,
            crate::havok::zone_target::material_index(e, crate::word_as(shape))
        );
    } else {
        let pointer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
        let shape = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a40,
            crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(pointer))
        )
        .into_ret()
        .u32();
        if shape == 0 {
            return;
        }
        let body = e.vcall(shape, 0xcc, &args![]).u32();
        if body != 0 {
            part = e.vcall(body, 0xe0, &args![material]).u32();
        }
    }
    if part != e.mem.u32(frame.at(0x5b4)) {
        return;
    }

    let shape = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b540,
        crate::dispatch::scene::handle_3d(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    let probe = typed_call!(
        crate::dispatch::FAMILY,
        0x008c_71b0,
        crate::dispatch::refs::store_word(
            e,
            crate::word_as(frame.point(0x7f4)),
            crate::word_as(shape)
        )
    )
    .addr();
    let kind = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a20,
        crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(probe))
    )
    .into_ret()
    .i32();
    let dynamic_shape = kind == 1;
    let node = if dynamic_shape {
        let body = typed_call!(
            crate::forms::FAMILY,
            0x004b_59f0,
            crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        if body == 0 {
            0
        } else {
            let property = typed_call!(
                crate::havok::FAMILY,
                0x00c8_5ef0,
                crate::havok::bodies::world_object_property(
                    e,
                    crate::word_as(frame.point(0x808)),
                    crate::word_as(body),
                    crate::word_as(0x011f_4a20u32)
                )
            )
            .addr();
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, property));
            if node != 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
                )
                .into_ret()
                .u32()
                    != 0
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
                )
                .into_ret()
                .u32()
            } else {
                node
            }
        }
    } else {
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_fa90,
            crate::havok::world::scene_object_of(e, crate::word_as(object))
        )
        .into_ret()
        .u32()
    };
    let reference = typed_call!(
        crate::scene::FAMILY,
        0x0056_f930,
        crate::scene::helpers::reference_for_3d(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if !dynamic_shape
        && (reference == 0
            || !typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_1060,
                crate::cell_refs::bgsdecalmanager::fn_004a1060(
                    e,
                    crate::word_as(reference),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool())
    {
        return;
    }

    let p = frame.at(0x194);
    let position = [e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8)];
    let world: u32 = e.global(0x011d_ea10);
    let marker = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_19d0,
        crate::cell_refs::tes_rest::fn_004519d0(
            e,
            crate::word_as(world),
            crate::word_as(position[0]),
            crate::word_as(position[1]),
            crate::word_as(position[2])
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_37b0,
        crate::cell_refs::bgsdecalmanager::fn_004a37b0(e, crate::word_as(frame.point(0x890)))
    );
    copy_explosion_point(e, frame.at(0x890), this.addr() + 0xe8);
    copy_explosion_point(e, frame.at(0x884), this.addr() + 0xf4);
    e.mem.set_f32(frame.at(0x858), quiet_f32(magnitude));
    e.mem.set_f32(frame.at(0x854), quiet_f32(magnitude));
    let opacity = quiet_f32(
        typed_call!(
            crate::ai::FAMILY,
            0x008a_ff10,
            crate::ai::actor_melee::impact_value_54(e, crate::word_as(effect))
        )
        .into_ret()
        .f32(),
    );
    e.mem.set_f32(frame.at(0x850), opacity);
    e.mem.set_u32(frame.at(0x868), node);
    e.mem.set_u32(frame.at(0x860), location);
    e.mem.set_f32(frame.at(0x84c), quiet_f32(heading));
    e.mem.set_u8(frame.at(0x820), random_mode);
    let red = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4140,
        crate::cell_refs::operations::test_offset_2(e, crate::word_as(effect))
    )
    .into_ret()
    .u32() as u8;
    e.mem.set_u8(frame.at(0x81b), red);
    let green = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4180,
        crate::cell_refs::operations::test_offset_3(e, crate::word_as(effect))
    )
    .into_ret()
    .u32() as u8;
    e.mem.set_u8(frame.at(0x81c), green);
    let blue = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4100,
        crate::cell_refs::operations::test_offset(e, crate::word_as(effect))
    )
    .into_ret()
    .u32() as u8;
    e.mem.set_u8(frame.at(0x81d), blue);
    let scale = quiet_f32(
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_41c0,
            crate::cell_refs::operations::virtual_actor_path_handler_query_offset(
                e,
                crate::word_as(effect)
            )
        )
        .into_ret()
        .f32(),
    );
    e.mem.set_f32(frame.at(0x844), scale);
    let flag = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_41e0,
        crate::cell_refs::operations::query_offset_3(e, crate::word_as(effect))
    )
    .into_ret()
    .u32() as u8;
    e.mem.set_u8(frame.at(0x81a), flag);
    let offset = quiet_f32(
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_40e0,
            crate::cell_refs::operations::tes_actor_base_data_query_offset(
                e,
                crate::word_as(effect)
            )
        )
        .into_ret()
        .f32(),
    );
    e.mem.set_f32(frame.at(0x83c), offset);
    let lifetime = quiet_f32(
        typed_call!(
            crate::ai::FAMILY,
            0x009a_9350,
            crate::ai::combat_utilities::sectors::float_at_38(e, crate::word_as(effect))
        )
        .into_ret()
        .f32(),
    );
    e.mem.set_f32(frame.at(0x838), lifetime);
    let packed = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4220,
        crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    let divisor: f64 = e.global(0x0101_e568);
    let r = quiet_f32(((packed >> 16 & 0xff) as f64 / divisor) as f32);
    let packed = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4220,
        crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    let divisor: f64 = e.global(0x0101_e568);
    let g = quiet_f32(((packed >> 8 & 0xff) as f64 / divisor) as f32);
    let packed = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4220,
        crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    let divisor: f64 = e.global(0x0101_e568);
    let b = quiet_f32(((packed & 0xff) as f64 / divisor) as f32);
    let colour = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, frame.point(0x8b4), b, g, r)
    );
    copy_explosion_point(e, frame.at(0x830), colour);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3fe0,
        crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(
            e,
            crate::word_as(marker),
            crate::word_as(frame.point(0x890)),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
}

#[allow(dead_code)]
fn explosion_play_hit_sound(e: &mut Engine, this: Ptr, frame: &ExplosionEffectFrame, effect: u32) {
    let filename = e.vcall(effect + 0x18, 0x14, &args![]).u32();
    if filename == 0 || e.mem.u8(filename) == 0 {
        return;
    }
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, frame.point(0x8c4))
    );
    let mode = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(effect))
    )
    .into_ret()
    .u32();
    match mode {
        1 => {
            let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            let point = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(position),
                    crate::word_as(frame.point(0x8d4)),
                    crate::word_as(frame.point(0x194))
                )
            )
            .addr();
            copy_explosion_point(e, frame.at(0x8c4), point);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(frame.point(0x8c4)))
            );
        }
        2 => {
            let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(position),
                    crate::word_as(frame.point(0x8e0)),
                    crate::word_as(frame.point(0x194))
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(frame.point(0x8e0)))
            );
            copy_explosion_point(e, frame.at(0x8ec), frame.at(0x1a0));
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(frame.point(0x8ec)))
            );
            let dot = typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, frame.point(0x8ec), frame.point(0x8e0))
            );
            let two: f64 = e.global(0x0101_1590);
            let projection = quiet_f32((dot as f64 * two) as f32);
            let scaled = typed_call!(
                crate::pathing::FAMILY,
                0x004a_3760,
                crate::pathing::point::scaled(
                    e,
                    crate::word_as(frame.point(0x908)),
                    crate::word_as(projection),
                    crate::word_as(frame.point(0x8ec))
                )
            )
            .addr();
            let reflected = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(scaled),
                    crate::word_as(frame.point(0x8f8)),
                    crate::word_as(frame.point(0x8e0))
                )
            )
            .addr();
            copy_explosion_point(e, frame.at(0x8c4), reflected);
        }
        _ => {
            copy_explosion_point(e, frame.at(0x8c4), frame.at(0x1a0));
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(frame.point(0x8c4)))
            );
        }
    }
    let first = frame.at(0x8c4);
    let second = frame.at(0x194);
    let first = [e.mem.u32(first), e.mem.u32(first + 4), e.mem.u32(first + 8)];
    let second = [
        e.mem.u32(second),
        e.mem.u32(second + 4),
        e.mem.u32(second + 8),
    ];
    let volume = quiet_f32(
        typed_call!(
            crate::forms::FAMILY,
            0x0050_8100,
            crate::forms::fields::read_f32_at_30(e, crate::word_as(effect))
        )
        .into_ret()
        .f32(),
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::magic::FAMILY,
        0x0068_90b0,
        crate::magic::effect_updates::create_particle(
            e,
            crate::word_as(cell),
            crate::word_as(volume),
            crate::word_as(filename),
            crate::word_as(first[0]),
            crate::word_as(first[1]),
            crate::word_as(first[2]),
            crate::word_as(second[0]),
            crate::word_as(second[1]),
            crate::word_as(second[2]),
            crate::word_as(1.0f32),
            crate::word_as(7u32),
            crate::word_as(0u32)
        )
    );
}

#[allow(dead_code)]
fn explosion_play_effect_sounds(
    e: &mut Engine,
    _this: Ptr,
    frame: &ExplosionEffectFrame,
    effect: u32,
) {
    for (getter, handle_offset) in [(0x0068_a810, 0x918), (0x0068_a830, 0x928)] {
        let filename = e.call(getter, &args![effect]).u32();
        if filename == 0 {
            continue;
        }
        let file = typed_call!(
            crate::dispatch::FAMILY,
            0x0051_1840,
            crate::dispatch::forward::forward_to_member_get_location_name(
                e,
                crate::word_as(filename)
            )
        )
        .into_ret()
        .u32();
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        e.call(
            0x00ad_7480,
            &args![audio, frame.point(handle_offset), file, 0x4102u32, filename],
        );
        let position = frame.at(0x194);
        let xyz = [0, 4, 8]
            .map(|offset| quiet_f32(f32::from_bits(e.mem.u32(position + offset))).to_bits());
        e.call(
            0x00ad_8b60,
            &args![frame.point(handle_offset), xyz[0], xyz[1], xyz[2]],
        );
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(
                e,
                crate::word_as(frame.point(handle_offset)),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(frame.point(handle_offset)))
        );
    }
}

// Typed from 009ae6e0
/// Applies contact, hit, decal and sound effects through the PC stack frame.
// open: compiler SEH cleanup after temporary construction/callback failure is not modeled.
pub fn explosion_apply_effects(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object + 0xa0)) == 0 {
        return;
    }
    if e.mem.i32(object + 0xe4) > 0 && e.mem.u8(object + 0xd6) != 0 && e.mem.u8(object + 0xd7) == 0
    {
        typed_call!(
            crate::ai::FAMILY,
            0x009a_fef0,
            crate::ai::explosion::fn_009afef0(e, crate::word_as(this))
        );
    }
    if e.mem.u8(object + 0xd5) == 0 || e.mem.u8(object + 0xd4) != 0 {
        return;
    }
    e.mem.set_u8(object + 0xd4, 1);

    e.with_stack(0x948, |e, block| {
        let frame = ExplosionEffectFrame {
            ebp: (block.addr() + 0x938 + 15) & !15,
        };
        let collider_capacity_slot = typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(0x011d_10a4u32))).into_ret().u32();
        let collider_capacity = e.mem.u32(collider_capacity_slot);
        typed_call!(crate::ai::FAMILY, 0x009b_2cb0, crate::ai::operations::explosion_initialize(e, crate::word_as(frame.point(0x28)), crate::word_as(collider_capacity)));
        let collider_capacity_slot = typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(0x011d_10a4u32))).into_ret().u32();
        let collider_capacity = e.mem.u32(collider_capacity_slot);
        let collider_buffer = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, frame.point(0x28))
        );
        typed_call!(crate::ai::FAMILY, 0x009a_faf0, crate::ai::explosion::fn_009afaf0(e, crate::word_as(frame.point(0x40)), crate::word_as(collider_buffer), crate::word_as(collider_capacity)));
        typed_call!(crate::havok::FAMILY, 0x00cb_d960, crate::havok::methods::initialize_globals_callback_word(e));
        let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object + 0xa0));
        typed_call!(crate::havok::FAMILY, 0x00c9_f1e0, crate::havok::shape_queries_and_streams::bhksimpleshapephantom_object::calls_the_handler_of_each_element_from_the_last(e, crate::word_as(phantom), crate::word_as(frame.point(0x40))));
        let has_contacts = typed_call!(crate::ai::FAMILY, 0x009a_fc70, crate::ai::methods::explosion_query_offset(e, crate::word_as(frame.point(0x40)), crate::word_as(frame.at(0x41)))).into_ret().u32();
        if typed_call!(crate::cell_refs::FAMILY, 0x0056_09f0, crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(has_contacts))).into_ret().bool() {
            let count = typed_call!(crate::dispatch::FAMILY, 0x009a_fc50, crate::dispatch::forward::explosion_forward_to_member_3(e, crate::word_as(frame.point(0x40)))).into_ret().i32();
            let records: Ptr = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, frame.point(0x28))
            )
            .into_ret()
            .ptr();
            typed_call!(crate::ai::FAMILY, 0x009b_2e00, crate::ai::operations::explosion_invoke(e, crate::word_as(records), crate::word_as(count)));
        }

        let debug_level_slot = typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0a78u32))).into_ret().u32();
        if e.mem.i32(debug_level_slot) > 1 {
            let mut index = 0;
            while index
                < typed_call!(crate::dispatch::FAMILY, 0x009a_fc50, crate::dispatch::forward::explosion_forward_to_member_3(e, crate::word_as(frame.point(0x40)))).into_ret().u32() as i32
            {
                let records: Ptr = typed_call!(crate::dispatch::FAMILY, 0x009a_fc30, crate::dispatch::forward::explosion_forward_to_member_2(e, crate::word_as(frame.point(0x40)))).into_ret().ptr();
                let row = records
                    .addr()
                    .wrapping_add((index as u32).wrapping_mul(0x70));
                engine_core::typed_call!(crate::env::FAMILY, 0x0063_2d40, crate::env::cast::copy_contact(e, crate::word_as(frame.point(0xc0)), crate::word_as(row)));
                typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, frame.point(0xcc))
                );
                let source = typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, frame.point(0xc0))
                );
                typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(frame.point(0xcc)), crate::word_as(source)));
                typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, frame.point(0xd8))
                );
                let source = typed_call!(crate::dispatch::FAMILY, 0x0046_0140, crate::dispatch::refs::at_10(e, crate::word_as(frame.point(0xc0)))).addr();
                typed_call!(crate::cell_refs::FAMILY, 0x004a_3970, crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(e, crate::word_as(frame.point(0xd8)), crate::word_as(source)));
                explosion_debug_contact(e, &frame);
                index += 1;
            }
        }

        let mut found = false;
        let mut index = 0;
        while !found
            && index
                < typed_call!(crate::dispatch::FAMILY, 0x009a_fc50, crate::dispatch::forward::explosion_forward_to_member_3(e, crate::word_as(frame.point(0x40)))).into_ret().u32() as i32
        {
            let records: Ptr = typed_call!(crate::dispatch::FAMILY, 0x009a_fc30, crate::dispatch::forward::explosion_forward_to_member_2(e, crate::word_as(frame.point(0x40)))).into_ret().ptr();
            let row = records
                .addr()
                .wrapping_add((index as u32).wrapping_mul(0x70));
            engine_core::typed_call!(crate::env::FAMILY, 0x0063_2d40, crate::env::cast::copy_contact(e, crate::word_as(frame.point(0x180)), crate::word_as(row)));
            let collidable = e.mem.u32(frame.at(0x138));
            if collidable != 0 {
                let object_3d = typed_call!(crate::forms::FAMILY, 0x004b_5820, crate::forms::file_records::get_av_object_for_collidable(e, crate::word_as(collidable))).into_ret().u32();
                let reference = typed_call!(crate::scene::FAMILY, 0x0056_f930, crate::scene::helpers::reference_for_3d(e, crate::word_as(object_3d))).into_ret().u32();
                if reference == 0 || !e.vcall(reference, 0x100, &args![]).bool() {
                    explosion_scan_contact(e, this, &frame, object_3d, &mut found);
                }
            }
            index += 1;
        }
        if e.mem.u8(object + 0xd5) != 0 && e.mem.u8(object + 0xd6) == 0 {
            typed_call!(crate::ai::FAMILY, 0x009b_00a0, crate::ai::explosion::explosion_process_targets(e, crate::word_as(this)));
        }
        typed_call!(crate::dispatch::FAMILY, 0x009a_fc10, crate::dispatch::forward::explosion_forward(e, crate::word_as(frame.point(0x40))));
        e.inline_helper()
            .call(0x009b_2d30, &args![frame.point(0x28)]);
    });
}

// Typed from 009b00a0
/// `Explosion::ProcessTargets` (Xbox PDB): visits the target list, computes
/// explosion power and radiation falloff, then applies hits and impulses.
pub fn explosion_process_targets(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u8(object + 0xd6, 1);
    e.with_stack(0x110, |e, stack| {
        let ebp = stack.addr() + 0x110;
        let at = |offset: u32| ebp - offset;
        let mut cursor = object + 0xa4;
        while cursor != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, cursor))
        {
            let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
            let target_record = e.mem.u32(entry);
            cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
            if target_record == 0
                || e.mem.u32(target_record) == 0
                || e.mem.u8(target_record + 6) != 0
            {
                continue;
            }
            let target = e.mem.u32(target_record);
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_7ba0,
                crate::forms::fields::test_bit_23_at_8(e, crate::word_as(target))
            )
            .into_ret()
            .bool()
            {
                continue;
            }
            let target = e.mem.u32(target_record);
            if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, target)) {
                continue;
            }

            let origin = e.vcall(object, 0x1f4, &args![]).u32();
            let target = e.mem.u32(target_record);
            // The two pushes before this getter remain on the stack for
            // 00439ef0; the virtual getter itself takes no arguments.
            let target_origin = e.vcall(target, 0x1f4, &args![]).u32();
            let separation = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(target_origin),
                    crate::word_as(at(0xd0)),
                    crate::word_as(origin)
                )
            )
            .addr();
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(separation))
            )
            .into_ret()
            .f32();
            // 00644930 reads only this; the pending distance goes to 00647920.
            let radius = typed_call!(
                crate::forms::FAMILY,
                0x0064_4930,
                crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))
            )
            .into_ret()
            .f32();
            let power = typed_call!(
                crate::forms::FAMILY,
                0x0064_7920,
                crate::forms::impact_records::combat_formulas_calc_explosion_power(
                    e,
                    crate::word_as(radius),
                    crate::word_as(distance)
                )
            )
            .into_ret()
            .f32();
            let radiation = typed_call!(
                crate::ai::FAMILY,
                0x008d_01e0,
                crate::ai::run_008cfbc0::speed(e, crate::word_as(this))
            )
            .into_ret()
            .f32();
            let falloff = if radiation as f64 > e.global::<f64>(0x0101_2060) {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0064_7920,
                    crate::forms::impact_records::combat_formulas_calc_explosion_power(
                        e,
                        crate::word_as(radiation),
                        crate::word_as(distance)
                    )
                )
                .into_ret()
                .f32()
            } else {
                1.0
            };
            if falloff as f64 > e.global::<f64>(0x0101_2060) {
                let target = e.mem.u32(target_record);
                if e.vcall(target, 0x100, &args![]).bool()
                    && e.mem.u32(target_record) == e.global::<u32>(0x011d_ea3c)
                {
                    let base = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    let modifier =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x68));
                    if modifier != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0052_99a0,
                            crate::cell_refs::scene_effects::form_trigger(
                                e,
                                crate::word_as(modifier),
                                crate::word_as(falloff),
                                crate::word_as(0u32)
                            )
                        );
                    }
                }
            }
            if (power as f64).partial_cmp(&e.global::<f64>(0x0101_2060))
                != Some(std::cmp::Ordering::Greater)
            {
                continue;
            }
            if e.mem.u8(target_record + 5) != 0 {
                let source = e.vcall(object, 0x168, &args![]).u32();
                let target = e.mem.u32(target_record);
                e.vcall(target, 0x164, &args![source]);
            }
            let target = e.mem.u32(target_record);
            let actor = if e.vcall(target, 0x100, &args![]).bool() {
                e.mem.u32(target_record)
            } else {
                0
            };
            if actor != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_5300,
                    crate::ai::actor_alert::process_slot_778(e, crate::word_as(actor))
                );
            }
            let owner = if e.vcall(object, 0x168, &args![]).u32() != 0 {
                let source = e.vcall(object, 0x168, &args![]).u32();
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, source))
            } else {
                0
            };
            let target = e.mem.u32(target_record);
            // The pushed flag belongs to SetActionFlag: 005d43c0 is a
            // no-argument getter for the embedded script object.
            let action = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32();
            e.call(0x005a_c750, &args![owner, action, 0x80u32]);
            let has_weapon = !typed_call!(
                crate::ai::FAMILY,
                0x009b_0900,
                crate::ai::fields::explosion_read_u32_at_e0(e, crate::word_as(this))
            )
            .into_ret()
            .ptr::<()>()
            .is_null();
            let target = e.mem.u32(target_record);
            let action = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32();
            let weapon = if has_weapon {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009b_0900,
                    crate::ai::fields::explosion_read_u32_at_e0(e, crate::word_as(this))
                )
                .addr()
            } else {
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                )
                .into_ret()
                .u32()
            };
            e.call(0x005a_c750, &args![weapon, action, 0x100u32]);
            let damage = (typed_call!(
                crate::ai::FAMILY,
                0x009b_0f80,
                crate::ai::explosion::fn_009b0f80(e, crate::word_as(this))
            )
            .into_ret()
            .f32() as f64
                * power as f64) as f32;
            let target = e.mem.u32(target_record);
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_7ba0,
                crate::forms::fields::test_bit_23_at_8(e, crate::word_as(target))
            )
            .into_ret()
            .bool()
                && typed_call!(
                    crate::ai::FAMILY,
                    0x009a_cce0,
                    crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
                )
                .addr()
                    == e.global::<u32>(0x011d_ea3c)
            {
                let player = e.global::<u32>(0x011d_ea3c);
                let amount = quiet_f32(e.global::<f32>(0x0102_918c));
                e.call(0x0096_3eb0, &args![player, 10u32, amount, 0u32]);
            }
            if actor == 0 {
                let target = e.mem.u32(target_record);
                e.vcall(target, 0x144, &args![damage, 0u32]);
                continue;
            }

            let origin = e.vcall(object, 0x1f4, &args![]).u32();
            let position = [
                e.mem.u32(origin),
                e.mem.u32(origin + 4),
                e.mem.u32(origin + 8),
            ];
            if !typed_call!(
                crate::ai::FAMILY,
                0x009b_1810,
                crate::ai::explosion::explosion_run_los_pick(
                    e,
                    crate::word_as(this),
                    crate::word_as(position[0]),
                    crate::word_as(position[1]),
                    crate::word_as(position[2]),
                    crate::word_as(Ptr::<()>::new(actor))
                )
            )
            .into_ret()
            .bool()
            {
                continue;
            }

            let hit = at(0x98);
            typed_call!(
                crate::ai::FAMILY,
                0x009b_4d90,
                crate::ai::operations::hit_data_constructor(e, crate::word_as(hit))
            );
            let cause = e.mem.u32(object + 0xc8);
            let cause = if cause != 0 && e.vcall(cause, 0x100, &args![]).bool() {
                e.mem.u32(object + 0xc8)
            } else {
                0
            };
            typed_call!(
                crate::ai::FAMILY,
                0x009b_5770,
                crate::ai::combat_procedures::hit_data_initialize_explosion_data(
                    e,
                    crate::word_as(hit),
                    crate::word_as(cause),
                    crate::word_as(actor),
                    crate::word_as(this),
                    crate::word_as(damage)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0089_a760,
                crate::ai::actor_p3::actor_hit_me(
                    e,
                    crate::word_as(actor),
                    crate::word_as(hit),
                    crate::word_as(0u32)
                )
            );
            if actor == e.global::<u32>(0x011d_ea3c) {
                explosion_player_hit_effect(e, at, power);
            }
            explosion_target_impulse(e, this, actor);
            if !e.vcall(actor, 0x22c, &args![0u32]).bool() {
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                let has_first = typed_call!(
                    crate::forms::FAMILY,
                    0x0047_7950,
                    crate::forms::bgs_explosion::get_data(
                        e,
                        crate::word_as(base),
                        crate::word_as(4u32)
                    )
                )
                .into_ret()
                .bool();
                let apply = if has_first {
                    true
                } else {
                    let base = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_81e0,
                        crate::extra_data::access::save_form(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0047_7950,
                        crate::forms::bgs_explosion::get_data(
                            e,
                            crate::word_as(base),
                            crate::word_as(8u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let component = quiet_f32(e.mem.f32(at(0x84)));
                        let component = typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_62c0,
                            crate::crt::math::ftol2_sse(e, component as f64)
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0064_6400,
                            crate::forms::impact_records::knockdown_test(
                                e,
                                crate::word_as(actor + 0xa4),
                                crate::word_as(component)
                            )
                        )
                        .into_ret()
                        .bool()
                    } else {
                        false
                    }
                };
                if apply {
                    e.inline_helper().call(
                        0x009b_0d70,
                        &engine_core::args![this, Ptr::<()>::new(actor), power],
                    );
                }
            }
            if e.vcall(actor, 0x22c, &args![0u32]).bool() {
                let motion = if actor == e.global::<u32>(0x011d_ea3c) {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0095_0bb0,
                        crate::ai::actor_update::player_3d(
                            e,
                            crate::word_as(actor),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32()
                } else {
                    e.vcall(actor, 0x1d0, &args![]).u32()
                };
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a350,
                    crate::havok::display_streams::bhk_world_set_motion(
                        e,
                        crate::word_as(motion),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(at(0xc4)),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(motion), crate::word_as(at(0xc4)))
                );
            }
        }
    });
}

fn explosion_player_hit_effect(e: &mut Engine, at: impl Fn(u32) -> u32, power: f32) {
    let threshold = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(0x011d_0030u32))
    )
    .into_ret()
    .u32();
    if e.mem.f32(threshold).partial_cmp(&power) != Some(std::cmp::Ordering::Less) {
        return;
    }
    let mut points = [0u32; 3];
    for (index, (first, second)) in [
        (0x011c_fea0u32, 0x011d_0490u32),
        (0x011d_0d38, 0x011d_0edc),
        (0x011d_05e0, 0x011d_00d8),
    ]
    .into_iter()
    .enumerate()
    {
        let second = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(second))
        )
        .into_ret()
        .u32();
        let second = quiet_f32(e.mem.f32(second));
        let first = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(first))
        )
        .into_ret()
        .u32();
        let first = quiet_f32(e.mem.f32(first));
        points[index] = at(0xb4 - index as u32 * 8);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(points[index]),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
    let scaled_second = typed_call!(
        crate::forms::FAMILY,
        0x0053_2fd0,
        crate::forms::fallout_shared::scale_four_into(
            e,
            crate::word_as(at(0xd8)),
            crate::word_as(power),
            crate::word_as(points[1])
        )
    )
    .into_ret()
    .u32();
    let scaled_first = typed_call!(
        crate::forms::FAMILY,
        0x0053_2fd0,
        crate::forms::fallout_shared::scale_four_into(
            e,
            crate::word_as(at(0xe0)),
            crate::word_as(power),
            crate::word_as(points[0])
        )
    )
    .into_ret()
    .u32();
    let interface = e.call(0x0070_5950, &args![]).u32();
    typed_call!(
        crate::interface::FAMILY,
        0x007f_78f0,
        crate::interface::run_007f7770::fn_007f78f0(
            e,
            crate::word_as(interface),
            crate::word_as(scaled_first),
            crate::word_as(scaled_second),
            crate::word_as(points[2])
        )
    );
}

fn explosion_target_impulse(e: &mut Engine, this: Ptr, actor: u32) {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let source = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x54));
    if source == 0 {
        return;
    }
    let owner = typed_call!(
        crate::ai::FAMILY,
        0x009a_cce0,
        crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
    )
    .addr();
    let owner_is_actor = owner != 0 && {
        let reloaded_owner = typed_call!(
            crate::ai::FAMILY,
            0x009a_cce0,
            crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
        )
        .addr();
        e.vcall(reloaded_owner, 0x100, &args![]).bool()
    };
    if !owner_is_actor && e.mem.u32(this.addr() + 0xdc) == 0 {
        return;
    }
    let location = if source == 0 { 0 } else { source + 0x18 };
    let point = if actor == 0 { 0 } else { actor + 0x94 };
    let caster = e.mem.u32(this.addr() + 0xdc);
    if caster != 0 {
        e.vcall(
            caster + 0xc,
            0xc,
            &args![location, 0u32, point, 1.0f32, 0u32],
        );
    } else {
        let owner = typed_call!(
            crate::ai::FAMILY,
            0x009a_cce0,
            crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
        )
        .addr();
        e.vcall(
            owner + 0x88,
            0xc,
            &args![location, 0u32, point, 1.0f32, 0u32],
        );
    }
}

// Typed from 009b1810
/// `Explosion::RunLOSPick` (Xbox PDB): raycasts toward the target's world
/// bound, then tries six offset points when the target has a controller.
// open: compiler SEH cleanup while collectors and ray inputs are live is not modeled.
pub fn explosion_run_los_pick(
    e: &mut Engine,
    this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    target: Ptr,
) -> bool {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_7950,
        crate::forms::bgs_explosion::get_data(e, crate::word_as(base), crate::word_as(0x10u32))
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    let node = if target.is_null() {
        0
    } else {
        e.vcall(target.addr(), 0x1d0, &args![]).u32()
    };
    let node = if target.addr() == e.global::<u32>(0x011d_ea3c) {
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(target), crate::word_as(0u32))
        )
        .into_ret()
        .u32()
    } else {
        node
    };
    if node == 0
        || typed_call!(
            crate::forms::FAMILY,
            0x004b_2960,
            crate::forms::inventory_updates::globalfunc_test_bound_radius(e, crate::word_as(node))
        )
        .into_ret()
        .u32()
            == 0
    {
        return false;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    let world = if cell == 0 {
        0
    } else {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
        .into_ret()
        .u32()
    };
    if world == 0 {
        return false;
    }

    e.with_stack(0x940, |e, stack| {
        let ebp = stack.addr() + 0x920;
        let at = |offset: u32| ebp - offset;
        let position = ebp + 0x10;
        for (index, word) in [x, y, z].into_iter().enumerate() {
            e.mem.set_u32(position + index as u32 * 4, word);
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_2870,
            crate::havok::collision_filter::bhk_collision_filter_set_multi_layer_collision(
                e,
                crate::word_as(0x27u32),
                crate::word_as(0x26206u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(at(0x88)),
                crate::word_as(12u32),
                crate::word_as(7u32),
                crate::word_as(0x0068_15c0u32)
            )
        );
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
        let centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
        copy_explosion_point(e, at(0x88), centre);

        let has_probes = e.vcall(target.addr(), 0x100, &args![]).bool()
            && e.vcall(target.addr(), 0x214, &args![]).u32() != 0;
        if has_probes {
            // Each point starts with the first bound centre. The PC asks for
            // the world bound and radius again for every axis adjustment.
            for (index, axis, sign) in [
                (1u32, 2u32, 1.0f64),
                (2, 2, -1.0),
                (3, 1, 1.0),
                (4, 1, -1.0),
                (5, 0, 1.0),
                (6, 0, -1.0),
            ] {
                let point = at(0x88) + index * 12;
                copy_explosion_point(e, point, at(0x88));
                let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
                let radius = typed_call!(
                    crate::scripts::FAMILY,
                    0x0084_d030,
                    crate::scripts::run::float_at_c(e, crate::word_as(bound))
                )
                .into_ret()
                .f64();
                let axis_address = point + axis * 4;
                let initial = e.mem.f32(axis_address);
                e.mem.set_f32(
                    axis_address,
                    (x87_step(initial as f64) + x87_step(sign) * (x87_step(radius) + radius))
                        .single(),
                );
            }
        }

        let ray = at(0x140);
        let id = at(0x144);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3c20,
            crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(id), crate::word_as(0u32))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(
                e,
                crate::word_as(id),
                crate::word_as(0x27u32)
            )
        );
        let selected = if e.vcall(target.addr(), 0x100, &args![]).bool() {
            target.addr()
        } else {
            0
        };
        let controller = if selected != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(selected))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        let controller = if controller != 0 {
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(selected))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::magic::FAMILY,
                0x0081_9250,
                crate::magic::projectiles::member_high_half(e, crate::word_as(controller))
            )
            .into_ret()
            .u32()
        } else {
            typed_call!(
                crate::scripts::FAMILY,
                0x005d_be10,
                crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
            )
            .into_ret()
            .u32()
        };
        typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(
                e,
                crate::word_as(id),
                crate::word_as(controller)
            )
        );
        let scale_slot = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011d_1344u32))
        )
        .into_ret()
        .u32();
        let scale = quiet_f32(e.mem.f32(scale_slot));
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(this.addr() + 0xf4),
                crate::word_as(at(0x154)),
                crate::word_as(scale)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(position), crate::word_as(scaled))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(ray),
                crate::word_as(e.mem.u32(id))
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(ray),
                crate::word_as(position)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3eb0,
            crate::cell_refs::decal_picks::fn_004a3eb0(
                e,
                crate::word_as(ray),
                crate::word_as(at(0x88))
            )
        );

        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a70,
            crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(at(0x480)))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3fb0,
            crate::cell_refs::lifecycle::clear_p_all_collector(
                e,
                crate::word_as(ray),
                crate::word_as(at(0x480))
            )
        );
        e.mem.set_u8(at(0x481), 0);
        e.vcall(world, 0xc8, &args![ray]);
        explosion_los_scan(e, this, ebp, position, 0x4f0, 0x4fc, 0x508, true);
        explosion_los_debug(e, ebp, position);

        if has_probes && e.mem.u8(at(0x481)) != 0 {
            for probe in 1..7 {
                if e.mem.u8(at(0x481)) == 0 {
                    break;
                }
                e.mem.set_u8(at(0x481), 0);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3a70,
                    crate::cell_refs::operations::bgsdecalmanager_construct(
                        e,
                        crate::word_as(at(0x870))
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3fb0,
                    crate::cell_refs::lifecycle::clear_p_all_collector(
                        e,
                        crate::word_as(ray),
                        crate::word_as(at(0x870))
                    )
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3eb0,
                    crate::cell_refs::decal_picks::fn_004a3eb0(
                        e,
                        crate::word_as(ray),
                        crate::word_as(at(0x88) + probe * 12)
                    )
                );
                e.vcall(world, 0xc8, &args![ray]);
                explosion_los_scan(e, this, ebp, position, 0x8e0, 0x8ec, 0x8f8, false);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3bc0,
                    crate::cell_refs::operations::bgsdecalmanager_destruct_2(
                        e,
                        crate::word_as(at(0x870))
                    )
                );
            }
        }
        let visible = e.mem.u8(at(0x481)) == 0;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3bc0,
            crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(at(0x480)))
        );
        visible
    })
}

#[allow(clippy::too_many_arguments)]
fn explosion_los_scan(
    e: &mut Engine,
    this: Ptr,
    ebp: u32,
    position: u32,
    hit_offset: u32,
    delta_offset: u32,
    scaled_offset: u32,
    first: bool,
) {
    let at = |offset: u32| ebp - offset;
    let ray = at(0x140);
    let mut index = 0i32;
    while e.mem.u8(at(0x481)) == 0 {
        let hits = typed_call!(
            crate::ai::FAMILY,
            0x008c_dd90,
            crate::ai::run_008caa70::word_at_a8(e, crate::word_as(ray))
        )
        .into_ret()
        .u32();
        let hits = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(hits))
        )
        .addr();
        let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits))
            .into_ret()
            .i32();
        if index >= count {
            break;
        }
        let hits = typed_call!(
            crate::ai::FAMILY,
            0x008c_dd90,
            crate::ai::run_008caa70::word_at_a8(e, crate::word_as(ray))
        )
        .into_ret()
        .u32();
        let hits = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(hits))
        )
        .addr();
        let row = typed_call!(
            crate::forms::FAMILY,
            0x004a_46b0,
            crate::forms::methods::get_stride(e, crate::word_as(hits), crate::word_as(index))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_6c30,
            crate::pathing::navmesh_misc::copy_assign_54(
                e,
                crate::word_as(at(hit_offset)),
                crate::word_as(row)
            )
        );
        // The second scan indexes probe points by this *hit* index in the PC
        // code, even though the outer loop has a separate probe index.
        let point = if first {
            at(0x88)
        } else {
            at(0x88) + (index as u32).wrapping_mul(12)
        };
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(point),
                crate::word_as(at(delta_offset)),
                crate::word_as(position)
            )
        );
        let fraction = quiet_f32(e.mem.f32(at(hit_offset - 0x10)));
        typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(at(scaled_offset)),
                crate::word_as(fraction),
                crate::word_as(at(delta_offset))
            )
        );
        let component = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_51b0,
            crate::cell_refs::methods::bgsprimitive_get_stride(
                e,
                crate::word_as(this.addr() + 0xf4),
                crate::word_as(2u32)
            )
        )
        .into_ret()
        .u32();
        let normal = e.mem.f32(component);
        let threshold = e.global::<f64>(0x0108_f2a8);
        let mut blocked = (normal as f64).partial_cmp(&threshold) != Some(std::cmp::Ordering::Less);
        if !blocked {
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(at(scaled_offset)))
            )
            .into_ret()
            .f64();
            e.mem.set_f64(at(scaled_offset + 8), distance);
            let setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(0x011d_150cu32))
            )
            .into_ret()
            .u32();
            blocked = (e.mem.f32(setting) as f64).partial_cmp(&e.mem.f64(at(scaled_offset + 8)))
                != Some(std::cmp::Ordering::Greater);
        }
        if blocked && first {
            let owner = typed_call!(
                crate::ai::FAMILY,
                0x009a_cce0,
                crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
            )
            .addr();
            if owner != 0 {
                let owner = typed_call!(
                    crate::ai::FAMILY,
                    0x009a_cce0,
                    crate::ai::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
                )
                .addr();
                blocked = !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_2370,
                    crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(owner))
                )
                .into_ret()
                .bool();
            }
        }
        if blocked {
            if first {
                let level = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0a78u32))
                )
                .into_ret()
                .u32();
                if e.mem.i32(level) > 0 {
                    e.call(0x005b_5e40, &args![0x0108_f294u32]);
                }
            }
            e.mem.set_u8(at(0x481), 1);
        }
        index += 1;
    }
}

fn explosion_los_debug(e: &mut Engine, ebp: u32, position: u32) {
    let at = |offset: u32| ebp - offset;
    let level = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(0x011d_0a78u32))
    )
    .into_ret()
    .u32();
    if e.mem.i32(level) <= 0 {
        return;
    }
    let colour = if e.mem.u8(at(0x481)) != 0 {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(at(0x520)),
                crate::word_as(1.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32)
            )
        )
        .into_ret()
        .u32()
    } else {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(at(0x534)),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32)
            )
        )
        .into_ret()
        .u32()
    };
    for offset in [0, 4, 8, 12] {
        e.mem
            .set_u32(at(0x548) + offset, e.mem.u32(colour + offset));
    }
    let marker = typed_call!(
        crate::forms::FAMILY,
        0x004b_3890,
        crate::forms::impact_records::build_segment(
            e,
            crate::word_as(position),
            crate::word_as(at(0x548)),
            crate::word_as(at(0x88)),
            crate::word_as(at(0x548)),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32();
    let duration = quiet_f32(e.global::<f32>(0x0101_81e8));
    let world = e.global::<u32>(0x011d_ea10);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8e20,
        crate::cell_refs::tes_p2::tes_add_temp_debug_object(
            e,
            crate::word_as(world),
            crate::word_as(marker),
            crate::word_as(duration)
        )
    );
}

#[allow(dead_code)]
impl ExplosionEffectFrame {
    fn at(&self, offset: u32) -> u32 {
        self.ebp - offset
    }

    fn point(&self, offset: u32) -> Ptr {
        Ptr::new(self.at(offset))
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009a_c200, explosion_ctor_ov2(Ptr, Ptr, Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x009a_c9c0, fn_009ac9c0(Ptr, Ptr, Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x009a_cd60, explosion_initialize(Ptr)),
        entry!(0x009a_d670, explosion_init_3d(Ptr)),
        entry!(0x009a_e5d0, fn_009ae5d0(Ptr, u32)),
        entry!(0x009a_e6e0, explosion_apply_effects(Ptr)),
        entry!(0x009a_faf0, fn_009afaf0(Ptr, u32, u32) -> Ptr),
        entry!(0x009a_fef0, fn_009afef0(Ptr)),
        entry!(0x009b_00a0, explosion_process_targets(Ptr)),
        entry!(0x009b_0920, fn_009b0920(Ptr, Ptr)),
        entry!(0x009b_0e00, fn_009b0e00(Ptr, Ptr, u8, u8) -> Ptr),
        entry!(0x009b_0f80, fn_009b0f80(Ptr) -> f32),
        entry!(0x009b_1320, fn_009b1320(Ptr)),
        entry!(0x009b_13a0, fn_009b13a0(Ptr)),
        entry!(0x009b_1450, fn_009b1450(Ptr) -> bool),
        entry!(0x009b_1510, fn_009b1510(Ptr, Ptr, Ptr, f32)),
        entry!(0x009b_1630, fn_009b1630(Ptr, Ptr, i32, f32)),
        entry!(0x009b_1810, explosion_run_los_pick(Ptr, u32, u32, u32, Ptr) -> bool),
        entry!(0x009b_22c0, fn_009b22c0(Ptr, Ptr)),
        entry!(0x009b_2790, fn_009b2790(Ptr, u32)),
        entry!(0x009b_2940, fn_009b2940(Ptr) -> bool),
        entry!(0x009b_2ed0, fn_009b2ed0(Ptr, i32, i32, u8)),
    ]
}
