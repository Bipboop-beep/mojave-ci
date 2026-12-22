use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MagicModelHitEffect` (Xbox PDB), 0x3c bytes on both builds (the scalar deleting
    /// destructor frees 0x3c): a `MagicHitEffect` (0x28) and its model.
    pub struct MagicModelHitEffect: 0x3c {
        /// `MagicHitEffect::pTarget` (Xbox PDB): `TESObjectREFR*`.
        0x1C pTarget: u32,
        /// `MagicHitEffect::fAge` (Xbox PDB).
        0x20 fAge: u32,
        /// `MagicHitEffect::bFinished` (Xbox PDB).
        0x24 bFinished: u8,
        /// `bOwnPath` (Xbox PDB).
        0x28 bOwnPath: u8,
        /// `b3rdPerson` (Xbox PDB).
        0x29 b3rdPerson: u8,
        /// `pFilename` (Xbox PDB): `const char*`.
        0x2C pFilename: u32,
        /// `spObject` (Xbox PDB): `NiPointer<NiAVObject>`.
        0x30 spObject: u32,
        /// `spTarget` (Xbox PDB): `NiPointer<NiAVObject>`.
        0x34 spTarget: u32,
        /// `LoadedDataSubBuffer` (Xbox PDB): a `BGSLoadGameSubBuffer`.
        0x38 LoadedDataSubBuffer: u32,
    }
}
/// The model loader (`ModelLoader *`, `011c3b3c`).
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The player (`PlayerCharacter *`, `011dea3c`) and `004eaf60` on it (a byte).
const PLAYER: u32 = 0x011d_ea3c;
const LOOKUP_ARGUMENT_011F36AC: u32 = 0x011f_36ac;
/// `"SpecialIdle_HitEffect"`.
const HIT_EFFECT_IDLE: u32 = 0x0103_bdb8;

/// The controller sequence named `"SpecialIdle_HitEffect"` of the controller manager
/// `manager` (`0047a520`, given a string the code builds and destroys on the stack).
fn hit_effect_sequence(e: &mut Engine, manager: u32) -> u32 {
    e.with_stack(4, |e, string| {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(string),
                crate::word_as(HIT_EFFECT_IDLE)
            )
        )
        .addr();
        let sequence = typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(string))
        );
        sequence
    })
}

/// `BSTempEffect::fLifetime` (+8) and `MagicHitEffect::pEffect` (+0x18), the
/// base's fields this file's layout leaves out.
const LIFETIME: u32 = 0x08;
const EFFECT: u32 = 0x18;
/// The members' offsets: `spObject` (+0x30) and the sub-buffer (+0x38).
const OBJECT: u32 = 0x30;
const SUB_BUFFER: u32 = 0x38;
const MINUS_ONE: u32 = 0x0101_2054;
/// The `double` 2.0 (`01011590`) and 64.0 (`010240c0`).
const TWO_DOUBLE: u32 = 0x0101_1590;
const SIXTY_FOUR: u32 = 0x0102_40c0;
const COMPARE_ARGUMENT_011F426C: u32 = 0x011f_426c;
const TYPE_BASE_PROCESS: u32 = 0x0118_a6b8;
const TYPE_MIDDLE_HIGH_PROCESS: u32 = 0x0118_c64c;
/// The save/load game object (`011de45c`): its write and read (`008579b0`,
/// `008579e0`), `TESSaveLoadGame::SaveNumericID` / `LoadNumericID`
/// (`00857a10`, `00857aa0`), its position (`00825c00`) and position set
/// (`00600ab0`).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;

/// The controller manager of `spObject` (`0043b230`, `00653270` with
/// `011f36ac`), or 0 without an object.
fn object_controller_manager(e: &mut Engine, this: Ptr<MagicModelHitEffect>) -> u32 {
    let holder = this.addr().wrapping_add(OBJECT);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) == 0 {
        return 0;
    }
    held_controller_manager(e, this)
}

/// [`object_controller_manager`] of the object `spObject` is known to hold.
fn held_controller_manager(e: &mut Engine, this: Ptr<MagicModelHitEffect>) -> u32 {
    let holder = this.addr().wrapping_add(OBJECT);
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    let root = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(object))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(LOOKUP_ARGUMENT_011F36AC),
            crate::word_as(root)
        )
    )
    .into_ret()
    .u32()
}

/// The animation time an actor reference gives (`008d8520`'s process cast
/// to `MiddleHighProcess`, its slot +0x1B8, `00453700`), stored as a
/// `float`, or -1.0 (`01012054`); `reference` counts only when its slot
/// +0x100 answers true, and only with `required` set.
fn actor_animation_time(e: &mut Engine, reference: u32, required: u32) -> u32 {
    let mut time = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
    let actor = if reference != 0 && e.vcall(reference, 0x100, &[]).bool() {
        reference
    } else {
        0
    };
    if actor != 0 && required != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let process = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(process),
                crate::word_as(0u32),
                crate::word_as(TYPE_BASE_PROCESS),
                crate::word_as(TYPE_MIDDLE_HIGH_PROCESS),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        if process != 0 && e.vcall(process, 0x1b8, &[]).u32() != 0 {
            let animation = e.vcall(process, 0x1b8, &[]).u32();
            time = x87_store32(
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_3700,
                    crate::cell_refs::tes::fn_00453700(e, crate::word_as(animation))
                )
                .into_ret()
                .st0,
            );
        }
    }
    time
}

/// The time of a buffer's biped (`buffer`'s slot `slot`, then +0x1E4,
/// then `00453700`), stored as a `float`, or -1.0 (`01012054`).
fn biped_time(e: &mut Engine, buffer: u32, slot: u32) -> u32 {
    let owner = e.vcall(buffer, slot, &[]).u32();
    let biped = if owner != 0 {
        e.vcall(owner, 0x1e4, &[]).u32()
    } else {
        0
    };
    if biped != 0 {
        x87_store32(
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, crate::word_as(biped))
            )
            .into_ret()
            .st0,
        )
    } else {
        x87_quiet_bits(e.global::<u32>(MINUS_ONE))
    }
}

/// Queues the effect setting's model (`0084e3a0`, `00825c00`, +0x18's slot
/// +0x14 for the path) with `ModelLoader::QueueModel(path, 5, 0, 0, 1, 0, 0)`
/// when it has one.
fn queue_effect_model(e: &mut Engine, effect: u32) {
    let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
    let setting = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(item))
    )
    .into_ret()
    .u32();
    if e.vcall(setting.wrapping_add(0x18), 0x14, &[]).u32() == 0 {
        return;
    }
    let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
    let setting = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(item))
    )
    .into_ret()
    .u32();
    let path = e.vcall(setting.wrapping_add(0x18), 0x14, &[]).u32();
    let loader = e.mem.u32(MODEL_LOADER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4040,
        crate::cell_refs::reference_queries::model_loader_queue_model_by_name(
            e,
            crate::word_as(loader),
            crate::word_as(path),
            crate::word_as(5u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

// Typed from 0081cc70
/// `MagicModelHitEffect::Update`.
pub fn magic_model_hit_effect_update(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
    seconds: f32,
) -> u8 {
    let base = this.addr();
    let target = e.get(this, MagicModelHitEffect::pTarget);
    if target == 0 || e.vcall(target, 0x1d0, &[]).u32() == 0 {
        return 0;
    }
    let seconds = x87_quiet_bits(seconds.to_bits());
    if !typed_call!(
        crate::magic::FAMILY,
        0x0081_b860,
        crate::magic::magichiteffect::magic_hit_effect_update(
            e,
            crate::word_as(base),
            crate::word_as(seconds)
        )
    )
    .into_ret()
    .bool()
    {
        return 0;
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(OBJECT))
    ) != 0
    {
        e.vcall(base, 0xcc, &[]);
        let manager = held_controller_manager(e, this);
        if manager != 0 {
            let sequence = hit_effect_sequence(e, manager);
            if sequence != 0 {
                let end = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_8120,
                    crate::forms::fields::read_f32_at_34(e, crate::word_as(sequence))
                )
                .into_ret()
                .st0;
                let time = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_8100,
                    crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
                )
                .into_ret()
                .st0;
                // FCOMP double; TEST AH,5; JP: on only when time < end.
                if time < end
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0080_41a0,
                        crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                    )
                    .into_ret()
                    .u32()
                        != 0
                    && (typed_call!(
                        crate::forms::FAMILY,
                        0x0059_bb30,
                        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                            e,
                            crate::word_as(sequence)
                        )
                    )
                    .into_ret()
                    .u32()
                        == 2
                        || e.get(this, MagicModelHitEffect::bFinished) != 0)
                {
                    e.set(this, MagicModelHitEffect::bFinished, 1);
                    e.vcall(sequence, 0x8c, &args![0u32, 0u32]);
                    let age = x87_quiet_bits(e.get(this, MagicModelHitEffect::fAge));
                    e.mem.set_u32(base.wrapping_add(LIFETIME), age);
                }
            }
        }
    }
    if e.get(this, MagicModelHitEffect::bFinished) != 0 {
        let lifetime = x87_add(
            x87_load32(e.mem.u32(base.wrapping_add(LIFETIME))),
            e.global::<f64>(TWO_DOUBLE),
        );
        let age = x87_load32(e.get(this, MagicModelHitEffect::fAge));
        // FCOMPP; TEST AH,0x41; JNZ: false only when fAge > lifetime + 2.
        if age > lifetime {
            return 0;
        }
    }
    1
}

// Typed from 0081ce20
/// `MagicModelHitEffect::UpdatePosition`.
pub fn magic_model_hit_effect_update_position(e: &mut Engine, this: Ptr<MagicModelHitEffect>) {
    let base = this.addr();
    let player = e.mem.u32(PLAYER);
    let node = if e.get(this, MagicModelHitEffect::pTarget) == player {
        let third_person = typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(player))
        )
        .into_ret()
        .u8();
        e.set(this, MagicModelHitEffect::b3rdPerson, third_person);
        let player = e.mem.u32(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(0u32))
        )
        .into_ret()
        .u32()
    } else {
        let target = e.get(this, MagicModelHitEffect::pTarget);
        e.vcall(target, 0x1d0, &[]).u32()
    };
    let object = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(OBJECT))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0081_bc70,
        crate::magic::methods::magichiteffect_invoke_effect_object(
            e,
            crate::word_as(base),
            crate::word_as(object)
        )
    );
    if node == 0 {
        return;
    }
    e.with_stack(0xc, |e, point| {
        let point = point.addr();
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let target = e.get(this, MagicModelHitEffect::pTarget);
        let knocked = e.vcall(target, 0x100, &[]).bool() && {
            let target = e.get(this, MagicModelHitEffect::pTarget);
            e.vcall(target, 0x22c, &args![0u32]).bool()
        };
        let lying = knocked || {
            let target = e.get(this, MagicModelHitEffect::pTarget);
            e.vcall(target, 0x230, &[]).bool()
        };
        let copy = |e: &mut Engine, source: u32| {
            for i in 0..3 {
                let word = e.mem.u32(source.wrapping_add(4 * i));
                e.mem.set_u32(point.wrapping_add(4 * i), word);
            }
        };
        if lying {
            let mut lower = true;
            let first = e.vcall(node, 0xc, &[]).u32();
            if first != 0
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b480,
                    crate::dispatch::scene::child_count(e, crate::word_as(first))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(first), crate::word_as(0u32))
                )
                .addr();
                let second = if child != 0 {
                    e.vcall(child, 0xc, &[]).u32()
                } else {
                    0
                };
                if second != 0
                    && typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b480,
                        crate::dispatch::scene::child_count(e, crate::word_as(second))
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    let child = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b4a0,
                        crate::dispatch::scene::child(
                            e,
                            crate::word_as(second),
                            crate::word_as(0u32)
                        )
                    )
                    .addr();
                    let third = if child != 0 {
                        e.vcall(child, 0xc, &[]).u32()
                    } else {
                        0
                    };
                    if third != 0 {
                        let word = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_c490,
                            crate::cell_refs::fields::modelloader_member_address_at_58(
                                e,
                                crate::word_as(third)
                            )
                        )
                        .addr();
                        if typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_9090,
                            crate::cell_refs::operations::multi_bound_marker_data_differs(
                                e,
                                crate::word_as(word),
                                crate::word_as(COMPARE_ARGUMENT_011F426C)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            lower = false;
                        }
                    }
                }
            }
            let position = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            copy(e, position);
            if lower {
                let z = x87_load32(e.mem.u32(point.wrapping_add(8)));
                let z = x87_store32(x87_sub(z, e.global::<f64>(SIXTY_FOUR)));
                e.mem.set_u32(point.wrapping_add(8), z);
            }
        } else {
            let target = e.get(this, MagicModelHitEffect::pTarget);
            let bound = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target)) != 0
                && {
                    let target = e.get(this, MagicModelHitEffect::pTarget);
                    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target));
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                    )
                    .into_ret()
                    .u32()
                        == 0x1c
                };
            if bound {
                let sphere = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
                let centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, sphere));
                copy(e, centre);
                let position = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(node))
                )
                .into_ret()
                .u32();
                let z = x87_quiet_bits(e.mem.u32(position.wrapping_add(8)));
                e.mem.set_u32(point.wrapping_add(8), z);
            } else {
                let position = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(node))
                )
                .into_ret()
                .u32();
                copy(e, position);
            }
        }
        let holder = base.wrapping_add(OBJECT);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(object),
                    crate::word_as(point)
                )
            );
            let rotation = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(object),
                    crate::word_as(rotation)
                )
            );
        }
    });
}

// Typed from 0081d0b0
/// `MagicModelHitEffect::GetSaveSize`.
pub fn magic_model_hit_effect_get_save_size(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
    first: u32,
    second: u32,
) -> u16 {
    let mut size = typed_call!(
        crate::magic::FAMILY,
        0x0081_bd30,
        crate::magic::components::magic_hit_effect_get_save_size(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    )
    .into_ret()
    .u16();
    size = size.wrapping_add(2);
    let manager = object_controller_manager(e, this);
    if manager != 0 {
        let more = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_fdb0,
            crate::cell_refs::reference_updates::tesobjectrefr_query_manager_has_sequences(
                e,
                crate::word_as(manager)
            )
        )
        .into_ret()
        .u16();
        size = size.wrapping_add(more);
    }
    size
}

// Typed from 0081d150
/// `MagicModelHitEffect::SaveGame`.
pub fn magic_model_hit_effect_save_game(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
    effect: u32,
    reference: u32,
) {
    typed_call!(
        crate::magic::FAMILY,
        0x0081_bd80,
        crate::magic::methods::magic_hit_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(effect),
            crate::word_as(reference)
        )
    );
    let manager = object_controller_manager(e, this);
    e.with_stack(4, |e, size| {
        let size = size.addr();
        e.mem.set_u16(size, 0);
        if manager != 0 {
            let value = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_fdb0,
                crate::cell_refs::reference_updates::tesobjectrefr_query_manager_has_sequences(
                    e,
                    crate::word_as(manager)
                )
            )
            .into_ret()
            .u16();
            e.mem.set_u16(size, value);
        }
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save_load),
                crate::word_as(size),
                crate::word_as(2u32)
            )
        );
        if e.mem.u16(size) == 0 {
            return;
        }
        let time = actor_animation_time(e, reference, effect);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_fe70,
            crate::cell_refs::reference_queries::tesobjectrefr_update_save_position(
                e,
                crate::word_as(manager),
                crate::word_as(x87_quiet_bits(time))
            )
        );
    });
}

// Typed from 0081d2a0
/// `MagicModelHitEffect::LoadGame`.
pub fn magic_model_hit_effect_load_game(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
    effect: u32,
    second: u32,
) {
    typed_call!(
        crate::magic::FAMILY,
        0x0081_bde0,
        crate::magic::methods::magic_hit_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(effect),
            crate::word_as(second)
        )
    );
    if effect != 0 {
        queue_effect_model(e, effect);
    }
    e.with_stack(4, |e, length| {
        let length = length.addr();
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(save_load),
                crate::word_as(length),
                crate::word_as(2u32)
            )
        );
        let count = u32::from(e.mem.u16(length));
        if count == 0 {
            return;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(count + 2))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(block),
                crate::word_as(length),
                crate::word_as(2u32)
            )
        );
        let count = u32::from(e.mem.u16(length));
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(save_load),
                crate::word_as(block.wrapping_add(2)),
                crate::word_as(count)
            )
        );
        e.set(this, MagicModelHitEffect::pFilename, block);
    });
}

// Typed from 0081d3b0
/// `MagicModelHitEffect::FinishInitLoadGame`.
pub fn magic_model_hit_effect_finish_init_load_game(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
    effect: u32,
    reference: u32,
    name: u32,
) {
    let base = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_05e0,
        crate::ai::run_008d05c0::empty_3(
            e,
            crate::word_as(base),
            crate::word_as(effect),
            crate::word_as(reference),
            crate::word_as(0u32)
        )
    );
    let old = e.get(this, MagicModelHitEffect::pFilename);
    if effect != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
        let setting = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(item))
        )
        .into_ret()
        .u32();
        let path = e.vcall(setting.wrapping_add(0x18), 0x14, &[]).u32();
        e.set(this, MagicModelHitEffect::pFilename, path);
    } else {
        e.set(this, MagicModelHitEffect::pFilename, name);
    }
    let age = x87_quiet_bits(e.get(this, MagicModelHitEffect::fAge));
    let finished = e.get(this, MagicModelHitEffect::bFinished);
    e.vcall(base, 0xc4, &[]);
    e.set(this, MagicModelHitEffect::fAge, x87_quiet_bits(age));
    e.set(this, MagicModelHitEffect::bFinished, finished);
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    let saved = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(save_load))
    )
    .into_ret()
    .u32();
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0060_0ab0,
        crate::forms::unplaced_a_006::set_word_14(
            e,
            crate::word_as(save_load),
            crate::word_as(old)
        )
    );
    e.with_stack(4, |e, count| {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(save_load),
                crate::word_as(count),
                crate::word_as(2u32)
            )
        );
    });
    let manager = object_controller_manager(e, this);
    if manager != 0 {
        let time = actor_animation_time(e, reference, effect);
        let object = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(OBJECT))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_ffa0,
            crate::cell_refs::object_refr::fn_0055ffa0(
                e,
                crate::word_as(manager),
                crate::word_as(object),
                crate::word_as(x87_quiet_bits(time))
            )
        );
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    typed_call!(
        crate::forms::FAMILY,
        0x0060_0ab0,
        crate::forms::unplaced_a_006::set_word_14(
            e,
            crate::word_as(save_load),
            crate::word_as(saved)
        )
    );
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(old))
    );
    e.vcall(base, 0x94, &args![0u32]);
}

// Typed from 0081d5d0
/// `MagicModelHitEffect::GetSaveSize_ov2`: 5 plus the file name's length plus this effect's slot
/// +0xD0 with.
pub fn magic_model_hit_effect_get_save_size_ov2(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
) -> u16 {
    let mut size: u16 = 4;
    size = size.wrapping_add(1);
    let name = e.get(this, MagicModelHitEffect::pFilename);
    let length = typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    )
    .into_ret()
    .u32();
    size = (u32::from(size).wrapping_add(length)) as u16;
    let target = e.get(this, MagicModelHitEffect::pTarget);
    let more = e.vcall(this.addr(), 0xd0, &args![0u32, target]).u16();
    size.wrapping_add(more)
}

// Typed from 0081d800
/// `MagicModelHitEffect::SaveGame_ov3`.
pub fn magic_model_hit_effect_save_game_ov3(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
    buffer: u32,
) {
    typed_call!(
        crate::magic::FAMILY,
        0x0081_be80,
        crate::magic::lifecycle::magic_hit_effect_save_game_ov2(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let name = e.get(this, MagicModelHitEffect::pFilename);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e70,
        crate::save::savegame_buffer::save_string(
            e,
            crate::word_as(buffer),
            crate::word_as(name),
            crate::word_as(0u32)
        )
    );
    let manager = object_controller_manager(e, this);
    let start = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let before = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
    if manager != 0 {
        biped_time(e, buffer, 8);
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_3f30,
            crate::cell_refs::refr_lifecycle::save_controller_manager(
                e,
                crate::word_as(manager),
                crate::word_as(buffer),
                crate::word_as(minus_one)
            )
        );
    }
    let after = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(after.wrapping_sub(before)),
            crate::word_as(start)
        )
    );
}

// Typed from 0081d920
/// `MagicModelHitEffect::LoadGame_ov3`.
pub fn magic_model_hit_effect_load_game_ov3(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
    buffer: u32,
) {
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0081_bed0,
        crate::magic::lifecycle::magic_hit_effect_load_game_ov2(
            e,
            crate::word_as(base),
            crate::word_as(buffer)
        )
    );
    let name = typed_call!(
        crate::save::FAMILY,
        0x0086_49a0,
        crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
            e,
            crate::word_as(buffer),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    e.set(this, MagicModelHitEffect::pFilename, name);
    e.set(this, MagicModelHitEffect::bOwnPath, 1);
    typed_call!(
        crate::save::FAMILY,
        0x0086_55a0,
        crate::save::load_game_sub_buffer::bgs_load_game_sub_buffer_load_game(
            e,
            crate::word_as(base.wrapping_add(SUB_BUFFER)),
            crate::word_as(buffer)
        )
    );
    let effect = e.mem.u32(base.wrapping_add(EFFECT));
    if effect != 0 {
        queue_effect_model(e, effect);
    }
}

// Typed from 0081d9f0
/// `MagicModelHitEffect::FinishLoadGame`.
pub fn magic_model_hit_effect_finish_load_game(
    e: &mut Engine,
    this: Ptr<MagicModelHitEffect>,
    buffer: u32,
) {
    let base = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x009d_ace0,
        crate::ai::lifecycle::combat_procedure_use_combat_item_init_load_game(
            e,
            crate::word_as(base),
            crate::word_as(buffer)
        )
    );
    let age = x87_quiet_bits(e.get(this, MagicModelHitEffect::fAge));
    let finished = e.get(this, MagicModelHitEffect::bFinished);
    e.vcall(base, 0xc4, &[]);
    e.set(this, MagicModelHitEffect::fAge, x87_quiet_bits(age));
    e.set(this, MagicModelHitEffect::bFinished, finished);
    let sub_buffer = base.wrapping_add(SUB_BUFFER);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, sub_buffer)) != 0 {
        let manager = object_controller_manager(e, this);
        if manager != 0 {
            let time = x87_quiet_bits(biped_time(e, buffer, 0xc));
            let form_buffer = typed_call!(
                crate::save::FAMILY,
                0x0086_4e20,
                crate::save::load_game_sub_buffer::bgs_load_game_sub_buffer_create_load_form_buffer(
                    e,
                    crate::word_as(sub_buffer),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4010,
                crate::cell_refs::refr_lifecycle::load_controller_manager(
                    e,
                    crate::word_as(manager),
                    crate::word_as(form_buffer),
                    crate::word_as(x87_quiet_bits(time))
                )
            );
            if form_buffer != 0 {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0081_db60,
                    crate::magic::projectiles::load_game_buffer_delete(
                        e,
                        crate::word_as(form_buffer),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5b20,
        crate::cell_refs::lifecycle::extradataobjects_release(e, crate::word_as(sub_buffer))
    );
    e.vcall(base, 0x94, &args![0u32]);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0081_cc70,
            magic_model_hit_effect_update(Ptr<MagicModelHitEffect>, f32) -> u8
        ),
        entry!(
            0x0081_ce20,
            magic_model_hit_effect_update_position(Ptr<MagicModelHitEffect>)
        ),
        entry!(
            0x0081_d0b0,
            magic_model_hit_effect_get_save_size(Ptr<MagicModelHitEffect>, u32, u32) -> u16
        ),
        entry!(
            0x0081_d150,
            magic_model_hit_effect_save_game(Ptr<MagicModelHitEffect>, u32, u32)
        ),
        entry!(
            0x0081_d2a0,
            magic_model_hit_effect_load_game(Ptr<MagicModelHitEffect>, u32, u32)
        ),
        entry!(
            0x0081_d3b0,
            magic_model_hit_effect_finish_init_load_game(Ptr<MagicModelHitEffect>, u32, u32, u32)
        ),
        entry!(
            0x0081_d5d0,
            magic_model_hit_effect_get_save_size_ov2(Ptr<MagicModelHitEffect>) -> u16
        ),
        entry!(
            0x0081_d800,
            magic_model_hit_effect_save_game_ov3(Ptr<MagicModelHitEffect>, u32)
        ),
        entry!(
            0x0081_d920,
            magic_model_hit_effect_load_game_ov3(Ptr<MagicModelHitEffect>, u32)
        ),
        entry!(
            0x0081_d9f0,
            magic_model_hit_effect_finish_load_game(Ptr<MagicModelHitEffect>, u32)
        ),
    ]
}
