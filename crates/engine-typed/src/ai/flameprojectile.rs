use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `0.3` (`double`, the `float` widened): the age after which the flame's
/// particle add-on nodes go.
const ADDON_AGE: u32 = 0x0102_90d0;
/// `1.0` (`double`): the age after which the flame may end.
const END_AGE: u32 = 0x0101_2070;
/// `00874480` (thiscall): the projectile's shooter.
const GET_SHOOTER: u32 = 0x0087_4480;
/// `00461130` (thiscall): a node's transform (the matrix at its start).
const TRANSFORM: u32 = 0x0046_1130;
/// `NiMatrix3::operator*` (`0043f8d0`, thiscall(out, other)).
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// `0045bb80` (thiscall): a node's world point.
const NODE_POINT: u32 = 0x0045_bb80;
/// `00450f90` (thiscall(byte) on the projectile's 3D).
const SET_3D_BYTE: u32 = 0x0045_0f90;

// Typed from 009b34c0
/// `FlameProjectile::UpdateProjectile` (Xbox PDB; thiscall(`time`, a
/// `float`), `RET 4`). Nothing when `00440d80` answers true. With the
/// shooter's node (virtual +0x20C) and the projectile's 3D (virtual
/// +0x1D0): the 3D gets `rotation (+0x94) * node transform` (`0043fa80`),
/// the projectile's orientation the same product
/// (`Projectile::SetProjectileOrientation`), the 3D and the reference the
/// node's point (`00440460`, `SetLocationOnReference`). While the age
/// (+0x150) is exactly 0: virtual +0x328 and `CheckExplosion(time)`, then
/// the 3D's virtual +0xC gets its particle add-on nodes
/// (`AddMasterParticleAddonNodes`) and `00450f90(0)`; past 0.3 instead
/// `00450f90(1)` and `RemoveMasterParticleAddonNodes`. The age grows by
/// `time`; past 1.0 the flame ends (`009bc8f0`) when `008256d0` on +0x88
/// answers true or the byte at +0x90 is set.
pub fn flame_projectile_update_projectile(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    e.with_stack(0x64, |e, frame| {
        let ebp = frame.addr() + 0x64;
        let node = if typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
        {
            let shooter = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            e.vcall(shooter, 0x20c, &args![]).u32()
        } else {
            0
        };
        let flame = e.vcall(base, 0x1d0, &args![]).u32();
        if node != 0 && flame != 0 {
            let transform = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let product = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_f8d0,
                crate::dispatch::math::multiply(
                    e,
                    crate::word_as(base + 0x94),
                    crate::word_as(ebp - 0x2c),
                    crate::word_as(transform)
                )
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(flame),
                    crate::word_as(product)
                )
            );
            let transform = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let product = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_f8d0,
                crate::dispatch::math::multiply(
                    e,
                    crate::word_as(base + 0x94),
                    crate::word_as(ebp - 0x50),
                    crate::word_as(transform)
                )
            )
            .addr();
            typed_call!(
                crate::ai::FAMILY,
                0x009c_6330,
                crate::ai::projectile::projectile_set_projectile_orientation(
                    e,
                    crate::word_as(this),
                    crate::word_as(product)
                )
            );
            let point = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(flame),
                    crate::word_as(point)
                )
            );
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
        // `FCOMP` with the `double` 0, `TEST AH,0x44`/`JP`: only an equal
        // (ordered) age passes.
        let zero = e.global::<f64>(ZERO);
        if x87_m32(e.mem.u32(base + 0x150)) == zero {
            e.vcall(base, 0x328, &args![]);
            e.call(0x009c_3190, &args![this, x87_quiet_bits(time.to_bits())]);
        }
        if x87_m32(e.mem.u32(base + 0x150)) == zero {
            let flame = e.vcall(base, 0x1d0, &args![]).u32();
            let nodes = e.vcall(flame, 0xc, &args![]).u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_8060,
                crate::cell_refs::scene_effects::tes_object_refr_add_master_particle_addon_nodes(
                    e,
                    crate::word_as(nodes)
                )
            );
            let flame = e.vcall(base, 0x1d0, &args![]).u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(flame), crate::word_as(0u32))
            );
        } else if x87_m32(e.mem.u32(base + 0x150)) > e.global::<f64>(ADDON_AGE) {
            // `TEST AH,0x41`/`JNZ`: only an ordered "above" passes.
            let flame = e.vcall(base, 0x1d0, &args![]).u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(e, crate::word_as(flame), crate::word_as(1u32))
            );
            let flame = e.vcall(base, 0x1d0, &args![]).u32();
            let nodes = e.vcall(flame, 0xc, &args![]).u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_8170,
                crate::cell_refs::scene_effects::tes_object_refr_remove_master_particle_addon_nodes(
                    e,
                    crate::word_as(nodes)
                )
            );
        }
        let age = x87_add(x87_load32(e.mem.u32(base + 0x150)), x87_m32(time.to_bits()));
        e.mem.set_u32(base + 0x150, x87_store32(age));
        if x87_load32(e.mem.u32(base + 0x150)) > e.global::<f64>(END_AGE)
            && (typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, base + 0x88)
            ) || e.mem.u8(base + 0x90) != 0)
        {
            e.call(0x009b_c8f0, &args![this]);
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x009b_34c0,
        flame_projectile_update_projectile(Ptr, f32)
    )]
}
