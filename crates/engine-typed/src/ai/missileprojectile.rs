use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Projectile vtable slots (byte offsets): the 3D node (`0x1d0`, no stack
/// words) and the position (`0x1f4`, answers the address of three floats).
const GET_3D_SLOT: u32 = 0x1d0;
const POSITION_SLOT: u32 = 0x1f4;
/// The double constant the update compares with (`01012060`, 0.0 in the exe).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// Callees of `MissileProjectile::UpdateProjectile`, by address (`thiscall`
/// on the projectile unless said otherwise; stack words in brackets).
const UPDATE_DETACHED_3D: u32 = 0x009b_abe0;
const FIELD_110_GETTER: u32 = 0x0050_8070;
const FIELD_D4_GETTER: u32 = 0x0097_9260;
const END_FLIGHT: u32 = 0x009b_c8f0;
/// `00444d00` [mask]: whether the word at +0xc8 has any bit of the mask.
const FLAGS_C8_HAVE: u32 = 0x0044_4d00;
/// `00460140` (on a collidable's holder) and `GetAVObjectForCollidable`
/// (`004b5820`, `cdecl`).
const HOLDER_COLLIDABLE: u32 = 0x0046_0140;
const AV_OBJECT_FOR_COLLIDABLE: u32 = 0x004b_5820;
/// `00461130` (on an `NiAVObject`): its `+0x68`; `0062c250` [out, other]
/// on that: a 3x3 matrix product into `out`.
const WORLD_ROTATE_ADDRESS: u32 = 0x0046_1130;
const MATRIX_COMBINE: u32 = 0x0062_c250;
/// `0043fa80` [matrix] on a node: sets its rotation.
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
/// `Projectile::SetProjectileOrientation` (`009c6330`) [matrix].
const SET_PROJECTILE_ORIENTATION: u32 = 0x009c_6330;
/// `00440460` [out] on a node: its translation.
const NODE_TRANSLATE: u32 = 0x0044_0460;
/// `TESObjectREFR::SetLocationOnReference` (`00575830`) [point].
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// `Projectile::Sync3DWithReference` (`009bf470`) [two flags].
const SYNC_3D_WITH_REFERENCE: u32 = 0x009b_f470;
/// `00508070`, `00979260` and `00885bd0`: the floats at +0x110, +0xd4 and
/// +0xd8 (x87 `ST0`).
const FIELD_D8_GETTER: u32 = 0x0088_5bd0;
/// `008d8b80` (no stack words): an object the projectile aims at, or null
/// (folded body; the engine map's name is another class's).
const AIM_TARGET: u32 = 0x008d_8b80;
/// `009c5f30` [out] on that object: a point into `out`, answers its address.
const AIM_TARGET_POINT: u32 = 0x009c_5f30;
/// `Projectile::AimAtPoint` (`009c6030`) [x, y, z].
const AIM_AT_POINT: u32 = 0x009c_6030;
/// `00439ef0` [out, other] on a point: `this - other` into `out`.
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// `00457990` on a point: its length (x87).
const POINT_LENGTH: u32 = 0x0045_7990;
/// The settings `00403e20` (a float's address) and `00408d60` (a byte's
/// address) read, the `Setting`s `fProjectileReorientTracerMin` (`011cff34`),
/// `bProjectileDebug:Combat` (`011f20ec`), `fProjectileDebugDuration:Combat`
/// (`011f210c`) and `fArrowAgeMax` (`011ce684`), by their initializers.
/// `009bc8f0` is the call that ends the projectile.s flight (not
/// checked further here).
const SETTING_FLOAT: u32 = 0x0040_3e20;
const SETTING_BOOL: u32 = 0x0040_8d60;
const REORIENT_TRACER_MIN_SETTING: u32 = 0x011c_ff34;
const PROJECTILE_DEBUG_SETTING: u32 = 0x011f_20ec;
const DEBUG_DURATION_SETTING: u32 = 0x011f_210c;
const ARROW_AGE_MAX_SETTING: u32 = 0x011c_e684;
/// `009bf300` [time]: the projectile's movement step.
const MOVE_STEP: u32 = 0x009b_f300;
/// `00414430` [r, g, b, a] on a colour; `004b3890` (`cdecl`: from, colour,
/// to, colour, 1): a debug line; `TES::AddTempDebugObject` (`00458e20`)
/// [object, time] on the `TES` at `011dea10`.
const COLOR_SET: u32 = 0x0041_4430;
const MAKE_DEBUG_LINE: u32 = 0x004b_3890;
const ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
const TES_SINGLETON: u32 = 0x011d_ea10;
/// `00a68bf0` on the 3D node.
const NODE_UPDATE: u32 = 0x00a6_8bf0;
/// `004181e0` (the projectile's base form) and `009b88e0` on it (whether it
/// spins); the spin rates `00812870`, `009b88a0`, `009b88c0` (x87) on it.
const BASE_FORM: u32 = 0x0041_81e0;
const BASE_SPINS: u32 = 0x009b_88e0;
const SPIN_RATE_X: u32 = 0x0081_2870;
const SPIN_RATE_Y: u32 = 0x009b_88a0;
const SPIN_RATE_Z: u32 = 0x009b_88c0;
/// `NiMatrix3::MakeXRotation` (`00524ac0`), `MakeYRotation` (`0043f850`) and
/// `004a0c90` [angle] on a matrix.
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
const MAKE_Y_ROTATION: u32 = 0x0043_f850;
const MAKE_Z_ROTATION: u32 = 0x004a_0c90;
/// `006a9540` on a node: the address of its local rotation (`+0x34`).
const NODE_ROTATE_ADDRESS: u32 = 0x006a_9540;
/// `NiMatrix3::operator*` (`0043f8d0`) [out, other].
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// `0055d520`: the projectile's name; `005b5e40` (`cdecl`, variable) prints
/// "---> Get3D() has failed in MissileProjectile::UpdateProjectile for
/// projectile: %s!" (`0108fd78`) with level 0xb.
const NAME: u32 = 0x0055_d520;
const PRINT: u32 = 0x005b_5e40;
const GET_3D_FAILED_FORMAT: u32 = 0x0108_fd78;
/// `Projectile::CheckExplosion` (`009c3190`) [time].
const CHECK_EXPLOSION: u32 = 0x009c_3190;
/// `00450f90` [1] on the 3D node.
const NODE_DETACH: u32 = 0x0045_0f90;

/// The projectile's 3D node (vtable `+0x1d0`).
fn node_3d(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), GET_3D_SLOT, &args![]).u32()
}

/// `FCOMP` of the second value against the first and `TEST AH,5`/`JP`: true
/// when `second < first` (ordered).
fn below(first: f64, second: f64) -> bool {
    second < first
}

/// The check the update runs at the start and the end: the float at +0xd4
/// (`00979260`) below the one at +0x110 (`00508070`, stored as a double
/// first).
fn d4_below_110(e: &mut Engine, this: Ptr) -> bool {
    let limit = typed_call!(
        crate::forms::FAMILY,
        0x0050_8070,
        crate::forms::fields::read_f32_at_110(e, crate::word_as(this))
    )
    .into_ret()
    .f64();
    let alive = typed_call!(
        crate::ai::FAMILY,
        0x0097_9260,
        crate::ai::fields::read_f32_at_d4(e, crate::word_as(this))
    )
    .into_ret()
    .f64();
    below(limit, alive)
}

/// Whether the list at +0x88 is empty or the byte at +0x90 is set.
fn no_hits_or_flag_90(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.addr().wrapping_add(0x88))
    ) || e.mem.u8(this.addr().wrapping_add(0x90)) != 0
}

/// The first item of the list at +0x88.
fn first_hit(e: &mut Engine, this: Ptr) -> u32 {
    let item = typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.addr().wrapping_add(0x88))
    );
    e.mem.u32(item)
}

/// A setting's float as the x87 loads it.
fn setting_float(e: &mut Engine, setting: u32) -> f64 {
    let address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    x87_m32(e.mem.u32(address))
}

// Typed from 009b8030
/// `MissileProjectile::UpdateProjectile`, `thiscall`, `RET 4`: the time step.
pub fn missile_projectile_update_projectile(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    let time_bits = time.to_bits();
    let zero = f64::from_bits(e.mem.u64(ZERO_DOUBLE));
    if e.mem.u8(base.wrapping_add(0x154)) != 0 && node_3d(e, this) != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x009b_abe0,
            crate::ai::run_009ba550::impact_dispatch(e, crate::word_as(this))
        );
    }
    if d4_below_110(e, this) && no_hits_or_flag_90(e, this) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_c8f0,
            crate::ai::projectile::fn_009bc8f0(e, crate::word_as(this))
        );
    }
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
    {
        return;
    }
    if e.mem.u32(base.wrapping_add(0x150)) == 4 {
        let left = x87_sub(
            x87_m32(e.mem.u32(base.wrapping_add(0x158))),
            x87_m32(time_bits),
        );
        e.mem.set_u32(base.wrapping_add(0x158), x87_store32(left));
        if x87_m32(e.mem.u32(base.wrapping_add(0x158))) <= zero {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009b_c8f0,
                crate::ai::projectile::fn_009bc8f0(e, crate::word_as(this))
            );
        }
    }
    let stuck = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4d00,
        crate::cell_refs::methods::modelloader_get_offset_2(
            e,
            crate::word_as(this),
            crate::word_as(0x80u32)
        )
    )
    .into_ret()
    .bool()
        && e.mem.u32(base.wrapping_add(0x150)) == 4;
    if stuck {
        let hit = first_hit(e, this);
        if hit != 0 {
            let holder = e.mem.u32(hit.wrapping_add(0x1c));
            let object = if holder != 0 {
                let collidable = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(holder))
                )
                .addr();
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5820,
                    crate::forms::file_records::get_av_object_for_collidable(
                        e,
                        crate::word_as(collidable)
                    )
                )
                .into_ret()
                .u32()
            } else {
                0
            };
            let node = node_3d(e, this);
            if object != 0 && node != 0 {
                // The 13-word transform 0062c250 writes: the rotation, then the
                // translation at +0x24 (EBP-0x40 and EBP-0x1c in 9b8203, 9b8231).
                e.with_stack(0x34, |e, matrix| {
                    let rotate = typed_call!(
                        crate::forms::FAMILY,
                        0x0046_1130,
                        crate::forms::unplaced_members::member_68(e, crate::word_as(object))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0062_c250,
                        crate::dispatch::math::compose(
                            e,
                            crate::word_as(rotate),
                            crate::word_as(matrix),
                            crate::word_as(base.wrapping_add(0x94))
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_fa80,
                        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                            e,
                            crate::word_as(node),
                            crate::word_as(matrix)
                        )
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009c_6330,
                        crate::ai::projectile::projectile_set_projectile_orientation(
                            e,
                            crate::word_as(this),
                            crate::word_as(matrix)
                        )
                    );
                    let point = matrix.addr() + 0x24;
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0460,
                        crate::animation::bone::set_translate(
                            e,
                            crate::word_as(node),
                            crate::word_as(point)
                        )
                    );
                    typed_call!(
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
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009b_f470,
                crate::ai::projectile::projectile_sync_3d_with_reference(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
    } else if !(e.mem.u8(base.wrapping_add(0x90)) != 0
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4d00,
            crate::cell_refs::methods::modelloader_get_offset_2(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
        && e.mem.u32(base.wrapping_add(0x150)) != 3)
    {
        update_moving(e, this, time_bits, zero);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_3190,
        crate::ai::projectile::projectile_check_explosion(
            e,
            crate::word_as(this),
            crate::word_as(time_bits)
        )
    );
    let value = typed_call!(
        crate::ai::FAMILY,
        0x0088_5bd0,
        crate::ai::actor_p2_speed::float_d8(e, crate::word_as(this))
    )
    .into_ret()
    .f64();
    let limit = setting_float(e, ARROW_AGE_MAX_SETTING);
    if below(value, limit) && e.mem.u32(base.wrapping_add(0x150)) != 4 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_c8f0,
            crate::ai::projectile::fn_009bc8f0(e, crate::word_as(this))
        );
    }
    if d4_below_110(e, this) && no_hits_or_flag_90(e, this) {
        if node_3d(e, this) != 0 {
            let node = node_3d(e, this);
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(1u32))
            );
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_c8f0,
            crate::ai::projectile::fn_009bc8f0(e, crate::word_as(this))
        );
    }
}

/// The moving part of [`missile_projectile_update_projectile`] (from
/// `009b8298` to `009b87a1`).
fn update_moving(e: &mut Engine, this: Ptr, time_bits: u32, zero: f64) {
    let base = this.addr();
    let movement = typed_call!(
        crate::ai::FAMILY,
        0x0088_5bd0,
        crate::ai::actor_p2_speed::float_d8(e, crate::word_as(this))
    )
    .into_ret()
    .f64();
    let stopped = !(movement > zero);
    let mut far_from_target = false;
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_8b80,
        crate::ai::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
    )
    .addr()
        != 0
    {
        e.with_stack(0xc, |e, point| {
            let target = typed_call!(
                crate::ai::FAMILY,
                0x008d_8b80,
                crate::ai::fields::middle_high_process_get_current_furniture(
                    e,
                    crate::word_as(this)
                )
            )
            .addr();
            let at = typed_call!(
                crate::ai::FAMILY,
                0x009c_5f30,
                crate::ai::projectile::fn_009c5f30(
                    e,
                    crate::word_as(target),
                    crate::word_as(point)
                )
            )
            .addr();
            let (x, y, z) = (e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8));
            typed_call!(
                crate::ai::FAMILY,
                0x009c_6030,
                crate::ai::projectile::projectile_aim_at_point(
                    e,
                    crate::word_as(this),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z)
                )
            );
        });
    }
    if !stopped {
        if typed_call!(
            crate::ai::FAMILY,
            0x008d_8b80,
            crate::ai::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
        )
        .addr()
            != 0
        {
            let position = e.vcall(base, POSITION_SLOT, &args![]).u32();
            let distance = e.with_stack(0x18, |e, locals| {
                let difference = locals.addr();
                let point = difference + 0xc;
                let target = typed_call!(
                    crate::ai::FAMILY,
                    0x008d_8b80,
                    crate::ai::fields::middle_high_process_get_current_furniture(
                        e,
                        crate::word_as(this)
                    )
                )
                .addr();
                let at = typed_call!(
                    crate::ai::FAMILY,
                    0x009c_5f30,
                    crate::ai::projectile::fn_009c5f30(
                        e,
                        crate::word_as(target),
                        crate::word_as(point)
                    )
                )
                .addr();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(at),
                        crate::word_as(difference),
                        crate::word_as(position)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(difference))
                )
                .into_ret()
                .f64()
            });
            if below(distance, setting_float(e, REORIENT_TRACER_MIN_SETTING)) {
                far_from_target = true;
            }
        }
        let flag = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(PROJECTILE_DEBUG_SETTING))
        )
        .into_ret()
        .u32();
        if e.mem.u8(flag) != 0 {
            e.with_stack(0x28, |e, locals| {
                let from = locals.addr();
                let to = from + 0xc;
                let color = from + 0x18;
                let position = e.vcall(base, POSITION_SLOT, &args![]).u32();
                let old = e.mem.bytes(position, 0xc);
                e.mem.write(from, &old);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009b_f300,
                    crate::ai::projectile::fn_009bf300(
                        e,
                        crate::word_as(this),
                        crate::word_as(time_bits)
                    )
                );
                let position = e.vcall(base, POSITION_SLOT, &args![]).u32();
                let new = e.mem.bytes(position, 0xc);
                e.mem.write(to, &new);
                let one = x87_store32(1.0);
                let none = x87_store32(0.0);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(color),
                        crate::word_as(one),
                        crate::word_as(one),
                        crate::word_as(none),
                        crate::word_as(one)
                    )
                );
                let line = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_3890,
                    crate::forms::impact_records::build_segment(
                        e,
                        crate::word_as(from),
                        crate::word_as(color),
                        crate::word_as(to),
                        crate::word_as(color),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .u32();
                let lifetime = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(DEBUG_DURATION_SETTING)
                    )
                )
                .into_ret()
                .u32();
                let lifetime = x87_quiet_bits(e.mem.u32(lifetime));
                let tes = e.global::<u32>(TES_SINGLETON);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8e20,
                    crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                        e,
                        crate::word_as(tes),
                        crate::word_as(line),
                        crate::word_as(lifetime)
                    )
                );
            });
        } else {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009b_f300,
                crate::ai::projectile::fn_009bf300(
                    e,
                    crate::word_as(this),
                    crate::word_as(time_bits)
                )
            );
        }
    }
    let held = typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, base.wrapping_add(0x88))
    ) || {
        let hit = first_hit(e, this);
        e.mem.u8(hit.wrapping_add(0x28)) != 0
    };
    if !held {
        let skip = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4d00,
            crate::cell_refs::methods::modelloader_get_offset_2(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
            && !d4_below_110(e, this);
        if !skip {
            let hit = first_hit(e, this);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5830,
                crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                    e,
                    crate::word_as(this),
                    crate::word_as(hit.wrapping_add(4))
                )
            );
        }
    }
    let reorient = !stopped;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009b_f470,
        crate::ai::projectile::projectile_sync_3d_with_reference(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(far_from_target)),
            crate::word_as(u32::from(reorient))
        )
    );
    if node_3d(e, this) != 0 {
        let node = node_3d(e, this);
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_8bf0,
            crate::culling::update::update_world_transform(e, crate::word_as(node))
        );
    }
    let form = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if !typed_call!(
        crate::ai::FAMILY,
        0x009b_88e0,
        crate::ai::run_009b88e0::flag_800(e, crate::word_as(form))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    e.with_stack(0x6c, |e, locals| {
        let spin = locals.addr();
        let rotate = spin + 0x24;
        let product = spin + 0x48;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spin));
        for (rate, make) in [
            (SPIN_RATE_X, MAKE_X_ROTATION),
            (SPIN_RATE_Y, MAKE_Y_ROTATION),
            (SPIN_RATE_Z, MAKE_Z_ROTATION),
        ] {
            let form = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let value = crate::call_one_of!(e, rate, (form); (crate::ai::FAMILY, 0x0081_2870, crate::ai::fields::low_process_get_essential_down_timer), (crate::ai::FAMILY, 0x009b_88a0, crate::ai::fields::low_process_get_death_time), (crate::ai::FAMILY, 0x009b_88c0, crate::ai::fields::low_process_get_tracked_damage)).f64();
            if value > zero {
                let form = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                let value = crate::call_one_of!(e, rate, (form); (crate::ai::FAMILY, 0x0081_2870, crate::ai::fields::low_process_get_essential_down_timer), (crate::ai::FAMILY, 0x009b_88a0, crate::ai::fields::low_process_get_death_time), (crate::ai::FAMILY, 0x009b_88c0, crate::ai::fields::low_process_get_tracked_damage)).f64();
                let angle = x87_add(
                    x87_mul(value, x87_m32(time_bits)),
                    x87_m32(e.mem.u32(base.wrapping_add(0x15c))),
                );
                e.mem.set_u32(base.wrapping_add(0x15c), x87_store32(angle));
                let angle = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x15c)));
                crate::call_one_of!(e, make, (spin, angle); (crate::cell_refs::FAMILY, 0x0043_f850, crate::cell_refs::model_requests::ni_matrix3_make_y_rotation), (crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90), (crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation));
                break;
            }
        }
        if node_3d(e, this) != 0 {
            let node = node_3d(e, this);
            let current = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let words = e.mem.bytes(current, 0x24);
            e.mem.write(rotate, &words);
            let result = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_f8d0,
                crate::dispatch::math::multiply(
                    e,
                    crate::word_as(rotate),
                    crate::word_as(product),
                    crate::word_as(spin)
                )
            )
            .addr();
            let words = e.mem.bytes(result, 0x24);
            e.mem.write(rotate, &words);
            let node = node_3d(e, this);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(rotate)
                )
            );
        } else {
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            e.call(PRINT, &args![0xbu32, GET_3D_FAILED_FORMAT, name]);
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x009b_8030,
        missile_projectile_update_projectile(Ptr, f32)
    )]
}
