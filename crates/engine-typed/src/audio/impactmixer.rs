use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Per-material name overrides (`011dd87c`) and the default names
/// (`011a1888`), one word per material.
const MATERIAL_NAME_OVERRIDES: u32 = 0x011d_d87c;
const MATERIAL_NAMES: u32 = 0x011a_1888;
/// `InitFootsteps`'s done flag (`011dd85c`).
const FOOTSTEPS_READY: u32 = 0x011d_d85c;
/// The footstep sound table: 13 materials of 10 words (0x28 bytes).
const FOOTSTEP_SOUNDS: u32 = 0x011d_d650;
/// Each material's fallback material (13 means none).
const FALLBACK_MATERIALS: u32 = 0x011a_17c4;
/// The 10 footstep sound name suffixes.
const FOOTSTEP_SUFFIXES: u32 = 0x011a_18bc;
/// `"FST%s%s"` and the default footstep sound name.
const FOOTSTEP_FORMAT: u32 = 0x0107_d200;
const DEFAULT_FOOTSTEP: u32 = 0x0107_d1ec;
/// The formatted print (`run_00406cc0.rs`), cdecl (buffer, size, format,
/// ...).
const FORMAT: u32 = 0x0040_6d00;
/// `TESDataHandler::GetSound_ov2` (engine map), thiscall on the data handler
/// (`011c3f2c`) (editor id), `RET 4`.
const GET_SOUND: u32 = 0x0046_16c0;
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The 20 impact records of 0x24 bytes (`011dda00`).
const IMPACT_RECORDS: u32 = 0x011d_da00;
/// The largest `float` (`01016970`).
const FLOAT_MAX: u32 = 0x0101_6970;
/// A table of 0x24 words (`011a17f8`), read for indices 1 to 0x23.
const TABLE_011A17F8: u32 = 0x011a_17f8;
/// `Setting` value access (`effectitem.rs`), thiscall on the setting: the
/// address of its value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The audio settings `GetSoundForType` compares with (their names from
/// the static initializers).
const WOOD_MEDIUM_MASS_MIN: u32 = 0x011d_d930;
const WOOD_LARGE_MASS_MIN: u32 = 0x011d_d9d8;
const STONE_MEDIUM_MASS_MIN: u32 = 0x011d_d9c8;
const STONE_LARGE_MASS_MIN: u32 = 0x011d_d9b0;
const EARTH_MEDIUM_MASS_MIN: u32 = 0x011d_d918;
const EARTH_LARGE_MASS_MIN: u32 = 0x011d_d9bc;
const SKIN_MEDIUM_MASS_MIN: u32 = 0x011d_d9a0;
const SKIN_LARGE_MASS_MIN: u32 = 0x011d_d924;
const METAL_MEDIUM_MASS_MIN: u32 = 0x011d_d8f4;
const METAL_LARGE_MASS_MIN: u32 = 0x011d_d8cc;
const COLLISION_SOUND_HEAVY_THRESHOLD: u32 = 0x011d_d8e8;
/// `fMaxFootstepDistance:Audio`.
const MAX_FOOTSTEP_DISTANCE: u32 = 0x011d_d900;
/// `double` thresholds: about `1e-4`, `6.0`, `70.0` and `15.0`.
const SMALL_MASS_01032980: u32 = 0x0103_2980;
const MASS_6_01034208: u32 = 0x0103_4208;
const MASS_70_01073568: u32 = 0x0107_3568;
const MASS_15_01015A38: u32 = 0x0101_5a38;
/// The map's `RemoveAll` (`run_00438af0.rs`), thiscall.
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;

// Typed from 008374b0
/// Unnamed in the engine map (cdecl): material `material`'s name, the
/// override (`011dd87c`) when set, else the default (`011a1888`).
pub fn fn_008374b0(e: &mut Engine, material: u32) -> u32 {
    let at = material.wrapping_mul(4);
    let name = e.mem.u32(MATERIAL_NAME_OVERRIDES.wrapping_add(at));
    if name != 0 {
        name
    } else {
        e.mem.u32(MATERIAL_NAMES.wrapping_add(at))
    }
}

/// The sound `"FST" + material name + suffix` (through the data handler).
fn footstep_sound(e: &mut Engine, buffer: u32, material: u32, suffix: u32) -> u32 {
    let name = typed_call!(
        crate::audio::FAMILY,
        0x0083_74b0,
        crate::audio::impactmixer::fn_008374b0(e, crate::word_as(material))
    )
    .into_ret()
    .u32();
    e.call(
        FORMAT,
        &args![buffer, 0x103u32, FOOTSTEP_FORMAT, name, suffix],
    );
    let handler = e.global::<u32>(DATA_HANDLER);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_16c0,
        crate::forms::methods::tes_data_handler_get_sound_ov2(
            e,
            crate::word_as(handler),
            crate::word_as(buffer)
        )
    )
    .addr()
}

// Typed from 00839ab0
/// `ImpactMixer::InitFootsteps` (engine map): once (`011dd85c`), fills the
/// footstep table: for each of the 13 materials and 10 suffixes the sound
/// `"FST<material><suffix>"`, else the same for the material's fallback,
/// else for the fallback's fallback (13 meaning none), else the default
/// footstep sound.
pub fn impact_mixer_init_footsteps(e: &mut Engine) {
    if e.global::<u8>(FOOTSTEPS_READY) != 0 {
        return;
    }
    e.set_global(FOOTSTEPS_READY, 1u8);
    e.with_stack(0x104, |e, buffer| {
        let buffer = buffer.addr();
        for material in 0..0xdu32 {
            for step in 0..0xau32 {
                let slot = FOOTSTEP_SOUNDS + material * 0x28 + step * 4;
                let suffix = e.mem.u32(FOOTSTEP_SUFFIXES + step * 4);
                let sound = footstep_sound(e, buffer, material, suffix);
                e.mem.set_u32(slot, sound);
                if e.mem.u32(slot) == 0 {
                    let fallback = e.mem.u32(FALLBACK_MATERIALS + material * 4);
                    if fallback != 0xd {
                        let suffix = e.mem.u32(FOOTSTEP_SUFFIXES + step * 4);
                        let sound = footstep_sound(e, buffer, fallback, suffix);
                        e.mem.set_u32(slot, sound);
                        let fallback = e.mem.u32(FALLBACK_MATERIALS + material * 4);
                        let second = e
                            .mem
                            .u32(FALLBACK_MATERIALS.wrapping_add(fallback.wrapping_mul(4)));
                        if e.mem.u32(slot) == 0 && second != 0xd {
                            let suffix = e.mem.u32(FOOTSTEP_SUFFIXES + step * 4);
                            let sound = footstep_sound(e, buffer, second, suffix);
                            e.mem.set_u32(slot, sound);
                        }
                    }
                }
                if e.mem.u32(slot) == 0 {
                    let handler = e.global::<u32>(DATA_HANDLER);
                    let sound = typed_call!(
                        crate::forms::FAMILY,
                        0x0046_16c0,
                        crate::forms::methods::tes_data_handler_get_sound_ov2(
                            e,
                            crate::word_as(handler),
                            crate::word_as(DEFAULT_FOOTSTEP)
                        )
                    )
                    .addr();
                    e.mem.set_u32(slot, sound);
                }
            }
        }
    });
}

// Typed from 00839d30
/// Unnamed in the engine map: unless already done (`00839da0`), marks the
/// impact table reset (`00839dc0(1)`) and clears its 20 records (two words
/// 0, the float `FLT_MAX`).
pub fn fn_00839d30(e: &mut Engine) {
    if e.inline_helper().call(0x0083_9da0, &[]).bool() {
        return;
    }
    e.inline_helper()
        .call(0x0083_9dc0, &engine_core::args![1u8]);
    for index in 0..0x14u32 {
        let record = IMPACT_RECORDS + index * 0x24;
        e.mem.set_u32(record, 0);
        e.mem.set_u32(record + 4, 0);
        let largest = x87_quiet_bits(e.global::<u32>(FLOAT_MAX));
        e.mem.set_u32(record + 8, largest);
    }
}

/// `FLD float; FCOMP double [constant]; TEST AH,5; JP`: true when the value
/// is below the constant (ordered).
fn below_constant(e: &Engine, value: f32, constant: u32) -> bool {
    x87_load32(value.to_bits()) < e.global::<f64>(constant)
}

/// `00403e20` on the setting, then `FLD value; FLD [setting]; FCOMPP; TEST
/// AH,0x41; JNZ`: true when the value is below the setting (ordered).
fn below_setting(e: &mut Engine, value: f32, setting: u32) -> bool {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    x87_load32(e.mem.u32(at)) > x87_load32(value.to_bits())
}

/// The sound with the editor id at `name`.
fn sound(e: &mut Engine, name: u32) -> u32 {
    let handler = e.global::<u32>(DATA_HANDLER);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_16c0,
        crate::forms::methods::tes_data_handler_get_sound_ov2(
            e,
            crate::word_as(handler),
            crate::word_as(name)
        )
    )
    .addr()
}

/// Mass below `1e-4`, below the medium and the large setting, or above:
/// four names.
fn by_mass_tiers(e: &mut Engine, mass: f32, medium: u32, large: u32, names: [u32; 4]) -> u32 {
    if below_constant(e, mass, SMALL_MASS_01032980) {
        return sound(e, names[0]);
    }
    if below_setting(e, mass, medium) {
        return sound(e, names[1]);
    }
    if below_setting(e, mass, large) {
        return sound(e, names[2]);
    }
    sound(e, names[3])
}

/// Mass below the first setting, below the second, or above: three names.
fn by_two_settings(e: &mut Engine, mass: f32, first: u32, second: u32, names: [u32; 3]) -> u32 {
    if below_setting(e, mass, first) {
        return sound(e, names[0]);
    }
    if below_setting(e, mass, second) {
        return sound(e, names[1]);
    }
    sound(e, names[2])
}

/// Mass below `6.0`, below the second constant, or above: three names.
fn by_two_constants(e: &mut Engine, mass: f32, second: u32, names: [u32; 3]) -> u32 {
    if below_constant(e, mass, MASS_6_01034208) {
        return sound(e, names[0]);
    }
    if below_constant(e, mass, second) {
        return sound(e, names[1]);
    }
    sound(e, names[2])
}

/// A light (`force` below `fCollisionSoundHeavyThreshold`) or a heavy name.
fn by_force(e: &mut Engine, force: f32, light: u32, heavy: u32) -> u32 {
    if below_setting(e, force, COLLISION_SOUND_HEAVY_THRESHOLD) {
        sound(e, light)
    } else {
        sound(e, heavy)
    }
}

// Typed from 00839e00
/// `ImpactMixer::GetSoundForType` (engine map; cdecl): the collision sound
/// for `material` (0 to 0x23; any other gives 0), chosen by `mass` against
/// fixed limits and the `f*MassMin:Audio` settings and by `force` against
/// `fCollisionSoundHeavyThreshold:Audio`, as the data handler's sound with
/// that editor id (material 0x12 and 0x13: 0). The compiler's jump table
/// (`0083a878`) is the `match`.
pub fn impact_mixer_get_sound_for_type(
    e: &mut Engine,
    material: u32,
    mass: f32,
    force: f32,
) -> u32 {
    match material {
        0 | 15 => by_mass_tiers(
            e,
            mass,
            STONE_MEDIUM_MASS_MIN,
            STONE_LARGE_MASS_MIN,
            [0x0107_d724, 0x0107_d718, 0x0107_d708, 0x0107_d6fc],
        ),
        1 => by_force(e, force, 0x0107_d5a8, 0x0107_d594),
        2 => by_two_settings(
            e,
            mass,
            EARTH_MEDIUM_MASS_MIN,
            EARTH_LARGE_MASS_MIN,
            [0x0107_d6f0, 0x0107_d6e0, 0x0107_d6d4],
        ),
        3 => by_two_constants(
            e,
            mass,
            MASS_15_01015A38,
            [0x0107_d518, 0x0107_d508, 0x0107_d4fc],
        ),
        4 => by_two_constants(
            e,
            mass,
            MASS_70_01073568,
            [0x0107_d6c8, 0x0107_d6b8, 0x0107_d6ac],
        ),
        5 => {
            if below_setting(e, force, COLLISION_SOUND_HEAVY_THRESHOLD) {
                by_mass_tiers(
                    e,
                    mass,
                    METAL_MEDIUM_MASS_MIN,
                    METAL_LARGE_MASS_MIN,
                    [0x0107_d694, 0x0107_d67c, 0x0107_d664, 0x0107_d64c],
                )
            } else {
                by_mass_tiers(
                    e,
                    mass,
                    METAL_MEDIUM_MASS_MIN,
                    METAL_LARGE_MASS_MIN,
                    [0x0107_d634, 0x0107_d61c, 0x0107_d604, 0x0107_d5ec],
                )
            }
        }
        6 => sound(e, 0x0107_d584),
        7 => {
            if below_setting(e, force, COLLISION_SOUND_HEAVY_THRESHOLD) {
                by_two_settings(
                    e,
                    mass,
                    SKIN_MEDIUM_MASS_MIN,
                    SKIN_LARGE_MASS_MIN,
                    [0x0107_d574, 0x0107_d564, 0x0107_d554],
                )
            } else {
                by_two_settings(
                    e,
                    mass,
                    SKIN_MEDIUM_MASS_MIN,
                    SKIN_LARGE_MASS_MIN,
                    [0x0107_d544, 0x0107_d534, 0x0107_d524],
                )
            }
        }
        8 => by_two_constants(
            e,
            mass,
            MASS_15_01015A38,
            [0x0107_d5d4, 0x0107_d5c8, 0x0107_d5bc],
        ),
        9 => by_mass_tiers(
            e,
            mass,
            WOOD_MEDIUM_MASS_MIN,
            WOOD_LARGE_MASS_MIN,
            [0x0107_d5e0, 0x0107_d5d4, 0x0107_d5c8, 0x0107_d5bc],
        ),
        10 => sound(e, 0x0107_d4dc),
        11 => sound(e, 0x0107_d4c8),
        12 => sound(e, 0x0107_d4b4),
        13 => sound(e, 0x0107_d4f0),
        14 => sound(e, 0x0107_d23c),
        16 => by_mass_tiers(
            e,
            mass,
            METAL_MEDIUM_MASS_MIN,
            METAL_LARGE_MASS_MIN,
            [0x0107_d498, 0x0107_d47c, 0x0107_d460, 0x0107_d444],
        ),
        17 => by_mass_tiers(
            e,
            mass,
            METAL_MEDIUM_MASS_MIN,
            METAL_LARGE_MASS_MIN,
            [0x0107_d428, 0x0107_d40c, 0x0107_d3f0, 0x0107_d3d4],
        ),
        20 => by_force(e, force, 0x0107_d3bc, 0x0107_d3a4),
        21 => by_force(e, force, 0x0107_d38c, 0x0107_d374),
        22 => by_force(e, force, 0x0107_d35c, 0x0107_d344),
        23 => by_force(e, force, 0x0107_d338, 0x0107_d32c),
        24 => by_force(e, force, 0x0107_d320, 0x0107_d314),
        25 => by_force(e, force, 0x0107_d308, 0x0107_d2fc),
        26 => by_force(e, force, 0x0107_d2e8, 0x0107_d2d4),
        27 => by_force(e, force, 0x0107_d2c4, 0x0107_d2b4),
        28 => by_force(e, force, 0x0107_d2a0, 0x0107_d28c),
        29 => by_force(e, force, 0x0107_d27c, 0x0107_d26c),
        30 => sound(e, 0x0107_d25c),
        31 => sound(e, 0x0107_d24c),
        32 => sound(e, 0x0107_d22c),
        33 => sound(e, 0x0107_d224),
        34 => sound(e, 0x0107_d218),
        35 => sound(e, 0x0107_d208),
        // 18 jumps to the end and 19 stores 0: both answer 0, as does any
        // material above 0x23.
        _ => 0,
    }
}

// Typed from 0083a910
/// Unnamed in the engine map (cdecl): word `index` of the table at
/// `011a17f8` for `index` from 1 to 0x23, else 0.
pub fn fn_0083a910(e: &mut Engine, index: i32) -> u32 {
    if index <= 0 || index >= 0x24 {
        return 0;
    }
    e.mem.u32(TABLE_011A17F8 + 4 * index as u32)
}

/// The TLS setting guard (`effectitem.rs`): its constructor, thiscall
/// (value, mode, source file, line), `RET 0x10`, and destructor.
const TLS_GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const TLS_GUARD_DESTRUCT: u32 = 0x0040_4ee0;
/// The source file name the guards pass (`0107d0a8`).
const SOURCE_FILE: u32 = 0x0107_d0a8;
/// `__RTDynamicCast` (engine map), cdecl (object, vftable offset, source
/// type, target type, is reference).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors `0083a930` casts with: the reference to an actor,
/// and the actor's base object to a form with the two impact sounds.
const SOURCE_TYPE_011841CC: u32 = 0x0118_41cc;
const TARGET_TYPE_011846D4: u32 = 0x0118_46d4;
const SOURCE_TYPE_01183108: u32 = 0x0118_3108;
const TARGET_TYPE_01183998: u32 = 0x0118_3998;
/// The `BSSoundHandle` constructor and destructor, thiscall.
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
/// Thiscall on the cast form: its sounds for types 9 and 10.
const SOUND_FOR_TYPE_9: u32 = 0x0052_2520;
const SOUND_FOR_TYPE_10: u32 = 0x0052_2540;
/// Whether a point is within hearing distance (`falloutaudio.rs`), cdecl
/// (object, x, y, z, scale).
const WITHIN_HEARING: u32 = 0x0082_eca0;
/// Thiscall on the actor (`animation.rs`): `AL`.
const ACTOR_FLAG_004997B0: u32 = 0x0049_97b0;
/// The player reference (`011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// Thiscall on a sound form (`run_005110e0.rs`): its file name.
const SOUND_FILE_NAME: u32 = 0x0051_1840;
/// `BSAudio::QInstance` and `BSAudio::GetSoundHandleByFilename` (engine
/// map; thiscall (result, file name, flags, form), `RET 0x10`).
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const GET_SOUND_HANDLE_BY_FILENAME: u32 = 0x00ad_7480;
/// The sound handle assignment (`extradatalist.rs`), thiscall (source),
/// `RET 4`.
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
/// `BSSoundHandle::SetPosition`, `SetObjectToFollow`, `SetVolume` and
/// `Play` (engine map).
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_SET_OBJECT_TO_FOLLOW: u32 = 0x00ad_8f20;
const SOUND_SET_VOLUME: u32 = 0x00ad_89e0;
const SOUND_PLAY: u32 = 0x00ad_8830;
/// The volume used when the actor's flag is set (`010231a8`, `0.4`).
const QUIET_VOLUME_010231A8: u32 = 0x0102_31a8;

// Typed from 0083a930
/// Unnamed in the engine map (cdecl): plays an actor's impact sound of
/// `kind` (9 or 10) at its position (vtable +0x1F4), under a TLS setting
/// guard (0xB). For an actor (`__RTDynamicCast`) with a process whose
/// object (vtable +0x148, then `0044ddc0`) casts to the sound holder, the
/// sound for `kind` (`00522520`/`00522540`) is played when within hearing
/// (`0082eca0`, scale 1.0): for the player as a 2D sound (flags
/// `0x80004101`), for others positioned (flags `0x4102`, the position and
/// the actor's vtable +0x1D0 to follow), at volume 0.4 (`010231a8`) when
/// `004997b0` answers, else 1.0. The setting at `011dd900`
/// (`fMaxFootstepDistance:Audio`) is read and not used.
pub fn fn_0083a930(e: &mut Engine, actor: u32, kind: u32) {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0xbu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(0x6a3u32)
            )
        );
        let at = e.vcall(actor, 0x1f4, &args![]).u32();
        let position = [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)];
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(MAX_FOOTSTEP_DISTANCE))
        )
        .into_ret()
        .u32();
        // `FLD [setting]; FSTP` into a local nothing reads.
        let _distance = e.mem.u32(setting);
        let reference = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(SOURCE_TYPE_011841CC),
                crate::word_as(TARGET_TYPE_011846D4),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if reference != 0
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference)) != 0
        {
            e.with_stack(0xc, |e, handle| {
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a250,
                    crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
                );
                play_impact(e, actor, kind, reference, handle.addr(), position);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

/// The body of `0083a930` once its sound handle exists.
fn play_impact(
    e: &mut Engine,
    actor: u32,
    kind: u32,
    reference: u32,
    handle: u32,
    position: [u32; 3],
) {
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
    let object = e.vcall(process, 0x148, &args![]).u32();
    let base = if object != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object))
    } else {
        0
    };
    let holder = if base != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                crate::word_as(0u32),
                crate::word_as(SOURCE_TYPE_01183108),
                crate::word_as(TARGET_TYPE_01183998),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if holder == 0 {
        return;
    }
    let sound = match kind {
        9 => typed_call!(
            crate::forms::FAMILY,
            0x0052_2520,
            crate::forms::unplaced_a_005::weapons::word_at_238(e, crate::word_as(holder))
        )
        .into_ret()
        .u32(),
        10 => typed_call!(
            crate::forms::FAMILY,
            0x0052_2540,
            crate::forms::unplaced_a_005::weapons::word_at_23c(e, crate::word_as(holder))
        )
        .into_ret()
        .u32(),
        _ => 0,
    };
    if sound == 0
        || !typed_call!(
            crate::main_unit::FAMILY,
            0x0082_eca0,
            crate::main_unit::resource_management::in_hearing_range(
                e,
                crate::word_as(sound),
                crate::word_as(position[0]),
                crate::word_as(position[1]),
                crate::word_as(position[2]),
                crate::word_as(1.0f32.to_bits())
            )
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let quiet = typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(reference))
    )
    .into_ret()
    .u8();
    let player = reference == e.global::<u32>(PLAYER);
    let flags = if player { 0x8000_4101u32 } else { 0x4102 };
    e.with_stack(0xc, |e, temporary| {
        let name = typed_call!(
            crate::dispatch::FAMILY,
            0x0051_1840,
            crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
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
        let made = e
            .call(
                GET_SOUND_HANDLE_BY_FILENAME,
                &args![audio, temporary, name, flags, sound],
            )
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(made)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
    if !player {
        let [x, y, z] = position.map(x87_quiet_bits);
        e.call(SOUND_SET_POSITION, &args![handle, x, y, z]);
        let followed = e.vcall(actor, 0x1d0, &args![]).u32();
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(handle),
                crate::word_as(followed)
            )
        );
    }
    let volume = if quiet != 0 {
        x87_quiet_bits(e.global::<u32>(QUIET_VOLUME_010231A8))
    } else {
        1.0f32.to_bits()
    };
    e.call(SOUND_SET_VOLUME, &args![handle, volume]);
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
}

/// `ImpactMixer::PlayCollisionSound`'s function-local timer (`011ddd24`, its
/// guard word `011ddd3c`), constructed by `0044fae0` with `00fd8c40` given
/// to `_atexit`; started with a name (`004538a0`) and stopped (`004538c0`).
const COLLISION_TIMER: u32 = 0x011d_dd24;
const COLLISION_TIMER_GUARD: u32 = 0x011d_dd3c;
const TIMER_CONSTRUCT: u32 = 0x0044_fae0;
const TIMER_DESTRUCT_AT_EXIT: u32 = 0x00fd_8c40;
const ATEXIT: u32 = 0x00ec_658f;
const TIMER_START: u32 = 0x0045_38a0;
const TIMER_STOP: u32 = 0x0045_38c0;
/// `"ImpactMixer::PlayCollisionSound"`.
const COLLISION_TIMER_NAME: u32 = 0x0107_d140;
/// `bhkRigidBody::GetDynamicMass` (engine map), thiscall: `ST0`.
const GET_DYNAMIC_MASS: u32 = 0x0062_ab20;
/// The `float` mass used for a missing body (`0101712c`).
const MISSING_BODY_MASS: u32 = 0x0101_712c;
/// Thiscall on a body (out word), `RET 4`, and the object's kind
/// (`modelloader.rs`); kind 0x19 makes the collision a casing's.
const BODY_OBJECT_0043B4F0: u32 = 0x0043_b4f0;
const OBJECT_KIND_0043B4D0: u32 = 0x0043_b4d0;
/// `"PHYCasingShotgun"`, `"PHYCasingPistol"`, `"PHYCasingRifle"`.
const CASING_SHOTGUN: u32 = 0x0107_d120;
const CASING_PISTOL: u32 = 0x0107_d110;
const CASING_RIFLE: u32 = 0x0107_d100;
/// Cdecl on three floats (`run_0040ea20.rs`): `AL`.
const FLOAT_TEST_0040EB10: u32 = 0x0040_eb10;
/// The two `float`s passed with it (`010162c0`, 2.0, and `0101622c`, 0.25).
const CASING_LIMIT_010162C0: u32 = 0x0101_62c0;
const CASING_LIMIT_0101622C: u32 = 0x0101_622c;
/// `double` constants of the collision computations.
const SCALE_0107D138: u32 = 0x0107_d138;
const DIVISOR_010179E0: u32 = 0x0101_79e0;
const FACTOR_0101DB80: u32 = 0x0101_db80;
const ONE_DOUBLE: u32 = 0x0101_2070;
const STRENGTH_DIVISOR_0106B178: u32 = 0x0106_b178;
const ATTENUATION_SCALE_0102ED48: u32 = 0x0102_ed48;
const FREQUENCY_OFFSET_0107D0F8: u32 = 0x0107_d0f8;
const FREQUENCY_DIVISOR_0107D0F0: u32 = 0x0107_d0f0;
/// The clock (`011f6394`, `00825c00`: milliseconds).
const CLOCK: u32 = 0x011f_6394;
const CLOCK_NOW: u32 = 0x0082_5c00;
/// The map of last collision times by key (`011dd948`) and its methods.
const COLLISION_TIMES: u32 = 0x011d_d948;
const MAP_GET_AT: u32 = 0x0085_3130;
const MAP_SET_AT: u32 = 0x0084_4700;
const MAP_GET_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_GET_NEXT: u32 = 0x006b_7f20;
const MAP_REMOVE_AT: u32 = 0x0040_5430;
/// The integer setting with the minimum time between a key's collision
/// sounds (`011dd968`, its value through `0043d4d0`).
const COLLISION_INTERVAL: u32 = 0x011d_d968;
const SETTING_INT: u32 = 0x0043_d4d0;
const GET_SOUND_HANDLE_BY_ID: u32 = 0x00ad_73b0;
/// `BSSoundHandle::SetPriority`, `SetStaticAttenuation` and
/// `SetModFrequency` (engine map).
const SOUND_SET_PRIORITY: u32 = 0x00ad_9030;
const SOUND_SET_STATIC_ATTENUATION: u32 = 0x00ad_89b0;
const SOUND_SET_MOD_FREQUENCY: u32 = 0x00ad_8a90;
/// The last collision position (`011dd958`, three floats).
const LAST_COLLISION_POSITION: u32 = 0x011d_d958;

/// A body's dynamic mass, or the `float` at `0101712c` without a body.
fn body_mass(e: &mut Engine, body: u32) -> u32 {
    if body != 0 {
        x87_store32(engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_ab20,
            crate::env::shape::dynamic_mass(e, crate::word_as(body))
        ))
    } else {
        x87_quiet_bits(e.global::<u32>(MISSING_BODY_MASS))
    }
}

/// Whether the body's object is of kind 0x19.
fn casing_body(e: &mut Engine, body: u32) -> bool {
    e.with_stack(4, |e, out| {
        let object = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, crate::word_as(body), crate::word_as(out))
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x0043_b4d0,
            crate::havok::filter::layer_of(e, crate::word_as(object))
        )
        .into_ret()
        .u32()
            == 0x19
    })
}

/// A sound handle for `sound` (by its numeric id, `flags`) assigned to the
/// handle at `handle`.
fn handle_by_id(e: &mut Engine, handle: u32, sound: u32, flags: u32) {
    e.with_stack(0xc, |e, temporary| {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let made = e
            .call(GET_SOUND_HANDLE_BY_ID, &args![audio, temporary, id, flags])
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(made)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
}

/// Plays the handle at `handle` at the collision's position with the
/// attenuation and frequency computed for it, priority 0xFF.
fn play_at(e: &mut Engine, handle: u32, collision: u32, attenuation: u32, frequency: u32) {
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_9030,
        crate::bs_audio::handle::set_priority(e, crate::word_as(handle), crate::word_as(0xffu32))
    );
    let [x, y, z] = [0, 4, 8].map(|offset| x87_quiet_bits(e.mem.u32(collision + offset)));
    e.call(SOUND_SET_POSITION, &args![handle, x, y, z]);
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_89b0,
        crate::bs_audio::handle::set_static_attenuation(
            e,
            crate::word_as(handle),
            crate::word_as(attenuation & 0xffff)
        )
    );
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8a90,
        crate::bs_audio::handle::set_mod_frequency(
            e,
            crate::word_as(handle),
            crate::word_as(x87_quiet_bits(frequency))
        )
    );
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
}

// Typed from 00837550
/// `ImpactMixer::PlayCollisionSound` (engine map; cdecl). The collision
/// record holds the position (+0, three floats), the strength (+0xC), the
/// two materials (+0x14, +0x15, signed bytes), a key (+0x18) and the two
/// bodies (+0x1C, +0x20). Nothing for a body colliding with itself.
/// Otherwise, timed (the function-local timer at `011ddd24`, under a TLS
/// setting guard 0xB): each side's sound is `GetSoundForType(material, its
/// body's mass, strength)`, or, when a body is a casing (kind 0x19), a
/// casing sound by the larger mass (shotgun below 1.0, pistol when
/// `0040eb10(mass, 2.0, 0.25)` answers, else rifle; flag 0x80). Unless neither sound is within
/// hearing, or the key collided less than the interval setting ago (the
/// times map `011dd948`, which then records now), each sound (not for two
/// material-7 sides) is played at the position with the static attenuation
/// `(1 - min(strength / 400, 1)) * 3000` (truncated) and the frequency 1.0
/// below 1500, else `(attenuation - 4500) / -3000`. The position is kept
/// (`011dd958`) and map entries older than four intervals are dropped (all
/// of them after 0x100 steps).
pub fn impact_mixer_play_collision_sound(e: &mut Engine, collision: u32) {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0xbu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(0x234u32)
            )
        );
        let first_body = e.mem.u32(collision + 0x1c);
        if first_body == e.mem.u32(collision + 0x20) && first_body != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0040_4ee0,
                crate::scene::helpers::scope_leave(e, crate::word_as(guard))
            );
            return;
        }
        if e.global::<u32>(COLLISION_TIMER_GUARD) & 1 == 0 {
            let flags = e.global::<u32>(COLLISION_TIMER_GUARD);
            e.set_global(COLLISION_TIMER_GUARD, flags | 1);
            typed_call!(
                crate::forms::FAMILY,
                0x0044_fae0,
                crate::forms::lifecycle::initialize_critical_section_construct(
                    e,
                    crate::word_as(COLLISION_TIMER)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_658f,
                crate::crt::runtime::atexit(e, crate::word_as(TIMER_DESTRUCT_AT_EXIT))
            );
        }
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_38a0,
            crate::game_update::tes_helpers::enter_lock(
                e,
                crate::word_as(COLLISION_TIMER),
                crate::word_as(COLLISION_TIMER_NAME)
            )
        );
        collision_sound_body(e, collision);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

/// `PlayCollisionSound` once the guard is set and the timer started; it
/// stops the timer on every way out.
fn collision_sound_body(e: &mut Engine, collision: u32) {
    let strength = e.mem.u32(collision + 0xc);
    // Two values the code computes and does not use.
    let _scaled = x87_store32(x87_mul(
        x87_load32(strength),
        e.global::<f64>(SCALE_0107D138),
    ));
    let divided = x87_store32(x87_div(
        x87_load32(strength),
        e.global::<f64>(DIVISOR_010179E0),
    ));
    let first_material = e.mem.i8(collision + 0x14);
    let second_material = e.mem.i8(collision + 0x15);
    let _divided = if first_material == 0x24 && second_material == 6 {
        x87_store32(x87_mul(
            x87_load32(divided),
            e.global::<f64>(FACTOR_0101DB80),
        ))
    } else {
        divided
    };
    let mut flags = 0u32;
    let first_body = e.mem.u32(collision + 0x1c);
    let first_mass = body_mass(e, first_body);
    let second_body = e.mem.u32(collision + 0x20);
    let second_mass = body_mass(e, second_body);
    // The first body is asked first; the second only when the first is not a
    // casing.
    let casing = (first_body != 0 && casing_body(e, first_body))
        || (second_body != 0 && casing_body(e, second_body));
    let first_sound;
    let second_sound;
    if !casing {
        first_sound = typed_call!(
            crate::audio::FAMILY,
            0x0083_9e00,
            crate::audio::impactmixer::impact_mixer_get_sound_for_type(
                e,
                crate::word_as(i32::from(first_material) as u32),
                crate::word_as(f32::from_bits(first_mass)),
                crate::word_as(f32::from_bits(x87_quiet_bits(strength)))
            )
        )
        .into_ret()
        .u32();
        second_sound = typed_call!(
            crate::audio::FAMILY,
            0x0083_9e00,
            crate::audio::impactmixer::impact_mixer_get_sound_for_type(
                e,
                crate::word_as(i32::from(second_material) as u32),
                crate::word_as(f32::from_bits(second_mass)),
                crate::word_as(f32::from_bits(x87_quiet_bits(strength)))
            )
        )
        .into_ret()
        .u32();
    } else {
        flags = 0x80;
        // `FLD first; FLD second; FCOMPP; TEST AH,5; JP`: the first when
        // the second is below it, else the second.
        let mass = if x87_load32(second_mass) < x87_load32(first_mass) {
            first_mass
        } else {
            second_mass
        };
        first_sound = if x87_load32(mass) < e.global::<f64>(ONE_DOUBLE) {
            sound(e, CASING_SHOTGUN)
        } else {
            let first_limit = x87_quiet_bits(e.global::<u32>(CASING_LIMIT_010162C0));
            let second_limit = x87_quiet_bits(e.global::<u32>(CASING_LIMIT_0101622C));
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_eb10,
                crate::forms::run_0040ea20::fn_0040eb10(
                    e,
                    crate::word_as(mass),
                    crate::word_as(first_limit),
                    crate::word_as(second_limit)
                )
            )
            .into_ret()
            .bool()
            {
                sound(e, CASING_PISTOL)
            } else {
                sound(e, CASING_RIFLE)
            }
        };
        second_sound = 0;
    }
    let position = [0, 4, 8].map(|offset| e.mem.u32(collision + offset));
    let audible = |e: &mut Engine, sound: u32| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_eca0,
            crate::main_unit::resource_management::in_hearing_range(
                e,
                crate::word_as(sound),
                crate::word_as(position[0]),
                crate::word_as(position[1]),
                crate::word_as(position[2]),
                crate::word_as(1.0f32.to_bits())
            )
        )
        .into_ret()
        .bool()
    };
    if !audible(e, first_sound) && !audible(e, second_sound) {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_38c0,
            crate::game_update::tes_helpers::leave_lock(e, crate::word_as(COLLISION_TIMER))
        );
        return;
    }
    let stopped = e.with_stack(0x18, |e, handles| {
        let first_handle = handles.addr();
        let second_handle = handles.addr() + 0xc;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(first_handle))
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(second_handle))
        );
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
        )
        .into_ret()
        .u32();
        let recent = e.with_stack(4, |e, last| {
            let key = e.mem.u32(collision + 0x18);
            if !typed_call!(
                crate::dispatch::FAMILY,
                0x0085_3130,
                crate::dispatch::refs::map_lookup(
                    e,
                    crate::word_as(COLLISION_TIMES),
                    crate::word_as(key),
                    crate::word_as(last)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
            let since = now.wrapping_sub(e.mem.u32(last.addr()));
            let interval = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(COLLISION_INTERVAL))
            )
            .into_ret()
            .u32();
            since < e.mem.u32(interval)
        });
        if recent {
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_38c0,
                crate::game_update::tes_helpers::leave_lock(e, crate::word_as(COLLISION_TIMER))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(second_handle))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(first_handle))
            );
            return true;
        }
        let key = e.mem.u32(collision + 0x18);
        typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(COLLISION_TIMES),
                crate::word_as(key),
                crate::word_as(now)
            )
        );
        let both_soft =
            |e: &Engine| e.mem.i8(collision + 0x14) == 7 && e.mem.i8(collision + 0x15) == 7;
        if first_sound != 0 && !both_soft(e) {
            handle_by_id(e, first_handle, first_sound, flags | 2 | 0x100 | 0x4000);
        }
        if second_sound != 0 && !both_soft(e) {
            handle_by_id(e, second_handle, second_sound, flags | 2 | 0x100 | 0x4000);
        }
        let divisor = e.global::<f64>(STRENGTH_DIVISOR_0106B178);
        let one = e.global::<f64>(ONE_DOUBLE);
        let ratio = x87_div(x87_load32(e.mem.u32(collision + 0xc)), divisor);
        // `FCOMP 1.0; TEST AH,0x41; JNZ`: 1.0 only when strictly above.
        let clamped = if ratio > one {
            1.0
        } else {
            x87_div(x87_load32(e.mem.u32(collision + 0xc)), divisor)
        };
        let scaled = x87_mul(
            x87_sub(1.0, clamped),
            e.global::<f64>(ATTENUATION_SCALE_0102ED48),
        );
        let attenuation = x87_fistp64_chop(X87Ext::from(scaled)) as u32;
        let frequency = if attenuation < 0x5dc {
            1.0
        } else {
            x87_div(
                x87_sub(
                    f64::from(attenuation),
                    e.global::<f64>(FREQUENCY_OFFSET_0107D0F8),
                ),
                e.global::<f64>(FREQUENCY_DIVISOR_0107D0F0),
            )
        };
        let frequency = x87_store32(frequency);
        if first_sound != 0 {
            play_at(e, first_handle, collision, attenuation, frequency);
        }
        if second_sound != 0 {
            play_at(e, second_handle, collision, attenuation, frequency);
        }
        for (index, word) in position.iter().enumerate() {
            e.mem
                .set_u32(LAST_COLLISION_POSITION + 4 * index as u32, *word);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(second_handle))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(first_handle))
        );
        false
    });
    if stopped {
        return;
    }
    let interval = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(COLLISION_INTERVAL))
    )
    .into_ret()
    .u32();
    let limit = e.mem.u32(interval) << 2;
    e.with_stack(0xc, |e, locals| {
        let position = locals.addr();
        let key = position + 4;
        let value = position + 8;
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(COLLISION_TIMES))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(position, first);
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
        )
        .into_ret()
        .u32();
        let mut steps = 0u32;
        while e.mem.u32(position) != 0 {
            steps += 1;
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(COLLISION_TIMES),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            if now.wrapping_sub(e.mem.u32(value)) as i32 > limit as i32 {
                let old = e.mem.u32(key);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0040_5430,
                    crate::ai::combat_threat_map::remove_at(
                        e,
                        crate::word_as(COLLISION_TIMES),
                        crate::word_as(old)
                    )
                );
                let first = typed_call!(
                    crate::scene::FAMILY,
                    0x004b_9ba0,
                    crate::scene::maths::map_first(e, crate::word_as(COLLISION_TIMES))
                )
                .into_ret()
                .u32();
                e.mem.set_u32(position, first);
            }
            if steps > 0x100 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0043_8af0,
                    crate::forms::shared_queries::clear_buckets(e, crate::word_as(COLLISION_TIMES))
                );
                e.mem.set_u32(position, 0);
            }
        }
    });
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(COLLISION_TIMER))
    );
}

/// The 20 sound records of 0x24 bytes (`011dd9e8`): two sound handles (+0,
/// +0xC), the actor (+0x18), the time (+0x1C) and the squared distance
/// (+0x20).
const SOUND_RECORDS: u32 = 0x011d_d9e8;
/// The listener position `0083ac30` starts from (`011f426c`, three words).
const DEFAULT_SOUND_POSITION: u32 = 0x011f_426c;
/// Thiscall on the player (`tesobjectweap.rs`): `AL`.
const PLAYER_FLAG_00524D10: u32 = 0x0052_4d10;
/// Thiscall on the player: its current cell or location (`run_008d6f10.rs`),
/// and two tests on it (`run_00425fd0.rs`, `tes.rs`).
const PLAYER_PLACE_008D6F30: u32 = 0x008d_6f30;
const PLACE_TEST_00425FD0: u32 = 0x0042_5fd0;
const PLACE_TEST_00454B10: u32 = 0x0045_4b10;
/// `fWeaponInteriorNearVolumeMod`, `fWeaponInteriorFarVolumeMod`,
/// `fWeaponInteriorNearAttenuationMod` and
/// `fWeaponInteriorFarAttenuationMod` (from the static initializers).
const INTERIOR_NEAR_VOLUME: u32 = 0x011d_d008;
const INTERIOR_FAR_VOLUME: u32 = 0x011d_d034;
const INTERIOR_NEAR_ATTENUATION: u32 = 0x011d_d0ac;
const INTERIOR_FAR_ATTENUATION: u32 = 0x011d_cff4;
/// `ItemChange::HasModEffectActive_ov2` (engine map), thiscall (effect),
/// `RET 4`.
const HAS_MOD_EFFECT: u32 = 0x004b_da70;
/// Thiscall on the weapon (word), `RET 4`: its sounds.
const WEAPON_SOUND_00522470: u32 = 0x0052_2470;
const WEAPON_SOUND_005215A0: u32 = 0x0052_15a0;
const WEAPON_SOUND_00522440: u32 = 0x0052_2440;
/// Thiscall on an object: the address of its position (`tes_p2.rs`).
const OBJECT_POSITION: u32 = 0x0045_bb80;
/// Thiscall on the audio instance (out point), `RET 4` (`bsaudio.rs`): the
/// listener position.
const LISTENER_POSITION: u32 = 0x00ad_78e0;
/// The point difference (`multiboundmarkerdata.rs`), thiscall on the first
/// (result, second), `RET 8`.
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// `BSSoundHandle::IsValid`, `Stop` and `SetMinMax` (engine map).
const SOUND_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_STOP: u32 = 0x00ad_88f0;
const SOUND_SET_MIN_MAX: u32 = 0x00ad_8be0;
/// The game time in milliseconds (`tes_p2.rs`).
const GAME_TIME: u32 = 0x0045_7fe0;
/// Thiscall on a sound form: two bytes (`falloutaudio.rs`,
/// `tesobjectcell_p3.rs`).
const SOUND_FIRST_VALUE_0082D660: u32 = 0x0082_d660;
const SOUND_SECOND_VALUE_00553B90: u32 = 0x0055_3b90;
/// `100.0` and `5.0` (`double`).
const HUNDRED_01017A40: u32 = 0x0101_7a40;
const FIVE_01020998: u32 = 0x0102_0998;

/// `00403e20` on a setting, then its value's bits.
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    x87_quiet_bits(e.mem.u32(at))
}

/// The three words at `at`.
fn read_point(e: &Engine, at: u32) -> [u32; 3] {
    [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)]
}

/// Whether the attack sound is the silenced one (`0083ac30`'s byte `[ebp-0x7D]`, from `0x83AD97`
/// on). JIP LN NVSE's G94 (a fix, the row `NV_JIP_GAME_PATCHES`; `PlayAttackSoundHook` at
/// `0x83AD97`) decides it for any actor from the weapon its process holds and that weapon's mods
/// (the exe: only in first person, from the player's): the seam is asked with the actor and
/// answers the byte. Its store of the flags word `0x200000` is left out: the flags are set again
/// before any read. With the word's `FIXES` bit clear: one load, then the exe's test.
#[inline]
fn jip_silenced_attack(e: &mut Engine, actor: u32) -> Option<bool> {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(byte) = e.site(0x0083_ad97, &[actor]) {
            return Some(byte as u8 != 0);
        }
    }
    None
}

/// The mutable state `0083ac30` keeps in its locals.
struct WeaponSound {
    position: [u32; 3],
    near_volume: u32,
    far_volume: u32,
    near_attenuation: u32,
    far_attenuation: u32,
    first_byte: u8,
    second_byte: u8,
}

// Typed from 0083ac30
/// Unnamed in the engine map (cdecl): plays a weapon's sounds for `actor`
/// once the record table is reset (`00839da0`). Inside (the player's place
/// passes `00425fd0` and not `00454b10`) the `fWeaponInterior*` settings
/// scale the volumes and attenuations. With `first_person`, the weapon's
/// `00522470(0)` sound alone is used (flags 0x20181), else its `005215a0`
/// and `00522440` sounds (flags 0x60182 when the player's `00524d10` is
/// clear, else 0x20182), each kept when within hearing from the position of
/// `object` (or the actor's followed object). A record of the 20 at
/// `011dd9e8` is taken (the oldest free one, else the actor's own, else the
/// farthest one beyond this distance for other actors when first person)
/// and its two handles get the sounds (by file name), the followed object,
/// priority 1, the position, the volume and play; outside first person the
/// handles also get min/max distances from the sounds' bytes and the
/// position again.
pub fn fn_0083ac30(e: &mut Engine, weapon: u32, actor: u32, object: u32, first_person: u8) {
    if !engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0083_9da0,
        crate::main_unit::fields::impactmixer_read_mixer_flags(e)
    ) {
        return;
    }
    e.with_stack(0x18, |e, handles| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handles))
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handles.addr() + 0xc))
        );
        weapon_sound_body(e, weapon, actor, object, first_person);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handles.addr() + 0xc))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handles))
        );
    });
}

/// `0083ac30` between its two local handles' construction and destruction.
fn weapon_sound_body(e: &mut Engine, weapon: u32, actor: u32, object: u32, first_person: u8) {
    let mut state = WeaponSound {
        position: read_point(e, DEFAULT_SOUND_POSITION),
        near_volume: 1.0f32.to_bits(),
        far_volume: 1.0f32.to_bits(),
        near_attenuation: 1.0f32.to_bits(),
        far_attenuation: 1.0f32.to_bits(),
        first_byte: 0,
        second_byte: 0,
    };
    let mut single = false;
    let player = e.global::<u32>(PLAYER);
    let player_clear = !typed_call!(
        crate::forms::FAMILY,
        0x0052_4d10,
        crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
    )
    .into_ret()
    .bool();
    let mut modded = false;
    e.with_stack(0xc, |e, local| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local));
    });
    let player = e.global::<u32>(PLAYER);
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32()
        != 0
    {
        let player = e.global::<u32>(PLAYER);
        let place = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(place))
        )
        .into_ret()
        .bool()
        {
            let player = e.global::<u32>(PLAYER);
            let place = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            )
            .into_ret()
            .u32();
            if !typed_call!(
                crate::game_update::FAMILY,
                0x0045_4b10,
                crate::game_update::tes_cells::shows_sky(e, crate::word_as(place))
            )
            .into_ret()
            .bool()
            {
                state.near_volume = setting_bits(e, INTERIOR_NEAR_VOLUME);
                state.far_volume = setting_bits(e, INTERIOR_FAR_VOLUME);
                state.near_attenuation = setting_bits(e, INTERIOR_NEAR_ATTENUATION);
                state.far_attenuation = setting_bits(e, INTERIOR_FAR_ATTENUATION);
            }
        }
    }
    if let Some(silenced) = jip_silenced_attack(e, actor) {
        modded = silenced;
    } else if first_person != 0 {
        let player = e.global::<u32>(PLAYER);
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            if e.vcall(process, 0x148, &args![]).u32() != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                let item = e.vcall(process, 0x148, &args![]).u32();
                if item != 0
                    && (e.call(HAS_MOD_EFFECT, &args![item, 0xbu32]).bool()
                        || e.call(HAS_MOD_EFFECT, &args![item, 0x10u32]).bool())
                {
                    modded = true;
                }
            }
        }
    }
    if weapon == 0 {
        return;
    }
    if first_person != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0052_2470,
            crate::forms::unplaced_a_005::weapons::word_224_or_248(
                e,
                crate::word_as(weapon),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32()
            != 0
    {
        single = true;
    }
    let flags = if single {
        0x0002_0181u32
    } else if first_person != 0 && player_clear {
        0x0006_0182
    } else {
        0x0002_0182
    };
    if first_person == 0 && object != 0 {
        let at = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        state.position = read_point(e, at);
    } else if e.vcall(actor, 0x1d0, &args![]).u32() != 0 {
        let followed = e.vcall(actor, 0x1d0, &args![]).u32();
        let at = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(followed))
        )
        .into_ret()
        .u32();
        state.position = read_point(e, at);
    }
    let modded = u32::from(modded);
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_15a0,
        crate::forms::unplaced_a_005::weapons::word_21c_or_240(
            e,
            crate::word_as(weapon),
            crate::word_as(modded)
        )
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let mut first_sound;
    let mut second_sound = 0u32;
    if single {
        first_sound = typed_call!(
            crate::forms::FAMILY,
            0x0052_2470,
            crate::forms::unplaced_a_005::weapons::word_224_or_248(
                e,
                crate::word_as(weapon),
                crate::word_as(modded)
            )
        )
        .into_ret()
        .u32();
    } else {
        first_sound = typed_call!(
            crate::forms::FAMILY,
            0x0052_15a0,
            crate::forms::unplaced_a_005::weapons::word_21c_or_240(
                e,
                crate::word_as(weapon),
                crate::word_as(modded)
            )
        )
        .into_ret()
        .u32();
        second_sound = typed_call!(
            crate::forms::FAMILY,
            0x0052_2440,
            crate::forms::unplaced_a_005::weapons::word_220_or_244(
                e,
                crate::word_as(weapon),
                crate::word_as(modded)
            )
        )
        .into_ret()
        .u32();
    }
    let [x, y, z] = state.position;
    let first_heard = typed_call!(
        crate::main_unit::FAMILY,
        0x0082_eca0,
        crate::main_unit::resource_management::in_hearing_range(
            e,
            crate::word_as(first_sound),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            crate::word_as(x87_quiet_bits(state.near_attenuation))
        )
    )
    .into_ret()
    .bool();
    let second_heard = typed_call!(
        crate::main_unit::FAMILY,
        0x0082_eca0,
        crate::main_unit::resource_management::in_hearing_range(
            e,
            crate::word_as(second_sound),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            crate::word_as(x87_quiet_bits(state.far_attenuation))
        )
    )
    .into_ret()
    .bool();
    if !first_heard && !second_heard {
        return;
    }
    if !first_heard {
        first_sound = 0;
    }
    if !second_heard {
        second_sound = 0;
    }
    let distance = e.with_stack(0x18, |e, locals| {
        let listener = locals.addr();
        let difference = locals.addr() + 0xc;
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let at = e.call(LISTENER_POSITION, &args![audio, listener]).u32();
        e.with_stack(0xc, |e, position| {
            for (index, word) in state.position.iter().enumerate() {
                e.mem.set_u32(position.addr() + 4 * index as u32, *word);
            }
            let result = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(position),
                    crate::word_as(difference),
                    crate::word_as(at)
                )
            )
            .addr();
            let [dx, dy, dz] = read_point(e, result);
            let square = |word: u32| x87_mul(x87_load32(word), x87_m32(word));
            let sum = x87_add(x87_add(square(dx), square(dy)), square(dz));
            x87_store32(sum)
        })
    });
    let record = choose_record(e, actor, first_person, distance);
    if record == 0 {
        return;
    }
    if first_sound != 0 {
        e.call(SOUND_SET_VOLUME, &args![record, 0.0f32.to_bits()]);
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(record))
        );
        handle_by_name(e, record, first_sound, flags);
        state.first_byte = typed_call!(
            crate::main_unit::FAMILY,
            0x0082_d660,
            crate::main_unit::records::get_tes_sound_i_min(e, crate::word_as(first_sound))
        )
        .into_ret()
        .u8();
        state.second_byte = typed_call!(
            crate::game_update::FAMILY,
            0x0055_3b90,
            crate::game_update::cells::sound_range(e, crate::word_as(first_sound))
        )
        .into_ret()
        .u8();
    }
    if second_sound != 0 {
        e.call(SOUND_SET_VOLUME, &args![record + 0xc, 0.0f32.to_bits()]);
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(record + 0xc))
        );
        handle_by_name(e, record + 0xc, second_sound, flags);
        // The two bytes of the second sound are read and not used.
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_d660,
            crate::main_unit::records::get_tes_sound_i_min(e, crate::word_as(second_sound))
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0055_3b90,
            crate::game_update::cells::sound_range(e, crate::word_as(second_sound))
        );
    }
    if first_person == 0 && object != 0 {
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(record),
                crate::word_as(object)
            )
        );
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(record + 0xc),
                crate::word_as(object)
            )
        );
    } else if e.vcall(actor, 0x1d0, &args![]).u32() != 0 && (first_person == 0 || !player_clear) {
        let followed = e.vcall(actor, 0x1d0, &args![]).u32();
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(record),
                crate::word_as(followed)
            )
        );
        let followed = e.vcall(actor, 0x1d0, &args![]).u32();
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(record + 0xc),
                crate::word_as(followed)
            )
        );
    }
    let position = state.position.map(x87_quiet_bits);
    for (handle, sound, volume) in [
        (record, first_sound, state.near_volume),
        (record + 0xc, second_sound, state.far_volume),
    ] {
        if sound != 0 {
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_9030,
                crate::bs_audio::handle::set_priority(
                    e,
                    crate::word_as(handle),
                    crate::word_as(1u32)
                )
            );
            e.call(
                SOUND_SET_POSITION,
                &args![handle, position[0], position[1], position[2]],
            );
            e.call(SOUND_SET_VOLUME, &args![handle, x87_quiet_bits(volume)]);
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
            );
        }
    }
    if single {
        return;
    }
    let hundred = e.global::<f64>(HUNDRED_01017A40);
    let five = e.global::<f64>(FIVE_01020998);
    for handle in [record, record + 0xc] {
        let maximum = x87_store32(x87_mul(
            x87_mul(
                f64::from(state.second_byte),
                x87_m32(state.near_attenuation),
            ),
            hundred,
        ));
        let minimum = x87_store32(x87_mul(f64::from(state.first_byte), five));
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8be0,
            crate::bs_audio::handle::set_min_max(
                e,
                crate::word_as(handle),
                crate::word_as(x87_quiet_bits(minimum)),
                crate::word_as(x87_quiet_bits(maximum))
            )
        );
    }
    for handle in [record, record + 0xc] {
        e.call(
            SOUND_SET_POSITION,
            &args![handle, position[0], position[1], position[2]],
        );
    }
}

/// A sound handle for `sound` by its file name (`flags`, the sound)
/// assigned to the handle at `handle`.
fn handle_by_name(e: &mut Engine, handle: u32, sound: u32, flags: u32) {
    e.with_stack(0xc, |e, temporary| {
        let name = typed_call!(
            crate::dispatch::FAMILY,
            0x0051_1840,
            crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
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
        let made = e
            .call(
                GET_SOUND_HANDLE_BY_FILENAME,
                &args![audio, temporary, name, flags, sound],
            )
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(made)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
}

/// `0083ac30`'s record choice: walks the 20 records (stopping at the
/// actor's own one outside first person), keeping the actor's own, the
/// oldest (lowest time, the last of equals), and in first person the
/// farthest of the other actors' records beyond `distance`. The oldest is
/// taken when its first handle is not valid (actor, time, distance set),
/// else the actor's own (time and distance), else the farthest (actor,
/// time, distance). 0 when none.
fn choose_record(e: &mut Engine, actor: u32, first_person: u8, distance: u32) -> u32 {
    let mut own = 0u32;
    let mut oldest = 0u32;
    let mut farthest = 0u32;
    for index in 0..0x14u32 {
        let record = SOUND_RECORDS + index * 0x24;
        if e.mem.u32(record + 0x18) == actor {
            own = record;
            if first_person == 0 {
                break;
            }
        }
        if oldest == 0 || e.mem.u32(record + 0x1c) <= e.mem.u32(oldest + 0x1c) {
            oldest = record;
        }
        if first_person == 0 || e.mem.u32(record + 0x18) == e.global::<u32>(PLAYER) {
            continue;
        }
        if farthest == 0 {
            farthest = record;
        } else {
            let here = x87_load32(e.mem.u32(record + 0x20));
            if here > x87_load32(e.mem.u32(farthest + 0x20)) && here > x87_load32(distance) {
                farthest = record;
            }
        }
    }
    let mut valid = true;
    if oldest != 0 {
        valid = typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(oldest))
        )
        .into_ret()
        .bool();
    }
    if oldest != 0 && !valid {
        e.mem.set_u32(oldest + 0x18, actor);
        let now = typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
        .into_ret()
        .u32();
        e.mem.set_u32(oldest + 0x1c, now);
        e.mem.set_u32(oldest + 0x20, x87_quiet_bits(distance));
        return oldest;
    }
    if own != 0 {
        let now = typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
        .into_ret()
        .u32();
        e.mem.set_u32(own + 0x1c, now);
        e.mem.set_u32(own + 0x20, x87_quiet_bits(distance));
        return own;
    }
    if farthest != 0 {
        e.mem.set_u32(farthest + 0x18, actor);
        let now = typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
        .into_ret()
        .u32();
        e.mem.set_u32(farthest + 0x1c, now);
        e.mem.set_u32(farthest + 0x20, x87_quiet_bits(distance));
        return farthest;
    }
    0
}

/// The `TES` object (`011dea10`) and its methods: the interior cell
/// (`005f36f0`, engine map `ActorMover::GetPreferredMoveMode` on folded
/// code) and `TES::GetWorldSpace` (`004fd3e0`).
const TES: u32 = 0x011d_ea10;
const TES_INTERIOR_CELL: u32 = 0x005f_36f0;
const TES_GET_WORLD_SPACE: u32 = 0x004f_d3e0;
/// `TESDataHandler::GetCellFromWorldCoord` (engine map), thiscall (x, y,
/// world space, word), `RET 0x10`.
const GET_CELL_FROM_WORLD_COORD: u32 = 0x0046_1bc0;
/// Thiscall on a cell (`tes.rs`): `AL`.
const CELL_TEST_004518E0: u32 = 0x0045_18e0;
/// Thiscall on the actor (`tesconditionfunctions.rs`): `AL`.
const ACTOR_TEST_005A2030: u32 = 0x005a_2030;
/// `TESObjectREFR::GetRelevantWaterHeight` (engine map): `ST0`.
const GET_RELEVANT_WATER_HEIGHT: u32 = 0x0057_b0a0;
/// `TESObjectCELL::GetLand`, `TESObjectLAND::GetCoordData` (thiscall
/// (data, point, word), `RET 0xC`), the land texture lookup (`tesland.rs`,
/// thiscall (byte, word), `RET 8`), its material (`00541570`) and
/// `TESObjectCELL::GetLandHeight` (thiscall (point, out float), `RET 8`).
const CELL_GET_LAND: u32 = 0x0054_6fb0;
const LAND_COORD_DATA_CONSTRUCT: u32 = 0x0053_a510;
const LAND_GET_COORD_DATA: u32 = 0x0053_b550;
const LAND_TEXTURE_AT: u32 = 0x0053_a630;
const LAND_TEXTURE_MATERIAL: u32 = 0x0054_1570;
const CELL_GET_LAND_HEIGHT: u32 = 0x0055_47c0;
/// `RandomFloat` (engine map), cdecl (low, high): `ST0`.
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// The random volume's range top (`0101e2bc`, `0.1`) and the volume it is
/// taken from (`0107d1b8`, `0.95`).
const VOLUME_SPREAD_0101E2BC: u32 = 0x0101_e2bc;
const VOLUME_BASE_0107D1B8: u32 = 0x0107_d1b8;
/// `"FSTBabyLand"`.
const BABY_LAND: u32 = 0x0107_d1c0;
/// The landing sounds: entry 8 of each footstep material row.
const LANDING_SOUNDS: u32 = 0x011d_d670;

/// The world cell under `(x, y)` (the data handler, in the current world
/// space).
fn world_cell(e: &mut Engine, x: u32, y: u32) -> u32 {
    let tes = e.global::<u32>(TES);
    let world = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    let handler = e.global::<u32>(DATA_HANDLER);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_1bc0,
        crate::forms::operations::tes_data_handler_get_cell_from_world_coord(
            e,
            crate::word_as(handler),
            crate::word_as(x87_quiet_bits(x)),
            crate::word_as(x87_quiet_bits(y)),
            crate::word_as(world),
            crate::word_as(0u32)
        )
    )
    .addr()
}

/// The material of the land under `point` (the cell's land, its coordinate
/// data, the texture there), and the land height there into `point`'s z
/// when the cell has one. `material` is kept without a texture.
fn land_material(e: &mut Engine, cell: u32, point: u32, material: u32) -> u32 {
    let mut material = material;
    // The land coordinate data is 0x50 bytes (0053b550 fills it up to +0x4d); the height
    // follows it rather than sitting on its +0x40 word.
    e.with_stack(0x54, |e, data| {
        let data = data.addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_a510,
            crate::cell_refs::reference_lifecycle::coord_data_construct(e, crate::word_as(data))
        );
        let land = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_b550,
            crate::cell_refs::world_terrain::get_coord_data(
                e,
                crate::word_as(land),
                crate::word_as(data),
                crate::word_as(point),
                crate::word_as(1u32)
            )
        );
        let byte = u32::from(e.mem.u8(data + 0x18));
        let word = u32::from(e.mem.u16(data + 0x3c));
        let land = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr();
        let texture = typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_a630,
            crate::cell_refs::world_terrain::dominant_texture(
                e,
                crate::word_as(land),
                crate::word_as(byte),
                crate::word_as(word)
            )
        )
        .into_ret()
        .u32();
        if texture == 0 {
            return;
        }
        let height = data + 0x50;
        e.mem.set_u32(height, 0.0f32.to_bits());
        material = typed_call!(
            crate::forms::FAMILY,
            0x0054_1570,
            crate::forms::fallout_shared::byte_1c(e, crate::word_as(texture))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_47c0,
            crate::cell_refs::methods::tes_object_cell_get_land_height(
                e,
                crate::word_as(cell),
                crate::word_as(point),
                crate::word_as(height)
            )
        )
        .into_ret()
        .bool()
        {
            let value = x87_quiet_bits(e.mem.u32(height));
            e.mem.set_u32(point + 8, value);
        }
    });
    material
}

/// The landing and jumping volume: `0.95 - RandomFloat(0.0, 0.1)`.
fn random_volume(e: &mut Engine) -> u32 {
    let spread = x87_quiet_bits(e.global::<u32>(VOLUME_SPREAD_0101E2BC));
    let random = typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(
            e,
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(spread)
        )
    )
    .into_ret()
    .f64();
    x87_store32(x87_sub(e.global::<f64>(VOLUME_BASE_0107D1B8), random))
}

// Typed from 008391b0
/// `ImpactMixer::PlayJumpLand` (engine map; cdecl): for an actor (vtable
/// +0x100), the landing sound of `material` (row of `0083a910(material)`,
/// entry 8), with material 8 (water) when the actor's feet are below the
/// water height of its cell (the interior cell, or the world cell under
/// it, when that cell passes the `00425fd0`/`004518e0` tests and the actor
/// fails `005a2030`), and for material 0x24 outside interiors the land
/// texture's material (and height) under it; `"FSTBabyLand"` for the player
/// when `008397d0` answers. For the player outside third person (the
/// player's `00524d10` clear) the sound is flat (flags 0x4109), else
/// positioned at the actor and following it (flags 0x410A) when within
/// hearing; volume `0.95 - RandomFloat(0.0, 0.1)`. The code's second
/// sound is never set (always 0); its branches are kept.
pub fn impact_mixer_play_jump_land(e: &mut Engine, actor: u32, material: u32) {
    e.with_stack(0xc, |e, handle| {
        let handle = handle.addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        jump_land_body(e, actor, material, handle);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// `PlayJumpLand` between its handle's construction and destruction.
fn jump_land_body(e: &mut Engine, actor: u32, material: u32, handle: u32) {
    let mut material = material;
    let second_sound = 0u32;
    e.with_stack(0xc, |e, point| {
        let point = point.addr();
        let at = e.vcall(actor, 0x1f4, &args![]).u32();
        for word in 0..3 {
            let value = e.mem.u32(at + 4 * word);
            e.mem.set_u32(point + 4 * word, value);
        }
        let tes = e.global::<u32>(TES);
        let mut cell = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(tes))
        )
        .into_ret()
        .u32();
        if !e.vcall(actor, 0x100, &args![]).bool() {
            return;
        }
        if cell == 0 {
            cell = world_cell(e, e.mem.u32(point), e.mem.u32(point + 4));
        }
        if e.vcall(actor, 0x100, &args![]).bool() && cell != 0 {
            let go = if typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_18e0,
                    crate::scene::frame::cell_has_water(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
                    || !typed_call!(
                        crate::game_update::FAMILY,
                        0x0042_5fd0,
                        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .bool()
            } else {
                !typed_call!(
                    crate::game_update::FAMILY,
                    0x0042_5fd0,
                    crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
            };
            if go
                && !typed_call!(
                    crate::dispatch::FAMILY,
                    0x005a_2030,
                    crate::dispatch::refs::byte_14d(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
            {
                let water = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_b0a0,
                    crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(
                        e,
                        crate::word_as(actor)
                    )
                )
                .into_ret()
                .f64();
                // `FLD z; FCOMPP; TEST AH,5; JP`: below the water height.
                if x87_load32(e.mem.u32(point + 8)) < water {
                    material = 8;
                }
            }
        }
        if material == 0x24
            && !typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6fb0,
                crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                    e,
                    crate::word_as(cell)
                )
            )
            .addr()
                != 0
        {
            material = land_material(e, cell, point, material);
        }
        let row = typed_call!(
            crate::audio::FAMILY,
            0x0083_a910,
            crate::audio::impactmixer::fn_0083a910(e, crate::word_as(material as i32))
        )
        .into_ret()
        .u32();
        let mut first_sound = e
            .mem
            .u32(LANDING_SOUNDS.wrapping_add(row.wrapping_mul(0x28)));
        let player = e.global::<u32>(PLAYER);
        if actor == player
            && typed_call!(
                crate::main_unit::FAMILY,
                0x0083_97d0,
                crate::main_unit::fields::impactmixer_read_u8_at_7c6(
                    e,
                    crate::word_as(Ptr::<()>::new(player))
                )
            )
            .into_ret()
            .u8()
                != 0
        {
            first_sound = sound(e, BABY_LAND);
        }
        let player = e.global::<u32>(PLAYER);
        let flat = actor == player
            && !typed_call!(
                crate::forms::FAMILY,
                0x0052_4d10,
                crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
            )
            .into_ret()
            .bool();
        let position = point;
        if flat {
            for sound in [first_sound, second_sound] {
                if sound != 0 {
                    handle_by_id(e, handle, sound, 0x4109);
                    let volume = random_volume(e);
                    e.call(SOUND_SET_VOLUME, &args![handle, volume]);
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
            }
            return;
        }
        let [x, y, z] = read_point(e, position);
        let heard = |e: &mut Engine, sound: u32| {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0082_eca0,
                crate::main_unit::resource_management::in_hearing_range(
                    e,
                    crate::word_as(sound),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(1.0f32.to_bits())
                )
            )
            .into_ret()
            .bool()
        };
        if !heard(e, first_sound) && !heard(e, second_sound) {
            return;
        }
        for sound in [first_sound, second_sound] {
            if sound != 0 {
                handle_by_id(e, handle, sound, 0x410a);
                let [x, y, z] = read_point(e, position).map(x87_quiet_bits);
                e.call(SOUND_SET_POSITION, &args![handle, x, y, z]);
                let followed = e.vcall(actor, 0x1d0, &args![]).u32();
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8f20,
                    crate::bs_audio::handle::set_object_to_follow(
                        e,
                        crate::word_as(handle),
                        crate::word_as(followed)
                    )
                );
                let volume = random_volume(e);
                e.call(SOUND_SET_VOLUME, &args![handle, volume]);
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
            }
        }
    });
}

/// `Interface::IsInMenuMode` (engine map).
const IS_IN_MENU_MODE: u32 = 0x0070_2360;
/// Cdecl, no arguments (`tesobjectweap.rs`): `AL`; halves the footstep
/// distance when set.
const FLAG_00525420: u32 = 0x0052_5420;
/// `2.0` (`double`).
const TWO_01011590: u32 = 0x0101_1590;
/// Thiscall on the audio instance (`baseprocess.rs` on folded code): the
/// listener, whose vtable +0xC gives its position.
const AUDIO_LISTENER: u32 = 0x0044_edb0;
/// The point subtraction in place (`tes.rs`, thiscall (point), `RET 4`)
/// and the point's length (`ST0`).
const POINT_SUBTRACT_IN_PLACE: u32 = 0x0045_78c0;
const POINT_LENGTH: u32 = 0x0045_7990;
/// The type descriptor the creature cast uses (`01183a00`).
const TARGET_TYPE_01183A00: u32 = 0x0118_3a00;
/// `TESCreature::PickCreatureSound` (engine map), thiscall (type), `RET 4`.
const PICK_CREATURE_SOUND: u32 = 0x005f_92d0;
/// The creature jump volume (`010205fc`, `0.98`).
const CREATURE_JUMP_VOLUME: u32 = 0x0102_05fc;
/// `MobileObject::GetCharController` (engine map) and the controller's
/// ground material (`0059bb30` on its +0x410, engine map name on folded
/// code).
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const CONTROLLER_MATERIAL: u32 = 0x0059_bb30;
/// Two actor tests (`actor_p6.rs`; the second is
/// `Actor::IsHeavyBodyArmorWorn`), `AL`.
const ACTOR_TEST_008BA410: u32 = 0x008b_a410;
const IS_HEAVY_BODY_ARMOR_WORN: u32 = 0x008b_a440;
/// The jump power and armor sounds, looked up once (`"FSTJumpPower"`,
/// `"FSTJumpArmor"`).
const JUMP_POWER_SOUND: u32 = 0x011d_d874;
const JUMP_ARMOR_SOUND: u32 = 0x011d_d870;
const JUMP_POWER: u32 = 0x0107_d1a8;
const JUMP_ARMOR: u32 = 0x0107_d198;
/// `Actor::IsRunning` (engine map).
const IS_RUNNING: u32 = 0x0088_4730;
/// The footstep armor sounds, looked up together: power armor left and
/// right, armor left and right, and their editor ids.
const ARMOR_POWER_L_SOUND: u32 = 0x011d_d860;
const ARMOR_POWER_R_SOUND: u32 = 0x011d_d864;
const ARMOR_L_SOUND: u32 = 0x011d_d868;
const ARMOR_R_SOUND: u32 = 0x011d_d86c;
const ARMOR_POWER_R: u32 = 0x0107_d188;
const ARMOR_POWER_L: u32 = 0x0107_d178;
const ARMOR_R: u32 = 0x0107_d16c;
const ARMOR_L: u32 = 0x0107_d160;
/// `fPlayerFootVolume:Audio`.
const PLAYER_FOOT_VOLUME: u32 = 0x011d_d988;
/// `128.0` (`double`): lowers the sound's height.
const HEIGHT_OFFSET_0102E430: u32 = 0x0102_e430;
/// `0.9` (`float`): the random volume's low end.
const VOLUME_LOW_010177E8: u32 = 0x0101_77e8;

/// The ground material of a jump without a creature: water (8) when
/// `water`, else the character controller's, else the land texture's (when
/// `land_first` and the controller's is 0x24), with the land height there.
fn jump_material(e: &mut Engine, reference: u32, cell: u32, water: bool, point: u32) -> u32 {
    let controller_material = |e: &mut Engine| -> Option<u32> {
        if reference == 0 {
            return None;
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(reference))
        )
        .into_ret()
        .u32()
            == 0
        {
            return None;
        }
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        Some(
            typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(controller + 0x410)
                )
            )
            .into_ret()
            .u32(),
        )
    };
    let tes = e.global::<u32>(TES);
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    )
    .into_ret()
    .u32()
        == 0
        && cell != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr()
            != 0
    {
        let mut material = 0u32;
        // The land coordinate data is 0x50 bytes: 0053b550 fills it up to the bytes at +0x4c and
        // +0x4d. The height is its own local after it (the exe: data at EBP-0x8c, height at
        // EBP-0x94 in 008391b0).
        e.with_stack(0x54, |e, data| {
            let data = data.addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_a510,
                crate::cell_refs::reference_lifecycle::coord_data_construct(
                    e,
                    crate::word_as(data)
                )
            );
            let land = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6fb0,
                crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                    e,
                    crate::word_as(cell)
                )
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_b550,
                crate::cell_refs::world_terrain::get_coord_data(
                    e,
                    crate::word_as(land),
                    crate::word_as(data),
                    crate::word_as(point),
                    crate::word_as(1u32)
                )
            );
            let byte = u32::from(e.mem.u8(data + 0x18));
            let word = u32::from(e.mem.u16(data + 0x3c));
            let land = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6fb0,
                crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                    e,
                    crate::word_as(cell)
                )
            )
            .addr();
            let texture = typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_a630,
                crate::cell_refs::world_terrain::dominant_texture(
                    e,
                    crate::word_as(land),
                    crate::word_as(byte),
                    crate::word_as(word)
                )
            )
            .into_ret()
            .u32();
            let height = data + 0x50;
            e.mem.set_u32(height, 0.0f32.to_bits());
            if water {
                material = 8;
                return;
            }
            if reference != 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0093_06d0,
                    crate::ai::mobile_object::char_controller(e, crate::word_as(reference))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let controller = typed_call!(
                    crate::ai::FAMILY,
                    0x0093_06d0,
                    crate::ai::mobile_object::char_controller(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0059_bb30,
                    crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                        e,
                        crate::word_as(controller + 0x410)
                    )
                )
                .into_ret()
                .u32()
                    != 0x24
                {
                    let controller = typed_call!(
                        crate::ai::FAMILY,
                        0x0093_06d0,
                        crate::ai::mobile_object::char_controller(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .u32();
                    material = typed_call!(
                        crate::forms::FAMILY,
                        0x0059_bb30,
                        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                            e,
                            crate::word_as(controller + 0x410)
                        )
                    )
                    .into_ret()
                    .u32();
                    return;
                }
            }
            if texture != 0 {
                material = typed_call!(
                    crate::forms::FAMILY,
                    0x0054_1570,
                    crate::forms::fallout_shared::byte_1c(e, crate::word_as(texture))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_47c0,
                    crate::cell_refs::methods::tes_object_cell_get_land_height(
                        e,
                        crate::word_as(cell),
                        crate::word_as(point),
                        crate::word_as(height)
                    )
                )
                .into_ret()
                .bool()
                {
                    let value = x87_quiet_bits(e.mem.u32(height));
                    e.mem.set_u32(point + 8, value);
                }
            }
        });
        return material;
    }
    if water {
        return 8;
    }
    controller_material(e).unwrap_or(0)
}

/// `dist <= sound byte * 100` as `FILD; FLD dist; FCOMPP; TEST AH,0x41;
/// JP` tests it (false when unordered).
fn within_reach(e: &mut Engine, sound: u32, distance: u32) -> bool {
    let reach = f64::from(
        typed_call!(
            crate::game_update::FAMILY,
            0x0055_3b90,
            crate::game_update::cells::sound_range(e, crate::word_as(sound))
        )
        .into_ret()
        .u8() as i32
            * 0x64,
    );
    x87_load32(distance) <= reach
}

// Typed from 00838780
/// `ImpactMixer::PlayJump` (engine map; cdecl), under a TLS setting guard
/// (0xB): nothing in menu mode, nor when the actor is farther from the
/// listener than `fMaxFootstepDistance` (halved when `00525420` answers),
/// nor for a non-actor or when the reference's vtable +0x22C (0) answers.
/// A creature (vtable +0x21C) plays its jump sound (`PickCreatureSound`
/// 0x14, by id, flags 0x10A; when within the sound's reach) at its
/// position, following `00acbb70`, at volume 0.98. Others play the ground
/// material's jump sound (footstep entry 9) and, with power armor
/// (`008ba410`) or heavy armor, an extra sound: flat for the player outside
/// third person (flags 0x4109, `fPlayerFootVolume`), else positioned 128
/// units lower, following the actor, when heard and within reach (flags
/// 0x410A; random volumes `RandomFloat(0.9, 1.0)` and `1 -
/// RandomFloat(0.0, 0.1)`). The extra sound read for power armor is the
/// armor one (`011dd870`), as the code reads it.
pub fn impact_mixer_play_jump(e: &mut Engine, actor: u32) {
    movement_sound(e, actor, 0x3ad, None);
}

// Typed from 00837cc0
/// `ImpactMixer::PlayFootstep` (engine map; cdecl): as `PlayJump` (guard
/// line 0x2DF) with these differences: a creature plays its sound of type
/// `step`; the footstep entry is chosen from `step` (above 1 it is lowered
/// by 2; 0 gives entry 1, else 0; with `004997b0` 5 or 4, with the
/// character controller flag (`00838750`) 7 or 6, running 3 or 2); the
/// extra sounds are the power armor (`"FSTArmorPowerL"`/`"FSTArmorPowerR"`)
/// and armor (`"FSTArmorL"`/`"FSTArmorR"`) ones, by side; and there is no
/// hearing test before the positioned sounds.
pub fn impact_mixer_play_footstep(e: &mut Engine, actor: u32, step: u32) {
    movement_sound(e, actor, 0x2df, Some(step));
}

/// The shell `PlayJump` and `PlayFootstep` share: the TLS setting guard
/// (0xB, the source line), nothing in menu mode, the actor's position and
/// the two sound handles around `movement_body`.
fn movement_sound(e: &mut Engine, actor: u32, line: u32, footstep: Option<u32>) {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0xbu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(line)
            )
        );
        if !e.call(IS_IN_MENU_MODE, &args![]).bool() {
            e.with_stack(0x24, |e, locals| {
                let point = locals.addr();
                let first_handle = locals.addr() + 0xc;
                let second_handle = locals.addr() + 0x18;
                let at = e.vcall(actor, 0x1f4, &args![]).u32();
                for word in 0..3 {
                    let value = e.mem.u32(at + 4 * word);
                    e.mem.set_u32(point + 4 * word, value);
                }
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a250,
                    crate::extra_data::access::sound_handle_init(e, crate::word_as(first_handle))
                );
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_a250,
                    crate::extra_data::access::sound_handle_init(e, crate::word_as(second_handle))
                );
                movement_body(e, actor, point, [first_handle, second_handle], footstep);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(second_handle))
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(first_handle))
                );
            });
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

/// `PlayJump` and `PlayFootstep` once their two handles exist (`footstep`
/// is `PlayFootstep`'s step).
fn movement_body(
    e: &mut Engine,
    actor: u32,
    point: u32,
    [first_handle, second_handle]: [u32; 2],
    footstep: Option<u32>,
) {
    let at = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(MAX_FOOTSTEP_DISTANCE))
    )
    .into_ret()
    .u32();
    let mut reach = x87_quiet_bits(e.mem.u32(at));
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    )
    .into_ret()
    .bool()
    {
        reach = x87_store32(x87_div(x87_load32(reach), e.global::<f64>(TWO_01011590)));
    }
    let mut distance = 0.0f32.to_bits();
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(audio))
    )
    .into_ret()
    .u32()
        != 0
    {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let listener = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(audio))
        )
        .into_ret()
        .u32();
        let far = e.with_stack(0xc, |e, offset| {
            let at = e.vcall(listener, 0xc, &args![]).u32();
            for word in 0..3 {
                let value = e.mem.u32(at + 4 * word);
                e.mem.set_u32(offset.addr() + 4 * word, value);
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_78c0,
                crate::cell_refs::tes::fn_004578c0(
                    e,
                    crate::word_as(offset),
                    crate::word_as(point)
                )
            );
            distance = x87_store32(
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(offset))
                )
                .into_ret()
                .f64(),
            );
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(offset))
            )
            .into_ret()
            .f64();
            // `FLD reach; FCOMPP; TEST AH,5; JP`: too far when the reach is
            // below the length.
            x87_load32(reach) < length
        });
        if far {
            return;
        }
    }
    if !e.vcall(actor, 0x100, &args![]).bool() {
        return;
    }
    let reference = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(actor),
            crate::word_as(0u32),
            crate::word_as(SOURCE_TYPE_011841CC),
            crate::word_as(TARGET_TYPE_011846D4),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if e.vcall(reference, 0x22c, &args![0u32]).bool() {
        return;
    }
    if e.vcall(reference, 0x21c, &args![]).bool() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let creature = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                crate::word_as(0u32),
                crate::word_as(SOURCE_TYPE_01183108),
                crate::word_as(TARGET_TYPE_01183A00),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let sound = e
            .call(
                PICK_CREATURE_SOUND,
                &args![creature, footstep.unwrap_or(0x14)],
            )
            .u32();
        if sound != 0 && within_reach(e, sound, distance) {
            handle_by_id(e, first_handle, sound, 0x10a);
        }
        let [x, y, z] = read_point(e, point).map(x87_quiet_bits);
        e.call(SOUND_SET_POSITION, &args![first_handle, x, y, z]);
        if typed_call!(leaf::FAMILY, 0x00ac_bb70, leaf::zero_of_this(e, creature)) != 0 {
            let followed = typed_call!(leaf::FAMILY, 0x00ac_bb70, leaf::zero_of_this(e, creature));
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8f20,
                crate::bs_audio::handle::set_object_to_follow(
                    e,
                    crate::word_as(first_handle),
                    crate::word_as(followed)
                )
            );
        }
        let volume = x87_quiet_bits(e.global::<u32>(CREATURE_JUMP_VOLUME));
        e.call(SOUND_SET_VOLUME, &args![first_handle, volume]);
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(first_handle), crate::word_as(0u32))
        );
        return;
    }
    let tes = e.global::<u32>(TES);
    let mut cell = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    )
    .into_ret()
    .u32();
    if cell == 0 {
        cell = world_cell(e, e.mem.u32(point), e.mem.u32(point + 4));
    }
    let mut water = false;
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x005a_2030,
        crate::dispatch::refs::byte_14d(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
        && cell != 0
    {
        let height = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b0a0,
            crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .f64();
        if x87_load32(e.mem.u32(point + 8)) < height {
            let set = if typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_18e0,
                    crate::scene::frame::cell_has_water(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
                    || !typed_call!(
                        crate::game_update::FAMILY,
                        0x0042_5fd0,
                        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .bool()
            } else {
                !typed_call!(
                    crate::game_update::FAMILY,
                    0x0042_5fd0,
                    crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
            };
            water = set;
        }
    }
    // `PlayJump` computes this flag and does not use it.
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    let flagged = typed_call!(
        crate::main_unit::FAMILY,
        0x0083_8750,
        crate::main_unit::methods::impactmixer_query_flags_test(
            e,
            crate::word_as(Ptr::<()>::new(controller))
        )
    )
    .into_ret()
    .u32()
        != 0;
    let material = jump_material(e, reference, cell, water, point);
    let (entry, side) = match footstep {
        None => (9, 0),
        Some(step) => {
            let step = if (step as i32) > 1 {
                step.wrapping_sub(2)
            } else {
                step
            };
            (footstep_entry(e, reference, step, flagged), step)
        }
    };
    let row = typed_call!(
        crate::audio::FAMILY,
        0x0083_a910,
        crate::audio::impactmixer::fn_0083a910(e, crate::word_as(material as i32))
    )
    .into_ret()
    .u32();
    let first_sound = e
        .mem
        .u32(FOOTSTEP_SOUNDS.wrapping_add(row.wrapping_mul(0x28)) + entry * 4);
    let second_sound = match footstep {
        None => jump_extra_sound(e, reference),
        Some(_) => footstep_extra_sound(e, reference, side),
    };
    let player = e.global::<u32>(PLAYER);
    let flat = actor == player
        && !typed_call!(
            crate::forms::FAMILY,
            0x0052_4d10,
            crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
        )
        .into_ret()
        .bool();
    if flat {
        for (handle, sound) in [(first_handle, first_sound), (second_handle, second_sound)] {
            if sound != 0 {
                handle_by_name(e, handle, sound, 0x4109);
                let volume = setting_bits(e, PLAYER_FOOT_VOLUME);
                e.call(SOUND_SET_VOLUME, &args![handle, volume]);
                typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
            }
        }
        return;
    }
    let [x, y, z] = read_point(e, point);
    let heard = |e: &mut Engine, sound: u32| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_eca0,
            crate::main_unit::resource_management::in_hearing_range(
                e,
                crate::word_as(sound),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                crate::word_as(1.0f32.to_bits())
            )
        )
        .into_ret()
        .bool()
    };
    // `PlayFootstep` has no hearing test here.
    if footstep.is_none() && !heard(e, first_sound) && !heard(e, second_sound) {
        return;
    }
    for (index, (handle, sound)) in [(first_handle, first_sound), (second_handle, second_sound)]
        .into_iter()
        .enumerate()
    {
        if sound == 0 || !within_reach(e, sound, distance) {
            continue;
        }
        handle_by_name(e, handle, sound, 0x410a);
        let lowered = x87_store32(x87_sub(
            x87_load32(e.mem.u32(point + 8)),
            e.global::<f64>(HEIGHT_OFFSET_0102E430),
        ));
        let [x, y] = [e.mem.u32(point), e.mem.u32(point + 4)].map(x87_quiet_bits);
        e.call(SOUND_SET_POSITION, &args![handle, x, y, lowered]);
        if e.vcall(actor, 0x1d0, &args![]).u32() != 0 {
            let followed = e.vcall(actor, 0x1d0, &args![]).u32();
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8f20,
                crate::bs_audio::handle::set_object_to_follow(
                    e,
                    crate::word_as(handle),
                    crate::word_as(followed)
                )
            );
        }
        let volume = if index == 0 {
            let low = x87_quiet_bits(e.global::<u32>(VOLUME_LOW_010177E8));
            x87_store32(
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_6b70,
                    crate::forms::operations::random_float(
                        e,
                        crate::word_as(low),
                        crate::word_as(1.0f32.to_bits())
                    )
                )
                .into_ret()
                .f64(),
            )
        } else {
            let spread = x87_quiet_bits(e.global::<u32>(VOLUME_SPREAD_0101E2BC));
            let random = typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(
                    e,
                    crate::word_as(0.0f32.to_bits()),
                    crate::word_as(spread)
                )
            )
            .into_ret()
            .f64();
            x87_store32(x87_sub(1.0, random))
        };
        e.call(SOUND_SET_VOLUME, &args![handle, volume]);
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
    }
}

/// `PlayFootstep`'s footstep entry for the (lowered) `step`: 1 for step 0,
/// else 0; 5 or 4 when `004997b0` answers, else 7 or 6 with the character
/// controller flag, else 3 or 2 when running.
fn footstep_entry(e: &mut Engine, reference: u32, step: u32, flagged: bool) -> u32 {
    let mut entry = u32::from(step == 0);
    let pick = |base: u32| if step != 0 { base - 1 } else { base };
    if typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
    {
        entry = pick(5);
    } else if flagged {
        entry = pick(7);
    } else if typed_call!(
        crate::ai::FAMILY,
        0x0088_4730,
        crate::ai::actor_core_packages::is_running(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
    {
        entry = pick(3);
    }
    entry
}

/// `PlayJump`'s extra sound: with power armor (`008ba410`) the jump power
/// sound is looked up once but the armor one (`011dd870`) is used; with heavy
/// armor the armor one (looked up once).
fn jump_extra_sound(e: &mut Engine, reference: u32) -> u32 {
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_a410,
        crate::ai::actor_step::power_armor_test(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
    {
        if e.global::<u32>(JUMP_POWER_SOUND) == 0 {
            let found = sound(e, JUMP_POWER);
            e.set_global(JUMP_POWER_SOUND, found);
        }
        return e.global::<u32>(JUMP_ARMOR_SOUND);
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_a440,
        crate::ai::actor_p6::heavy_armor_worn(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
    {
        if e.global::<u32>(JUMP_ARMOR_SOUND) == 0 {
            let found = sound(e, JUMP_ARMOR);
            e.set_global(JUMP_ARMOR_SOUND, found);
        }
        return e.global::<u32>(JUMP_ARMOR_SOUND);
    }
    0
}

/// `PlayFootstep`'s extra sound: the power armor (`008ba410`) or heavy armor
/// left/right pair (both looked up when either is missing), the first of
/// the pair for a non-zero `side`.
fn footstep_extra_sound(e: &mut Engine, reference: u32, side: u32) -> u32 {
    let pair = if typed_call!(
        crate::ai::FAMILY,
        0x008b_a410,
        crate::ai::actor_step::power_armor_test(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
    {
        [
            (ARMOR_POWER_R_SOUND, ARMOR_POWER_R),
            (ARMOR_POWER_L_SOUND, ARMOR_POWER_L),
        ]
    } else if typed_call!(
        crate::ai::FAMILY,
        0x008b_a440,
        crate::ai::actor_p6::heavy_armor_worn(e, crate::word_as(reference))
    )
    .into_ret()
    .bool()
    {
        [(ARMOR_R_SOUND, ARMOR_R), (ARMOR_L_SOUND, ARMOR_L)]
    } else {
        return 0;
    };
    let [(right_slot, right), (left_slot, left)] = pair;
    if e.global::<u32>(left_slot) == 0 || e.global::<u32>(right_slot) == 0 {
        let found = sound(e, right);
        e.set_global(right_slot, found);
        let found = sound(e, left);
        e.set_global(left_slot, found);
    }
    if side != 0 {
        e.global::<u32>(left_slot)
    } else {
        e.global::<u32>(right_slot)
    }
}
/// `BSAudio::GetSoundHandleByName` (engine map; thiscall on the audio instance: result, name,
/// flags; `RET 0xc`).
const GET_SOUND_HANDLE_BY_NAME_00AD7550: u32 = 0x00ad_7550;
/// Thiscall on the weapon form: its block sound form (`005224e0`), and its skill index
/// (`00446390`, -1 for none), as `008397f0` uses them.
const WEAPON_BLOCK_SOUND_005224E0: u32 = 0x0052_24e0;
const WEAPON_INDEX_00446390: u32 = 0x0044_6390;
/// `"WPNBlockHand"` and `"WPNBlockMelee"` (`.rdata`).
const BLOCK_HAND_0107D1DC: u32 = 0x0107_d1dc;
const BLOCK_MELEE_0107D1CC: u32 = 0x0107_d1cc;
/// The `float` minimum (`0040ebd0`) and maximum (`00404010`), cdecl, the result in ST0.
const FLOAT_MIN_0040EBD0: u32 = 0x0040_ebd0;
const FLOAT_MAX_00404010: u32 = 0x0040_4010;

// Typed from 008397f0
/// `ImpactMixer::PlayWeaponBlock` (Xbox PDB; cdecl, nine words: the first and the last are not
/// read, then the weapon form and two positions). A sound handle local (`0041a250`) gets: with a
/// weapon that has a block sound (`005224e0`), the handle `BSAudio::GetSoundHandleByFilename`
/// gives for that sound's file name (`00511840`) with flags `0x182` and the sound; otherwise
/// `GetSoundHandleByName` with `"WPNBlockHand"` when the weapon is null or its `00446390` is -1,
/// `"WPNBlockMelee"` otherwise (each through a temporary handle, assigned by `00418900` and
/// destroyed). The sound is placed at the middle of the two positions, per component
/// `(max - min) / 2.0 + min` on the x87 (`0040ebd0`/`00404010`, results kept as `double`s, the
/// constant at `01011590`), and played (`00ad8830(0)`); the handle is destroyed.
#[allow(clippy::too_many_arguments)]
pub fn impact_mixer_play_weapon_block(
    e: &mut Engine,
    _unused_0: u32,
    weapon: u32,
    first_x: f32,
    first_y: f32,
    first_z: f32,
    second_x: f32,
    second_y: f32,
    second_z: f32,
    _unused_8: u32,
) {
    e.with_stack(0x40, |e, frame| {
        // The exe's locals from EBP - 0x4c.
        let at = |offset: u32| frame.addr() + 0x4c - offset;
        let handle = at(0x18);
        let position = at(0x24);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let block_sound = if weapon != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0052_24e0,
                crate::forms::unplaced_a_005::weapons::word_at_230(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        if weapon != 0 && block_sound != 0 {
            let sound = typed_call!(
                crate::forms::FAMILY,
                0x0052_24e0,
                crate::forms::unplaced_a_005::weapons::word_at_230(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32();
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0052_24e0,
                crate::forms::unplaced_a_005::weapons::word_at_230(e, crate::word_as(weapon))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x0051_1840,
                crate::dispatch::forward::forward_to_member_get_location_name(
                    e,
                    crate::word_as(form)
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
            let temporary = at(0x34);
            let made = e
                .call(
                    GET_SOUND_HANDLE_BY_FILENAME,
                    &args![audio, temporary, name, 0x182u32, sound],
                )
                .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(made)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
        } else {
            let index = if weapon != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6390,
                    crate::cell_refs::methods::modelloader_get_current_weapon(
                        e,
                        crate::word_as(weapon)
                    )
                )
                .into_ret()
                .u32()
            } else {
                0xffff_ffff
            };
            let (name, temporary) = if index == 0xffff_ffff {
                (BLOCK_HAND_0107D1DC, at(0x40))
            } else {
                (BLOCK_MELEE_0107D1CC, at(0x4c))
            };
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            let made = e
                .call(
                    GET_SOUND_HANDLE_BY_NAME_00AD7550,
                    &args![audio, temporary, name, 0x182u32],
                )
                .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(handle),
                    crate::word_as(made)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
            );
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        let two: f64 = e.global(TWO_01011590);
        for (k, (first, second)) in (0u32..).zip([
            (first_x, second_x),
            (first_y, second_y),
            (first_z, second_z),
        ]) {
            let first = x87_quiet_bits(first.to_bits());
            let second = x87_quiet_bits(second.to_bits());
            let low = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(first), crate::word_as(second))
            )
            .into_ret()
            .f64();
            let high = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, crate::word_as(first), crate::word_as(second))
            )
            .into_ret()
            .f64();
            let low_again = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(first), crate::word_as(second))
            )
            .into_ret()
            .f64();
            let middle = x87_add(x87_div(x87_sub(high, low_again), two), low);
            e.mem.set_u32(position + k * 4, x87_store32(middle));
        }
        let words = [0u32, 4, 8].map(|offset| x87_quiet_bits(e.mem.u32(position + offset)));
        e.call(
            SOUND_SET_POSITION,
            &args![handle, words[0], words[1], words[2]],
        );
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0083_74b0, fn_008374b0(u32) -> u32),
        entry!(0x0083_7550, impact_mixer_play_collision_sound(u32)),
        entry!(0x0083_7cc0, impact_mixer_play_footstep(u32, u32)),
        entry!(0x0083_8780, impact_mixer_play_jump(u32)),
        entry!(0x0083_91b0, impact_mixer_play_jump_land(u32, u32)),
        entry!(
            0x0083_97f0,
            impact_mixer_play_weapon_block(u32, u32, f32, f32, f32, f32, f32, f32, u32)
        ),
        entry!(0x0083_9ab0, impact_mixer_init_footsteps()),
        entry!(0x0083_9d30, fn_00839d30()),
        entry!(0x0083_9e00, impact_mixer_get_sound_for_type(u32, f32, f32) -> u32),
        entry!(0x0083_a910, fn_0083a910(i32) -> u32),
        entry!(0x0083_a930, fn_0083a930(u32, u32)),
        entry!(0x0083_ac30, fn_0083ac30(u32, u32, u32, u8)),
    ]
}
