use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `MagicProjectile::MagicProjectile` (engine map, `0081dd00`, `thiscall`,
/// ten words) and `MobileObject::InitHavok` (`00930c70`, `thiscall`).
const MAGIC_PROJECTILE_CONSTRUCT: u32 = 0x0081_dd00;
const INIT_HAVOK: u32 = 0x0093_0c70;
/// `MagicSprayProjectile`'s two vtables (`0107b8c4` at +0, `0107b8b8` at
/// +0x18).
const MAGIC_SPRAY_PROJECTILE_VTABLE: u32 = 0x0107_b8c4;
const MAGIC_SPRAY_PROJECTILE_VTABLE_18: u32 = 0x0107_b8b8;

// Typed from 00822920
/// `MagicSprayProjectile::MagicSprayProjectile` (engine map; `thiscall`,
/// `RET 0x28`: caster, magic item, dominant effect, effect setting, the
/// position and the rotation as three words each): the `MagicProjectile`
/// base with the same words, both vtables, then
/// `MobileObject::InitHavok`. Returns `this`.
#[allow(clippy::too_many_arguments)]
pub fn magic_spray_projectile_magic_spray_projectile(
    e: &mut Engine,
    this: Ptr,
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
) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0081_dd00,
        crate::magic::magicprojectile::magic_projectile_magic_projectile(
            e,
            crate::word_as(base),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(dominant_effect),
            crate::word_as(setting),
            crate::word_as(position_x),
            crate::word_as(position_y),
            crate::word_as(position_z),
            crate::word_as(rotation_x),
            crate::word_as(rotation_y),
            crate::word_as(rotation_z)
        )
    );
    e.mem.set_u32(base, MAGIC_SPRAY_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_SPRAY_PROJECTILE_VTABLE_18);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_0c70,
        crate::ai::mobile_object_updates::mobile_object_init_havok(e, crate::word_as(base))
    );
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_2920, magic_spray_projectile_magic_spray_projectile(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
    ]
}
