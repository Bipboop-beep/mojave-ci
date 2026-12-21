use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MagicShaderHitEffect` (Xbox PDB), 0x6c bytes; the PC constructor (`0081f350`) and
    /// destructor (`0081f770`) use the PDB's offsets.
    pub struct MagicShaderHitEffect: 0x6c {
        /// `MagicHitEffect::pTarget` (Xbox PDB): `TESObjectREFR *`.
        0x1c pTarget: u32,
        /// `MagicHitEffect::fAge` (Xbox PDB).
        0x20 fAge: u32,
        /// `MagicHitEffect::bFinished` (Xbox PDB).
        0x24 bFinished: u8,
        /// `bWeaponEnchantment` (Xbox PDB).
        0x28 bWeaponEnchantment: u8,
        /// `pWornObject` (Xbox PDB).
        0x2c pWornObject: u32,
        /// `pEffectData` (Xbox PDB): `TESEffectShader *`.
        0x30 pEffectData: u32,
        /// `fAlphaTimer` (Xbox PDB).
        0x34 fAlphaTimer: u32,
        /// `spParticleNode` (Xbox PDB): `NiPointer<NiNode>`, after the
        /// `ParticlePropertyArray` at +0x38.
        0x48 spParticleNode: u32,
        /// `b3rdPerson` (Xbox PDB).
        0x4c b3rdPerson: u8,
        /// `fAddonAlpha` (Xbox PDB), after the `AddOnObjects` array at +0x50.
        0x60 fAddonAlpha: u32,
        /// `fAddonScale` (Xbox PDB).
        0x64 fAddonScale: u32,
        /// `spTexEffectData` (Xbox PDB).
        0x68 spTexEffectData: u32,
    }
}

/// The member offsets of the two arrays (`BSSimpleArray<NiPointer<..>, 1024>`, 0x10 bytes)
/// and the two `NiPointer`s.
const PARTICLE_PROPERTY_ARRAY: u32 = 0x38;
const ADD_ON_OBJECTS: u32 = 0x50;
const PARTICLE_NODE: u32 = 0x48;
const TEX_EFFECT_DATA: u32 = 0x68;

/// The vtables: `MagicShaderHitEffect`'s (`0107b70c`) and the three arrays' (`0107b824`,
/// `0107b838`, `0107b84c`; their RTTI names `BSSimpleArray<NiPointer<ParticleShader..>>`,
/// `BSSimpleArray<NiPointer<NiAVObject>>` and `BSSimpleArray<char *, 1024>`).
const MAGIC_SHADER_HIT_EFFECT_VTABLE: u32 = 0x0107_b70c;

/// The player (`011dea3c`), the object at `011dea10` (`TES`), the model loader (`011c3b3c`).
const PLAYER: u32 = 0x011d_ea3c;
const MODEL_LOADER_011C3B3C: u32 = 0x011c_3b3c;
/// The `double` 0.0 at `01012060` that `fn_00820c10` compares the bound radius with.
const ZERO_01012060: u32 = 0x0101_2060;
const RTTI_01183108: u32 = 0x0118_3108;

/// The add-on models of the effect shader (the word at `+0x10c` of `pEffectData`, its list
/// at `+0x1c`): until the walk ends or a node is empty (`008256d0`), `model` is called with
/// the model loader and the node's item's name (its first word's `+4`), then the next node
/// (`+4`).
fn walk_addon_models(e: &mut Engine, shader: u32, mut model: impl FnMut(&mut Engine, u32, u32)) {
    if shader == 0
        || typed_call!(
            crate::ai::FAMILY,
            0x005a_29b0,
            crate::ai::fields::middle_high_process_get_last_idle_played(e, crate::word_as(shader))
        )
        .addr()
            == 0
    {
        return;
    }
    let source = typed_call!(
        crate::ai::FAMILY,
        0x005a_29b0,
        crate::ai::fields::middle_high_process_get_last_idle_played(e, crate::word_as(shader))
    )
    .addr();
    let mut node = typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(source))
    )
    .into_ret()
    .u32();
    while node != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            break;
        }
        let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let name = e.mem.u32(e.mem.u32(entry).wrapping_add(4));
        let loader = e.mem.u32(MODEL_LOADER_011C3B3C);
        model(e, loader, name);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// `ModelLoader::LoadFile` on the model loader with a model name and the words 0, 1, 0, 0, 0
/// (the order the six stack words take).
fn load_model(e: &mut Engine, loader: u32, name: u32) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(name),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}
const PARTICLE_STEP_00BA52D0: u32 = 0x00ba_52d0;
const NODE_ARGUMENT_011A9448: u32 = 0x011a_9448;
const ALPHA_LIMIT_0106D508: u32 = 0x0106_d508;
const LOWER_ALPHA_0106682C: u32 = 0x0106_682c;
const ADDON_SCALE_01013EA4: u32 = 0x0101_3ea4;
const HIT_EFFECT_UPDATE: u32 = 0x0081_b860;
/// The largest finite `float` (`01016970`) the second constructor stores for
/// a negative lifetime.
const LONGEST_LIFETIME: u32 = 0x0101_6970;
/// `0080d0d0` (no arguments): the effect shader the alpha code skips.
const SKIPPED_SHADER_0080D0D0: u32 = 0x0080_d0d0;
const NODE_TEST_ARGUMENT_011F9140: u32 = 0x011f_9140;
const SHADER_TEXTURE_UPDATE_00507E30: u32 = 0x0050_7e30;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const NODE_LOOKUP_ARGUMENT_011F4428: u32 = 0x011f_4428;
/// The save/load game object (`011de45c`), its version (`008df040`), write
/// and read (`008579b0`, `008579e0`) and `TESSaveLoadGame::SaveNumericID` /
/// `LoadNumericID` (`00857a10`, `00857aa0`).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const TYPE_TES_FORM: u32 = 0x0118_3028;

/// Stores `value` at `address` as a `float` (`FSTP`).
fn store_float(e: &mut Engine, address: u32, value: f64) {
    e.mem.set_u32(address, x87_store32(value));
}

/// The item `index` of the array at `this + array` held through its
/// `NiPointer` (`006a7ad0`, `00559450`).
fn array_item(e: &mut Engine, this: u32, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(
            e,
            crate::word_as(this.wrapping_add(array)),
            crate::word_as(index)
        )
    )
    .into_ret()
    .u32();
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// The count of the array at `this + array` (`0044ddc0`).
fn array_count(e: &mut Engine, this: u32, array: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.wrapping_add(array))
    )
}

/// The object held by the `NiPointer` at `this + offset` (`00559450`).
fn held(e: &mut Engine, this: u32, offset: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.wrapping_add(offset))
    )
}

// Typed from 0081f580
/// The second `MagicShaderHitEffect` constructor (`thiscall`, `RET 0xC`: the
/// target, the effect shader, the lifetime): as `0081f350` but with the
/// shader given (`pEffectData`), `MagicHitEffect`'s constructor with the
/// target and 0, and the lifetime stored (a negative one becomes the
/// largest `float`, `01016970`). Returns `this`.
pub fn fn_0081f580(
    e: &mut Engine,
    this: Ptr<MagicShaderHitEffect>,
    target: u32,
    shader: u32,
    lifetime: f32,
) -> Ptr<MagicShaderHitEffect> {
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0081_b700,
        crate::magic::methods::magic_hit_effect_constructor(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(base, MAGIC_SHADER_HIT_EFFECT_VTABLE);
    typed_call!(
        crate::magic::FAMILY,
        0x0082_2530,
        crate::magic::lifecycle::magicshaderhiteffect_construct(
            e,
            crate::word_as(Ptr::<()>::new(base.wrapping_add(PARTICLE_PROPERTY_ARRAY)))
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(PARTICLE_NODE)),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0082_2580,
        crate::magic::lifecycle::magicshaderhiteffect_construct_2(
            e,
            crate::word_as(Ptr::<()>::new(base.wrapping_add(ADD_ON_OBJECTS)))
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(TEX_EFFECT_DATA)),
            crate::word_as(0u32)
        )
    );
    e.set(this, MagicShaderHitEffect::pEffectData, shader);
    e.set(this, MagicShaderHitEffect::fAlphaTimer, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(TEX_EFFECT_DATA)),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(PARTICLE_NODE)),
            crate::word_as(0u32)
        )
    );
    e.set(this, MagicShaderHitEffect::bWeaponEnchantment, 0);
    e.set(this, MagicShaderHitEffect::pWornObject, 0);
    e.set(this, MagicShaderHitEffect::fAddonAlpha, 1.0f32.to_bits());
    e.set(this, MagicShaderHitEffect::fAddonScale, 1.0f32.to_bits());
    let player = e.mem.u32(PLAYER);
    if e.get(this, MagicShaderHitEffect::pTarget) == player {
        let has_node = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(0u32))
        )
        .into_ret()
        .u32()
            != 0;
        let third_person = has_node && {
            let player = e.mem.u32(PLAYER);
            let node = typed_call!(
                crate::ai::FAMILY,
                0x0095_0bb0,
                crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(0u32))
            )
            .into_ret()
            .u32();
            !typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
            )
            .into_ret()
            .bool()
        };
        e.set(
            this,
            MagicShaderHitEffect::b3rdPerson,
            u8::from(third_person),
        );
    } else {
        e.set(this, MagicShaderHitEffect::b3rdPerson, 0);
    }
    // FCOMP with 0.0, TEST AH,5, JP: the largest float only below 0.0.
    let stored = if x87_load32(lifetime.to_bits()) < e.global::<f64>(ZERO_01012060) {
        x87_quiet_bits(e.global::<u32>(LONGEST_LIFETIME))
    } else {
        x87_quiet_bits(lifetime.to_bits())
    };
    e.mem.set_u32(base.wrapping_add(8), stored);
    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
    walk_addon_models(e, shader, |e, loader, name| {
        load_model(e, loader, name);
    });
    this
}

// Typed from 00820f30
/// `MagicShaderHitEffect::Update` (engine map; `thiscall`, `RET 4`: the
/// elapsed seconds; answers a byte). When `MagicHitEffect::Update` answers
/// false or the target has no 3D, slot +0xC8 runs and the answer is false.
/// Otherwise `fAlphaTimer` advances, slot +0xCC runs, and an alpha scale is
/// found (1.0; for an actor target whose shader is not `0080d0d0`'s: the
/// target's alpha above 0.99 is lowered once a texture effect has its +0x6C
/// object, and the scale is the 3D's `006d2c40` value or the target's slot
/// +0x420, divided by the target's alpha when that is above 0). With
/// particle properties and a particle node, the particles are stepped
/// (`00507da0` with their total rate, then each property's share,
/// `00821600`, `00821620`, `UpdateParticles`); with add-ons the add-on
/// alpha and scale fade (`0040ebd0`, `00404010`) and are applied
/// (`RecursiveSetPropertyFadeAlpha`, `00440490`). With a texture effect it
/// is updated (`00507e30`) and its +0x18 and +0x28 scaled. Any particle
/// still alive, positive fade or texture alpha keeps the effect; a finished
/// effect with nothing left releases an actor target's process (slot
/// +0x580 with 1, 1, 0), runs slot +0xC8 and answers false.
pub fn magic_shader_hit_effect_update(
    e: &mut Engine,
    this: Ptr<MagicShaderHitEffect>,
    seconds: f32,
) -> u8 {
    let base = this.addr();
    let seconds = seconds.to_bits();
    let target = e.get(this, MagicShaderHitEffect::pTarget);
    let alive = e
        .call(HIT_EFFECT_UPDATE, &args![base, x87_quiet_bits(seconds)])
        .bool()
        && target != 0
        && e.vcall(target, 0x1d0, &[]).u32() != 0;
    if !alive {
        e.vcall(base, 0xc8, &[]);
        return 0;
    }
    let timer = x87_add(
        x87_load32(e.get(this, MagicShaderHitEffect::fAlphaTimer)),
        x87_m32(seconds),
    );
    e.set(this, MagicShaderHitEffect::fAlphaTimer, x87_store32(timer));
    let mut done = e.get(this, MagicShaderHitEffect::bFinished);
    e.vcall(base, 0xcc, &[]);
    let mut scale = 1.0f32.to_bits();
    let zero = e.global::<f64>(ZERO_01012060);
    let target = e.get(this, MagicShaderHitEffect::pTarget);
    if e.vcall(target, 0x100, &[]).bool()
        && e.get(this, MagicShaderHitEffect::pEffectData)
            != engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0080_d0d0,
                crate::magic::hit_effects::shader_word(e)
            )
    {
        if held(e, base, TEX_EFFECT_DATA) != 0 {
            let texture = held(e, base, TEX_EFFECT_DATA);
            let lowered = held(e, texture, 0x6c) != 0
                && {
                    let target = e.get(this, MagicShaderHitEffect::pTarget);
                    e.vcall(target, 0x100, &[]).bool()
                }
                && {
                    let target = e.get(this, MagicShaderHitEffect::pTarget);
                    let alpha = typed_call!(
                        crate::ai::FAMILY,
                        0x008c_4850,
                        crate::ai::actor_magic::alpha_mult(e, crate::word_as(target))
                    )
                    .into_ret()
                    .st0;
                    alpha > e.global::<f64>(ALPHA_LIMIT_0106D508)
                };
            if lowered {
                let lower = x87_quiet_bits(e.global::<u32>(LOWER_ALPHA_0106682C));
                let target = e.get(this, MagicShaderHitEffect::pTarget);
                typed_call!(
                    crate::ai::FAMILY,
                    0x008c_4890,
                    crate::ai::actor_magic::set_alpha_mult(
                        e,
                        crate::word_as(target),
                        crate::word_as(lower)
                    )
                );
                let target = e.get(this, MagicShaderHitEffect::pTarget);
                typed_call!(
                    crate::ai::FAMILY,
                    0x008c_4640,
                    crate::ai::actor_magic::update_alpha(e, crate::word_as(target))
                );
            }
        }
        let target = e.get(this, MagicShaderHitEffect::pTarget);
        let node = e.vcall(target, 0x1d0, &[]).u32();
        scale = if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(NODE_TEST_ARGUMENT_011F9140),
                crate::word_as(node)
            )
        )
        .into_ret()
        .bool()
        {
            x87_store32(
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_2c40,
                    crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(node))
                )
                .into_ret()
                .st0,
            )
        } else {
            let target = e.get(this, MagicShaderHitEffect::pTarget);
            x87_store32(e.vcall(target, 0x420, &[]).st0)
        };
        let target = e.get(this, MagicShaderHitEffect::pTarget);
        let alpha = x87_store32(
            typed_call!(
                crate::ai::FAMILY,
                0x008c_4850,
                crate::ai::actor_magic::alpha_mult(e, crate::word_as(target))
            )
            .into_ret()
            .st0,
        );
        if x87_load32(alpha) > zero {
            scale = x87_store32(x87_div(x87_load32(scale), x87_m32(alpha)));
        }
    }
    if array_count(e, base, PARTICLE_PROPERTY_ARRAY) != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0052_aa80,
            crate::forms::fallout_shared::word_differs(
                e,
                crate::word_as(base.wrapping_add(PARTICLE_NODE)),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
    {
        let mut total = 0u32;
        let mut index = 0;
        while index < array_count(e, base, PARTICLE_PROPERTY_ARRAY) {
            let property = array_item(e, base, PARTICLE_PROPERTY_ARRAY, index);
            let rate = typed_call!(
                crate::pathing::FAMILY,
                0x006a_78f0,
                crate::pathing::navmesh_search::center_radius(e, crate::word_as(property))
            )
            .into_ret()
            .st0;
            let step = engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00ba_52d0,
                crate::shader::effect_passes::element_count(e)
            );
            total = x87_store32(x87_add(x87_mul(f64::from(step), rate), x87_m32(total)));
            index += 1;
        }
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        let timer = x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAlphaTimer));
        let finished = u32::from(e.get(this, MagicShaderHitEffect::bFinished));
        let mut remaining = x87_store32(
            typed_call!(
                crate::forms::FAMILY,
                0x0050_7da0,
                crate::forms::operations::query_in_order_4(
                    e,
                    crate::word_as(shader),
                    crate::word_as(x87_quiet_bits(total)),
                    crate::word_as(x87_quiet_bits(seconds)),
                    crate::word_as(timer),
                    crate::word_as(finished)
                )
            )
            .into_ret()
            .st0,
        );
        if x87_load32(remaining) > zero {
            done = 0;
        }
        let mut index = 0;
        while index < array_count(e, base, PARTICLE_PROPERTY_ARRAY) {
            let step = engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00ba_52d0,
                crate::shader::effect_passes::element_count(e)
            );
            let step = x87_store32(f64::from(step));
            let part = x87_store32(
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_ebd0,
                    crate::draw_f::helpers::float_min(
                        e,
                        crate::word_as(x87_quiet_bits(remaining)),
                        crate::word_as(step)
                    )
                )
                .into_ret()
                .st0,
            );
            remaining = x87_store32(x87_sub(x87_load32(remaining), x87_m32(part)));
            let property = array_item(e, base, PARTICLE_PROPERTY_ARRAY, index);
            let step = engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00ba_52d0,
                crate::shader::effect_passes::element_count(e)
            );
            let share = x87_store32(x87_div(x87_m32(part), f64::from(step)));
            typed_call!(
                crate::magic::FAMILY,
                0x0082_1600,
                crate::magic::methods::magicshaderhiteffect_set_step(
                    e,
                    crate::word_as(Ptr::<()>::new(property)),
                    crate::word_as(x87_quiet_bits(share))
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0082_1620,
                crate::magic::methods::magicshaderhiteffect_set_step_2(
                    e,
                    crate::word_as(Ptr::<()>::new(property)),
                    crate::word_as(f32::from_bits(x87_quiet_bits(scale)))
                )
            );
            let timer = x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAlphaTimer));
            typed_call!(
                crate::shader::FAMILY,
                0x00ba_7b60,
                crate::shader::particle_data::update(
                    e,
                    crate::word_as(property),
                    crate::word_as(timer),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004f_d380,
                crate::cell_refs::records::tes_world_space_get_parent_world_simple(
                    e,
                    crate::word_as(property)
                )
            )
            .into_ret()
            .i32()
                > 0
            {
                done = 0;
            }
            index += 1;
        }
        if array_count(e, base, ADD_ON_OBJECTS) != 0 {
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            let finished = e.get(this, MagicShaderHitEffect::bFinished) != 0;
            let alpha_time = if !finished {
                f64::from(
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0082_1640,
                        crate::magic::fields::magicshaderhiteffect_read_f32_at_134(
                            e,
                            crate::word_as(Ptr::<()>::new(shader))
                        )
                    )
                    .into_ret()
                    .f32(),
                )
            } else {
                x87_mul(
                    f64::from(
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0082_1660,
                            crate::magic::fields::magicshaderhiteffect_read_f32_at_138(
                                e,
                                crate::word_as(Ptr::<()>::new(shader))
                            )
                        )
                        .into_ret()
                        .f32(),
                    ),
                    e.global::<f64>(MINUS_ONE_DOUBLE),
                )
            };
            let step = x87_store32(x87_div(x87_load32(seconds), alpha_time));
            let alpha = x87_store32(x87_add(
                x87_load32(e.get(this, MagicShaderHitEffect::fAddonAlpha)),
                x87_m32(step),
            ));
            let alpha = fade_clamp(e, alpha);
            e.set(this, MagicShaderHitEffect::fAddonAlpha, alpha);
            if x87_load32(e.get(this, MagicShaderHitEffect::fAddonAlpha)) > zero {
                done = 0;
            }
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            let scale_time = if e.get(this, MagicShaderHitEffect::bFinished) == 0 {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0081_33b0,
                    crate::magic::magic_bolt_projectile::fn_008133b0(e, crate::word_as(shader))
                )
                .into_ret()
                .st0
            } else {
                x87_mul(
                    f64::from(
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0082_16a0,
                            crate::magic::fields::magicshaderhiteffect_read_f32_at_148(
                                e,
                                crate::word_as(Ptr::<()>::new(shader))
                            )
                        )
                        .into_ret()
                        .f32(),
                    ),
                    e.global::<f64>(MINUS_ONE_DOUBLE),
                )
            };
            let step = x87_store32(x87_div(x87_load32(seconds), scale_time));
            let addon_scale = x87_store32(x87_add(
                x87_load32(e.get(this, MagicShaderHitEffect::fAddonScale)),
                x87_m32(step),
            ));
            let addon_scale = fade_clamp(e, addon_scale);
            e.set(this, MagicShaderHitEffect::fAddonScale, addon_scale);
            let one = 1.0f32.to_bits();
            let shader = e.get(this, MagicShaderHitEffect::pEffectData);
            let full = if e.get(this, MagicShaderHitEffect::bFinished) == 0 {
                x87_store32(
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_7470,
                        crate::cell_refs::refr_ownership::base_scale(e, crate::word_as(shader))
                    )
                    .into_ret()
                    .st0,
                )
            } else {
                x87_store32(f64::from(
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0082_1680,
                        crate::magic::fields::magicshaderhiteffect_read_f32_at_140(
                            e,
                            crate::word_as(Ptr::<()>::new(shader))
                        )
                    )
                    .into_ret()
                    .f32(),
                ))
            };
            let smallest = x87_quiet_bits(e.global::<u32>(ADDON_SCALE_01013EA4));
            let low = x87_store32(
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4010,
                    crate::draw_f::helpers::float_max(
                        e,
                        crate::word_as(smallest),
                        crate::word_as(full)
                    )
                )
                .into_ret()
                .st0,
            );
            let low = x87_quiet_bits(low);
            let size = x87_store32(x87_add(
                x87_mul(
                    x87_sub(x87_load32(one), x87_m32(low)),
                    x87_m32(e.get(this, MagicShaderHitEffect::fAddonScale)),
                ),
                x87_m32(low),
            ));
            let mut index = 0;
            while index < array_count(e, base, ADD_ON_OBJECTS) {
                let object = array_item(e, base, ADD_ON_OBJECTS, index);
                let alpha = x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAddonAlpha));
                let node = e.vcall(object, 0xc, &[]).u32();
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_bb30,
                    crate::shader::shader_util::fade_alpha(
                        e,
                        crate::word_as(node),
                        crate::word_as(alpha)
                    )
                );
                let object = array_item(e, base, ADD_ON_OBJECTS, index);
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0490,
                    crate::animation::bone::set_scale(
                        e,
                        crate::word_as(object),
                        crate::word_as(x87_quiet_bits(size))
                    )
                );
                index += 1;
            }
        }
    }
    if held(e, base, TEX_EFFECT_DATA) != 0 {
        let finished = u32::from(e.get(this, MagicShaderHitEffect::bFinished));
        let age = x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAge));
        let timer = x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAlphaTimer));
        let texture = held(e, base, TEX_EFFECT_DATA);
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_7e30,
            crate::forms::run_00507d80::fn_00507e30(
                e,
                crate::word_as(shader),
                crate::word_as(texture),
                crate::word_as(x87_quiet_bits(seconds)),
                crate::word_as(timer),
                crate::word_as(age),
                crate::word_as(finished)
            )
        );
        for offset in [0x18u32, 0x28] {
            let field = held(e, base, TEX_EFFECT_DATA).wrapping_add(offset);
            let value = x87_mul(x87_load32(e.mem.u32(field)), x87_m32(scale));
            store_float(e, field, value);
        }
        let texture = held(e, base, TEX_EFFECT_DATA);
        let fading = x87_load32(e.mem.u32(texture.wrapping_add(0x48))) > zero || {
            let texture = held(e, base, TEX_EFFECT_DATA);
            x87_load32(e.mem.u32(texture.wrapping_add(0x38))) > zero
        };
        if fading {
            done = 0;
        }
    }
    if e.get(this, MagicShaderHitEffect::bFinished) != 0 && done != 0 {
        let target = e.get(this, MagicShaderHitEffect::pTarget);
        if e.vcall(target, 0x100, &[]).bool()
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) != 0
        {
            let target = e.get(this, MagicShaderHitEffect::pTarget);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            e.vcall(process, 0x580, &args![1u32, 1u32, 0u32]);
        }
        e.vcall(base, 0xc8, &[]);
        return 0;
    }
    1
}

/// `max(0, min(1, value))` as `00820f30` computes the add-on fades: the
/// value (through `FLD`/`FSTP`) and 1.0 to `0040ebd0`, its answer stored
/// as a `float` with 0.0 to `00404010`, that answer stored as a `float`.
fn fade_clamp(e: &mut Engine, value: u32) -> u32 {
    let smaller = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(
            e,
            crate::word_as(1.0f32.to_bits()),
            crate::word_as(x87_quiet_bits(value))
        )
    )
    .into_ret()
    .st0;
    let smaller = x87_store32(smaller);
    x87_store32(
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(0u32), crate::word_as(smaller))
        )
        .into_ret()
        .st0,
    )
}

// Typed from 008216c0
/// `MagicShaderHitEffect::ResetAlphaTimer` (engine map; `thiscall`): the
/// texture effect's larger alpha (`00404010` of its +0x38 and +0x48, 0.0
/// without one; a weapon enchantment clears both and uses 0.0) sets
/// `fAlphaTimer`: the shader's `00759450` time scaled by that alpha over
/// the shader's `009a7c40` alpha when it is below it, otherwise the
/// `00759450` time itself; each particle property gets the timer
/// (`00ba6cf0`).
pub fn magic_shader_hit_effect_reset_alpha_timer(e: &mut Engine, this: Ptr<MagicShaderHitEffect>) {
    let base = this.addr();
    let mut alpha = 0u32;
    if held(e, base, TEX_EFFECT_DATA) != 0 {
        let texture = held(e, base, TEX_EFFECT_DATA);
        let second = x87_quiet_bits(e.mem.u32(texture.wrapping_add(0x48)));
        let texture = held(e, base, TEX_EFFECT_DATA);
        let first = x87_quiet_bits(e.mem.u32(texture.wrapping_add(0x38)));
        alpha = x87_store32(
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, crate::word_as(first), crate::word_as(second))
            )
            .into_ret()
            .st0,
        );
    }
    if e.get(this, MagicShaderHitEffect::bWeaponEnchantment) != 0 {
        alpha = 0;
        let texture = held(e, base, TEX_EFFECT_DATA);
        e.mem.set_u32(texture.wrapping_add(0x38), 0);
        let texture = held(e, base, TEX_EFFECT_DATA);
        e.mem.set_u32(texture.wrapping_add(0x48), 0);
    }
    let shader = e.get(this, MagicShaderHitEffect::pEffectData);
    let full = typed_call!(
        crate::ai::FAMILY,
        0x009a_7c40,
        crate::ai::combat_utilities::los::float_at_6c(e, crate::word_as(shader))
    )
    .into_ret()
    .st0;
    // FCOMPP; TEST AH,5; JP: the scaled time only when alpha < full.
    let timer = if x87_load32(alpha) < full {
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        let time = typed_call!(
            crate::interface::FAMILY,
            0x0075_9450,
            crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(shader))
        )
        .into_ret()
        .st0;
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        let full = typed_call!(
            crate::ai::FAMILY,
            0x009a_7c40,
            crate::ai::combat_utilities::los::float_at_6c(e, crate::word_as(shader))
        )
        .into_ret()
        .st0;
        x87_store32(x87_mul(x87_div(x87_m32(alpha), full), time))
    } else {
        let shader = e.get(this, MagicShaderHitEffect::pEffectData);
        x87_store32(
            typed_call!(
                crate::interface::FAMILY,
                0x0075_9450,
                crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(shader))
            )
            .into_ret()
            .st0,
        )
    };
    e.set(this, MagicShaderHitEffect::fAlphaTimer, timer);
    let mut index = 0;
    while index < array_count(e, base, PARTICLE_PROPERTY_ARRAY) {
        let timer = x87_quiet_bits(e.get(this, MagicShaderHitEffect::fAlphaTimer));
        let property = array_item(e, base, PARTICLE_PROPERTY_ARRAY, index);
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_6cf0,
            crate::shader::particle_property::shift_birth_times(
                e,
                crate::word_as(property),
                crate::word_as(timer)
            )
        );
        index += 1;
    }
}

// Typed from 008217e0
/// `MagicShaderHitEffect::UpdatePosition` (engine map; `thiscall`). For the
/// player's effect (the target `00441110` is the player) it notes whether
/// the player's active hit effect (`00820bf0`) is this one and whether the
/// player is in first person (the player's 3D `00950bb0(0)` passes
/// `00456610`). The 3D is the player's (`00950bb0(0)`), the target's (slot
/// +0x1D0), or for a weapon enchantment the attach point (`00820c10`).
/// With a particle node and 3D (and not the player's active effect): the
/// rotation (the 3D's for a weapon enchantment, else `011a9448`'s nine
/// words) and position are given to the particle node; in first person
/// with a first-person 3D (`00950bb0(1)`), the node is attached under
/// `00653270`'s node there (its slot +0xDC with 1) when it is not its parent
/// yet, and placed relative to its parent (inverse rotation, the offset of
/// the 3D from the parent) and updated at time 0. Finally `0081bc70` gets
/// the particle node, or 0 in first person or for the player's active
/// effect.
///
/// The stack frame is modelled as a block of the frame's size, the locals
/// at their `EBP` offsets.
pub fn magic_shader_hit_effect_update_position(e: &mut Engine, this: Ptr<MagicShaderHitEffect>) {
    let base = this.addr();
    e.with_stack(0xe8, |e, frame| {
        let ebp = frame.addr().wrapping_add(0xe8);
        let local = |offset: u32| ebp.wrapping_sub(offset);
        let target = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(base))
        )
        .into_ret()
        .u32();
        let is_player = target == e.mem.u32(PLAYER);
        let own = is_player && e.mem.u32(PLAYER) != 0 && {
            let player = e.mem.u32(PLAYER);
            typed_call!(
                crate::magic::FAMILY,
                0x0082_0bf0,
                crate::magic::fields::magicshaderhiteffect_read_u32_at_6a4(
                    e,
                    crate::word_as(Ptr::<()>::new(player))
                )
            )
            .into_ret()
            .u32()
                == base
        };
        let first_person = is_player
            && e.mem.u32(PLAYER) != 0
            && {
                let player = e.mem.u32(PLAYER);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0095_0bb0,
                    crate::ai::actor_update::player_3d(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32()
                    != 0
            }
            && {
                let player = e.mem.u32(PLAYER);
                let node = typed_call!(
                    crate::ai::FAMILY,
                    0x0095_0bb0,
                    crate::ai::actor_update::player_3d(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0045_6610,
                    crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
                )
                .into_ret()
                .bool()
            };
        let node = if e.get(this, MagicShaderHitEffect::bWeaponEnchantment) == 0 {
            if is_player {
                let player = e.mem.u32(PLAYER);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0095_0bb0,
                    crate::ai::actor_update::player_3d(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32()
            } else {
                let target = e.get(this, MagicShaderHitEffect::pTarget);
                e.vcall(target, 0x1d0, &[]).u32()
            }
        } else {
            typed_call!(
                crate::magic::FAMILY,
                0x0082_0c10,
                crate::magic::effect_updates::set_player_attachment(
                    e,
                    crate::word_as(this),
                    crate::word_as(local(0x11)),
                    crate::word_as(local(0x11)),
                    crate::word_as(local(0x10)),
                    crate::word_as(local(0x18)),
                    crate::word_as(local(0x1c))
                )
            );
            e.mem.u32(local(0x1c))
        };
        let particle_node = base.wrapping_add(PARTICLE_NODE);
        if typed_call!(
            crate::forms::FAMILY,
            0x0052_aa80,
            crate::forms::fallout_shared::word_differs(
                e,
                crate::word_as(particle_node),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
            && node != 0
        {
            let source = if e.get(this, MagicShaderHitEffect::bWeaponEnchantment) != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                )
                .into_ret()
                .u32()
            } else {
                NODE_ARGUMENT_011A9448
            };
            let rotation = local(0x40);
            for i in 0..9 {
                let word = e.mem.u32(source.wrapping_add(4 * i));
                e.mem.set_u32(rotation.wrapping_add(4 * i), word);
            }
            if !own {
                let first_view = first_person && {
                    let player = e.mem.u32(PLAYER);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0095_0bb0,
                        crate::ai::actor_update::player_3d(
                            e,
                            crate::word_as(player),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .u32()
                        != 0
                };
                if !first_view {
                    let position = typed_call!(
                        crate::draw::FAMILY,
                        0x0045_bb80,
                        crate::draw::packet::world_translate(e, crate::word_as(node))
                    )
                    .into_ret()
                    .u32();
                    let object = held(e, base, PARTICLE_NODE);
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0460,
                        crate::animation::bone::set_translate(
                            e,
                            crate::word_as(object),
                            crate::word_as(position)
                        )
                    );
                    let object = held(e, base, PARTICLE_NODE);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_fa80,
                        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                            e,
                            crate::word_as(object),
                            crate::word_as(rotation)
                        )
                    );
                } else {
                    let player = e.mem.u32(PLAYER);
                    let view = typed_call!(
                        crate::ai::FAMILY,
                        0x0095_0bb0,
                        crate::ai::actor_update::player_3d(
                            e,
                            crate::word_as(player),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    let attach = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0065_3270,
                        crate::dispatch::scene::cast_if(
                            e,
                            crate::word_as(NODE_LOOKUP_ARGUMENT_011F4428),
                            crate::word_as(view)
                        )
                    )
                    .into_ret()
                    .u32();
                    if attach != 0 {
                        let object = held(e, base, PARTICLE_NODE);
                        let parent = typed_call!(
                            crate::ai::FAMILY,
                            0x0096_11e0,
                            crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
                        )
                        .into_ret()
                        .u32();
                        if attach != parent {
                            let object = held(e, base, PARTICLE_NODE);
                            e.vcall(attach, 0xdc, &args![object, 1u32]);
                        }
                    }
                    if first_person {
                        let object = held(e, base, PARTICLE_NODE);
                        let parent = typed_call!(
                            crate::ai::FAMILY,
                            0x0096_11e0,
                            crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
                        )
                        .into_ret()
                        .u32();
                        let parent_rotation = typed_call!(
                            crate::forms::FAMILY,
                            0x0046_1130,
                            crate::forms::unplaced_members::member_68(e, crate::word_as(parent))
                        )
                        .into_ret()
                        .u32();
                        let inverse = typed_call!(
                            crate::scene::FAMILY,
                            0x004b_45b0,
                            crate::scene::maths::inverse(
                                e,
                                crate::word_as(parent_rotation),
                                crate::word_as(local(0x78))
                            )
                        )
                        .addr();
                        let product = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_f8d0,
                            crate::dispatch::math::multiply(
                                e,
                                crate::word_as(inverse),
                                crate::word_as(local(0x9c)),
                                crate::word_as(rotation)
                            )
                        )
                        .addr();
                        let object = held(e, base, PARTICLE_NODE);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_fa80,
                            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                                e,
                                crate::word_as(object),
                                crate::word_as(product)
                            )
                        );
                        let object = held(e, base, PARTICLE_NODE);
                        let parent = typed_call!(
                            crate::ai::FAMILY,
                            0x0096_11e0,
                            crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
                        )
                        .into_ret()
                        .u32();
                        let parent_position = typed_call!(
                            crate::draw::FAMILY,
                            0x0045_bb80,
                            crate::draw::packet::world_translate(e, crate::word_as(parent))
                        )
                        .into_ret()
                        .u32();
                        let position = typed_call!(
                            crate::draw::FAMILY,
                            0x0045_bb80,
                            crate::draw::packet::world_translate(e, crate::word_as(node))
                        )
                        .into_ret()
                        .u32();
                        let offset = typed_call!(
                            crate::pathing::FAMILY,
                            0x0043_9ef0,
                            crate::pathing::point::subtract(
                                e,
                                crate::word_as(position),
                                crate::word_as(local(0xcc)),
                                crate::word_as(parent_position)
                            )
                        )
                        .addr();
                        let object = held(e, base, PARTICLE_NODE);
                        let parent = typed_call!(
                            crate::ai::FAMILY,
                            0x0096_11e0,
                            crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
                        )
                        .into_ret()
                        .u32();
                        let parent_rotation = typed_call!(
                            crate::forms::FAMILY,
                            0x0046_1130,
                            crate::forms::unplaced_members::member_68(e, crate::word_as(parent))
                        )
                        .into_ret()
                        .u32();
                        let inverse = typed_call!(
                            crate::scene::FAMILY,
                            0x004b_45b0,
                            crate::scene::maths::inverse(
                                e,
                                crate::word_as(parent_rotation),
                                crate::word_as(local(0xc0))
                            )
                        )
                        .addr();
                        let local_position = typed_call!(
                            crate::dispatch::FAMILY,
                            0x004b_4500,
                            crate::dispatch::math::rotate(
                                e,
                                crate::word_as(inverse),
                                crate::word_as(local(0xd8)),
                                crate::word_as(offset)
                            )
                        )
                        .addr();
                        let object = held(e, base, PARTICLE_NODE);
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0044_0460,
                            crate::animation::bone::set_translate(
                                e,
                                crate::word_as(object),
                                crate::word_as(local_position)
                            )
                        );
                        let block = local(0x50);
                        typed_call!(
                            crate::game_update::FAMILY,
                            0x0043_d410,
                            crate::game_update::frame::update_data_new(
                                e,
                                crate::word_as(block),
                                crate::word_as(0u32),
                                crate::word_as(0u32),
                                crate::word_as(0u32)
                            )
                        );
                        let object = held(e, base, PARTICLE_NODE);
                        typed_call!(
                            crate::scene::FAMILY,
                            0x00a5_9c60,
                            crate::scene::walk::update(
                                e,
                                crate::word_as(object),
                                crate::word_as(block)
                            )
                        );
                    } else {
                        // Not reached: this branch needs the first-person flag
                        // the enclosing test already required.
                        let object = held(e, base, PARTICLE_NODE);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_fa80,
                            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                                e,
                                crate::word_as(object),
                                crate::word_as(rotation)
                            )
                        );
                        let position = typed_call!(
                            crate::draw::FAMILY,
                            0x0045_bb80,
                            crate::draw::packet::world_translate(e, crate::word_as(node))
                        )
                        .into_ret()
                        .u32();
                        let object = held(e, base, PARTICLE_NODE);
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0044_0460,
                            crate::animation::bone::set_translate(
                                e,
                                crate::word_as(object),
                                crate::word_as(position)
                            )
                        );
                    }
                }
            }
        }
        if first_person || own {
            typed_call!(
                crate::magic::FAMILY,
                0x0081_bc70,
                crate::magic::methods::magichiteffect_invoke_effect_object(
                    e,
                    crate::word_as(base),
                    crate::word_as(0u32)
                )
            );
        } else {
            let object = held(e, base, PARTICLE_NODE);
            typed_call!(
                crate::magic::FAMILY,
                0x0081_bc70,
                crate::magic::methods::magichiteffect_invoke_effect_object(
                    e,
                    crate::word_as(base),
                    crate::word_as(object)
                )
            );
        }
    });
}

// Typed from 00821ed0
/// `MagicShaderHitEffect::LoadGame` (engine map; `thiscall`, `RET 8`): the
/// base's load and `fAlphaTimer`; from save version 0x37 also
/// `bWeaponEnchantment` and the worn object (an id's form cast to
/// `TESBoundObject`, kept only when the id is not 0).
pub fn magic_shader_hit_effect_load_game(
    e: &mut Engine,
    this: Ptr<MagicShaderHitEffect>,
    first: u32,
    second: u32,
) {
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0081_bde0,
        crate::magic::methods::magic_hit_effect_load_game(
            e,
            crate::word_as(base),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(save_load),
            crate::word_as(base.wrapping_add(0x34)),
            crate::word_as(4u32)
        )
    );
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    )
    .into_ret()
    .u8()
        < 0x37
    {
        return;
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(save_load),
            crate::word_as(base.wrapping_add(0x28)),
            crate::word_as(1u32)
        )
    );
    e.with_stack(4, |e, id| {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(save_load),
                crate::word_as(id),
                crate::word_as(4u32)
            )
        );
        let value = e.mem.u32(id.addr());
        if value != 0 {
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(value))
            )
            .into_ret()
            .u32();
            let worn = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_FORM),
                    crate::word_as(RTTI_01183108),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            e.set(this, MagicShaderHitEffect::pWornObject, worn);
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0081_f580,
            fn_0081f580(Ptr<MagicShaderHitEffect>, u32, u32, f32) -> Ptr<MagicShaderHitEffect>
        ),
        entry!(
            0x0082_0f30,
            magic_shader_hit_effect_update(Ptr<MagicShaderHitEffect>, f32) -> u8
        ),
        entry!(
            0x0082_16c0,
            magic_shader_hit_effect_reset_alpha_timer(Ptr<MagicShaderHitEffect>)
        ),
        entry!(
            0x0082_17e0,
            magic_shader_hit_effect_update_position(Ptr<MagicShaderHitEffect>)
        ),
        entry!(
            0x0082_1ed0,
            magic_shader_hit_effect_load_game(Ptr<MagicShaderHitEffect>, u32, u32)
        ),
    ]
}
