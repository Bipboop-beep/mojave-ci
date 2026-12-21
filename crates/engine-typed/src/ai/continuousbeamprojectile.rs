use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The player character pointer.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `00874480` (thiscall): the projectile's shooter.
const GET_SHOOTER: u32 = 0x0087_4480;
/// `009bc8f0` (thiscall): ends the projectile.
const KILL: u32 = 0x009b_c8f0;
/// `00979260` (thiscall, ST0) and `00644660` (thiscall, ST0): two
/// `float`s of the projectile handed to its +0x150 object.
const PROJECTILE_VALUE_00979260: u32 = 0x0097_9260;
const PROJECTILE_VALUE_00644660: u32 = 0x0064_4660;
/// `005bfbd0` (thiscall(`float`)) and `0051b840` (thiscall(`float`)) on the
/// projectile's +0x150 object.
const SET_VALUE_005BFBD0: u32 = 0x005b_fbd0;
const SET_VALUE_0051B840: u32 = 0x0051_b840;
/// `00444d00` (thiscall(mask), bool): whether a projectile flag is set.
const HAS_FLAG: u32 = 0x0044_4d00;
/// `0.01` (`double`).
const MIN_LIFE: u32 = 0x0103_1148;
/// `pi / 180` (`double`, the `float` widened).
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// `2 pi` (`float`).
const TWO_PI: u32 = 0x0101_ff50;
/// The `float` y of the iron-sights offset (`-15.0`).
const IRON_SIGHTS_Y: u32 = 0x0105_3114;
/// The `float` `10000.0` handed to `009795c0`.
const BEAM_LENGTH: u32 = 0x0102_2958;
/// The setting whose `float` stands in for the shooter's spread value
/// without a shooter.
const SPREAD_SETTING: u32 = 0x011c_e23c;
/// `UpdateProjectile`'s function-local `static NiPoint3` (the iron-sights
/// offset) and the guard word whose bit 0 says it has been built.
const IRON_SIGHTS_OFFSET: u32 = 0x011f_1db0;
const IRON_SIGHTS_OFFSET_BUILT: u32 = 0x011f_1dbc;
/// `RandomFloat` (`00476b70`, cdecl(min, max), ST0).
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// `00476c90` (thiscall): the projectile's weapon data.
const WEAPON_DATA: u32 = 0x0047_6c90;
/// `00461130` (thiscall): an object's transform (the matrix at its
/// start).
const TRANSFORM: u32 = 0x0046_1130;
/// `008b0dd0` (thiscall(which), ST0): one of the shooter's spread values.
const SHOOTER_SPREAD: u32 = 0x008b_0dd0;
/// `TESObjectREFR::SetLocationOnReference` (`00575830`, thiscall(point)).
const SET_LOCATION: u32 = 0x0057_5830;

// Typed from 009ab390
/// The beam's per-frame update (thiscall(`time`, a `float`), `RET 4`; no
/// Xbox PDB name). Nothing when `00440d80` answers true. Otherwise:
/// `Projectile::CheckExplosion(time)`; the shooter (`00874480`) counts
/// only when its virtual +0x100 answers true, and its node is its virtual
/// +0x20C (any shooter); a projectile with flag 0x20 whose `00644660` is
/// below 0.01 is ended (`009bc8f0`).
///
/// With a shooter, the beam is aimed: from the player's +0xD30 point
/// (`009ab970`) toward this one (+0x30: `00439ef0`, `004a0c10`, z angle
/// `004b13c0`, x angle the negated `004b5530` of the offset's z) for the
/// player, from the node's transform (`NiMatrix3::ToEulerAnglesZXY`) for
/// others, after the shooter's own look angles (`00931d70`, virtual
/// +0x2BC(0)). Unless the use-weapon package data (`009344a0`,
/// `006758f0`, `00424940`) or, without a package, flag 0x1000 says so, a
/// random spread is added: the cone (degrees, `00524b80` + `00524be0` x the
/// shooter's `008b0dd0(1)` or the setting at `011ce23c`, the mod flag from
/// the process's virtual +0x148 and `004bda70(3)`) plus the process's
/// virtual +0x42C, a random radius in it and a random direction in `2 pi`
/// (`RandomFloat`, `004e44b0`, `004e4470`). The angles go to
/// `005757d0` (z), `00575770` (x) and `005757a0` (y = 0).
///
/// With a node and virtual +0x1D0, the beam starts at the node's point
/// (`0045bb80`) or, for the player in iron sights with `00524c90`'s node,
/// at that node's transform applied to the static offset (0, -15, 0)
/// (`00524c40`). Then `Projectile::Sync3DWithReference(1, 0)`,
/// `009795c0(10000.0)`, virtual +0x328 and +0x30C, and the +0x150 object
/// gets `00644660` (`0051b840`) and `00979260` (`005bfbd0`).
pub fn fn_009ab390(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    // The function's frame: locals at `ebp - x` as the exe keeps them.
    e.with_stack(0xb0, |e, frame| {
        let ebp = frame.addr() + 0xb0;
        let angle_x = ebp - 0x20;
        let angle_z = ebp - 0x1c;

        e.call(0x009c_3190, &args![this, x87_quiet_bits(time.to_bits())]);
        let candidate = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let shooter = if e.vcall(candidate, 0x100, &args![]).bool() {
            typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        let node = if typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
        {
            let owner = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            e.vcall(owner, 0x20c, &args![]).u32()
        } else {
            0
        };
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4d00,
            crate::cell_refs::methods::modelloader_get_offset_2(
                e,
                crate::word_as(this),
                crate::word_as(0x20u32)
            )
        )
        .into_ret()
        .bool()
        {
            let life = typed_call!(
                crate::forms::FAMILY,
                0x0064_4660,
                crate::forms::fields::combatformulas_read_f32_at_e0(e, crate::word_as(this))
            )
            .into_ret()
            .f64();
            // `FCOMP`/`TEST AH,5`/`JP`: only an ordered "below" ends it.
            if life < e.global::<f64>(MIN_LIFE) {
                e.call(KILL, &args![this]);
            }
        }
        if shooter != 0 {
            let looking = typed_call!(
                crate::ai::FAMILY,
                0x0093_1d70,
                crate::ai::movement::looking(e, crate::word_as(shooter))
            )
            .into_ret()
            .f64();
            e.mem.set_u32(angle_x, x87_store32(looking));
            let heading = e.vcall(shooter, 0x2bc, &args![0u32]).f64();
            e.mem.set_u32(angle_z, x87_store32(heading));
            if shooter == e.global::<u32>(PLAYER_POINTER) {
                let offset = ebp - 0x2c;
                let player = e.global::<u32>(PLAYER_POINTER);
                let point = e
                    .inline_helper()
                    .call(0x009a_b970, &args![player, ebp - 0x74])
                    .ptr::<()>();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(point),
                        crate::word_as(offset),
                        crate::word_as(base + 0x30)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, crate::word_as(offset))
                );
                let z = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_13c0,
                    crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(offset))
                )
                .into_ret()
                .f64();
                e.mem.set_u32(angle_z, x87_store32(z));
                let height = x87_quiet_bits(e.mem.u32(offset + 8));
                let pitch = typed_call!(
                    crate::scene::FAMILY,
                    0x004b_5530,
                    crate::scene::unplaced_a_004::asinf_inner(e, crate::word_as(height))
                )
                .into_ret()
                .f64();
                // `FCHS`: the sign bit flips, a NaN's included.
                e.mem.set_u32(angle_x, x87_store32(-pitch));
            } else {
                let matrix = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_9400,
                    crate::nimain::matrix3::to_euler_angles_zxy(
                        e,
                        crate::word_as(matrix),
                        crate::word_as(angle_z),
                        crate::word_as(angle_x),
                        crate::word_as(ebp - 0x30)
                    )
                );
            }
            let mut skip_spread = false;
            let package = if shooter != 0 {
                typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0093_44a0,
                    crate::ai_queries::queries::current_package(e, crate::word_as(shooter))
                )
                .into_ret()
                .u32()
            } else {
                0
            };
            if package != 0 {
                let data = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_58f0,
                    crate::forms::package::use_weapon_data_held(e, crate::word_as(package))
                )
                .into_ret()
                .u32();
                if data != 0 {
                    skip_spread = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_4940,
                        crate::extra_data::classes::byte_at_c(e, crate::word_as(data))
                    )
                    .into_ret()
                    .bool();
                }
            } else {
                skip_spread = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_4d00,
                    crate::cell_refs::methods::modelloader_get_offset_2(
                        e,
                        crate::word_as(this),
                        crate::word_as(0x1000u32)
                    )
                )
                .into_ret()
                .bool();
            }
            if !skip_spread {
                spread(e, this, shooter, angle_x, angle_z, ebp);
            }
            let z = x87_quiet_bits(e.mem.u32(angle_z));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_57d0,
                crate::cell_refs::components::z_angle(e, crate::word_as(this), crate::word_as(z))
            );
            let x = x87_quiet_bits(e.mem.u32(angle_x));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5770,
                crate::cell_refs::methods::x_angle(e, crate::word_as(this), crate::word_as(x))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_57a0,
                crate::cell_refs::methods::tes_object_refr_set_angle_on_reference_y(
                    e,
                    crate::word_as(this),
                    crate::word_as(x87_store32(0.0))
                )
            );
        }
        let started = e.vcall(base, 0x1d0, &args![]).u32();
        if node != 0 && started != 0 {
            let mut iron_sights = false;
            let data = typed_call!(
                crate::scene::FAMILY,
                0x0047_6c90,
                crate::scene::frame::word_at_f8(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d010,
                crate::cell_refs::fields::bipedanim_test_bit_2_at_100(e, crate::word_as(data))
            )
            .into_ret()
            .bool()
                && typed_call!(
                    crate::ai::FAMILY,
                    0x008b_bc10,
                    crate::ai::actor_p6::iron_sights(e, crate::word_as(shooter))
                )
                .into_ret()
                .bool()
                && shooter == e.global::<u32>(PLAYER_POINTER)
            {
                iron_sights = true;
            }
            let sight_node = typed_call!(
                crate::forms::FAMILY,
                0x0052_4c90,
                crate::forms::methods::tesobjectweap_read_global(e)
            )
            .into_ret()
            .u32();
            if iron_sights && sight_node != 0 {
                let guard = e.global::<u32>(IRON_SIGHTS_OFFSET_BUILT);
                if guard & 1 == 0 {
                    e.set_global(IRON_SIGHTS_OFFSET_BUILT, guard | 1);
                    let y = x87_quiet_bits(e.global::<u32>(IRON_SIGHTS_Y));
                    let zero = x87_store32(0.0);
                    typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, IRON_SIGHTS_OFFSET, zero, y, zero)
                    );
                }
                let transform = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(sight_node))
                )
                .into_ret()
                .u32();
                let point = typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4c40,
                    crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                        e,
                        crate::word_as(transform),
                        crate::word_as(ebp - 0x80),
                        crate::word_as(IRON_SIGHTS_OFFSET)
                    )
                )
                .addr();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5830,
                    crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                        e,
                        crate::word_as(this),
                        crate::word_as(point)
                    )
                );
            } else {
                let point = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(node))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5830,
                    crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                        e,
                        crate::word_as(this),
                        crate::word_as(point)
                    )
                );
            }
        }
        e.call(0x009b_f470, &args![this, 1u32, 0u32]);
        let length = x87_quiet_bits(e.global::<u32>(BEAM_LENGTH));
        typed_call!(
            crate::ai::FAMILY,
            0x0097_95c0,
            crate::ai::methods::set_offset(e, crate::word_as(this), crate::word_as(length))
        );
        e.vcall(base, 0x328, &args![]);
        e.vcall(base, 0x30c, &args![]);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x150)) != 0 {
            let value = x87_store32(
                typed_call!(
                    crate::forms::FAMILY,
                    0x0064_4660,
                    crate::forms::fields::combatformulas_read_f32_at_e0(e, crate::word_as(this))
                )
                .into_ret()
                .f64(),
            );
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x150));
            typed_call!(
                crate::forms::FAMILY,
                0x0051_b840,
                crate::forms::fallout_shared::set_float_6c(
                    e,
                    crate::word_as(object),
                    crate::word_as(value)
                )
            );
            let value = x87_store32(
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_9260,
                    crate::ai::fields::read_f32_at_d4(e, crate::word_as(this))
                )
                .into_ret()
                .f64(),
            );
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x150));
            typed_call!(
                crate::scripts::FAMILY,
                0x005b_fbd0,
                crate::scripts::fields::tesscriptfunctions_write_f32_at_60(
                    e,
                    crate::word_as(object),
                    crate::word_as(value)
                )
            );
        }
    });
}

/// The random spread of [`fn_009ab390`], on its frame (`ebp`): adds a
/// random offset inside the shooter's cone to the two angles.
fn spread(e: &mut Engine, this: Ptr, shooter: u32, angle_x: u32, angle_z: u32, ebp: u32) {
    let process = if shooter != 0 {
        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shooter))
    } else {
        0
    };
    let item = if process != 0 {
        e.vcall(process, 0x148, &args![]).u32()
    } else {
        0
    };
    let skill = if shooter != 0 {
        x87_store32(
            typed_call!(
                crate::ai::FAMILY,
                0x008b_0dd0,
                crate::ai::actor_reactions::gun_skill(
                    e,
                    crate::word_as(shooter),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .f64(),
        )
    } else {
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SPREAD_SETTING))
        )
        .into_ret()
        .u32();
        x87_quiet_bits(e.mem.u32(setting))
    };
    let skill = x87_quiet_bits(skill);
    e.mem.set_u32(ebp - 0x4c, skill);
    let mut modded = 0u32;
    if shooter != 0
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shooter)) != 0
        && item != 0
        && e.call(0x004b_da70, &args![item, 3u32]).bool()
    {
        modded = 1;
    }
    let data = typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let minimum = typed_call!(
        crate::forms::FAMILY,
        0x0052_4b80,
        crate::forms::component_queries::tesobjectweap_query_data(
            e,
            crate::word_as(data),
            crate::word_as(modded)
        )
    )
    .into_ret()
    .f64();
    let data = typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let scaled = typed_call!(
        crate::forms::FAMILY,
        0x0052_4be0,
        crate::forms::component_queries::tesobjectweap_query_data_2(
            e,
            crate::word_as(data),
            crate::word_as(modded)
        )
    )
    .into_ret()
    .f64();
    let cone = x87_mul(scaled, x87_m32(skill));
    let cone = x87_add(cone, minimum);
    let cone = x87_mul(cone, e.global::<f64>(DEGREES_TO_RADIANS));
    let mut cone = x87_store32(cone);
    let unused = x87_store32(
        typed_call!(
            crate::ai::FAMILY,
            0x008b_0dd0,
            crate::ai::actor_reactions::gun_skill(e, crate::word_as(shooter), crate::word_as(2u32))
        )
        .into_ret()
        .f64(),
    );
    e.mem.set_u32(ebp - 0x44, unused);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shooter));
    let extra = x87_store32(e.vcall(process, 0x42c, &args![]).f64());
    cone = x87_store32(x87_add(x87_load32(cone), x87_m32(extra)));
    let zero = x87_store32(0.0);
    let radius = typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(
            e,
            crate::word_as(zero),
            crate::word_as(x87_quiet_bits(cone))
        )
    )
    .into_ret()
    .f64();
    let radius = x87_store32(radius);
    let two_pi = x87_quiet_bits(e.global::<u32>(TWO_PI));
    let direction = x87_store32(
        typed_call!(
            crate::forms::FAMILY,
            0x0047_6b70,
            crate::forms::operations::random_float(e, crate::word_as(zero), crate::word_as(two_pi))
        )
        .into_ret()
        .f64(),
    );
    let direction = x87_quiet_bits(direction);
    let cosine = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_44b0,
        crate::cell_refs::operations::teswater_query_3(e, crate::word_as(direction))
    )
    .into_ret()
    .f64();
    let x = x87_add(
        x87_mul(cosine, x87_m32(radius)),
        x87_m32(e.mem.u32(angle_x)),
    );
    e.mem.set_u32(angle_x, x87_store32(x));
    let sine = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4470,
        crate::cell_refs::operations::teswater_query_2(e, crate::word_as(direction))
    )
    .into_ret()
    .f64();
    let z = x87_add(x87_mul(sine, x87_m32(radius)), x87_m32(e.mem.u32(angle_z)));
    e.mem.set_u32(angle_z, x87_store32(z));
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009a_b390, fn_009ab390(Ptr, f32))]
}
