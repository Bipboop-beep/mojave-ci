//! Miscellaneous unplaced helpers, `NiTMapBase` destructors and `SetAt`, Havok shape constructors,
//! TLS reset, `BSSimpleList` prepend, package-start script command, animation-group note playback,
//! actor-value vtable thunks, and `TESCreature` helpers (`00537d60`..`005f8c70`).
//!
//! **Floats.** Every floating-point step in `anim_group_play_notes` (`005f2b60`),
//! `actor_value_get_f64` (`005f7480`), `actor_value_set_from_f32` (`005f74b0`), and
//! `actor_value_mod_f32` (`005f7520`) uses precision-aware x87 helpers (`x87_load32`, `x87_m32`,
//! `x87_add`, `x87_mul`, `x87_div`, `x87_store32`, `x87_quiet_bits`).

use super::super::{
    actor_base_data, entry_conditions, fields, lifecycle, methods, object, run_005e, FAMILY,
};
use crate::{
    ai, ai_queries, animation, audio, bs_audio, cell_refs, crt, dispatch, draw_f, extra_data,
    game_update, havok, interface, magic, main_unit, save, scene, scripts,
};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// Globals.
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
const PATH_SINK_GLOBAL: u32 = 0x011c_3b3c;
const BHKS_CONVEX_COUNT: u32 = 0x0126_8250;
const BHKS_SPHERE_REP_COUNT: u32 = 0x0126_8274;
const CONST_ZERO_F64: u32 = 0x0101_2060;
const CONST_255_F64: u32 = 0x0101_e568;
const CONST_NOTE_VOL_F32: u32 = 0x0102_05fc;

/// Vtables.
const VTABLE_MAP_REFR_NODE: u32 = 0x0102_f358;
const VTABLE_MAP_FORM_REFR: u32 = 0x0102_f378;
const VTABLE_MAP_REFR_MULTIBOUND: u32 = 0x0102_f398;
const VTABLE_BHK_CONVEX_SHAPE: u32 = 0x0103_0a24;
const VTABLE_BHK_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;

/// Non-native and overridable callees kept as `e.call`.
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
const REFR_ACTIVATE: u32 = 0x0057_3170;
const ARMOR_NOTE_SOUND: u32 = 0x0051_2d40;
const PICK_CREATURE_SOUND: u32 = 0x005f_92d0;
const KEY_PART: u32 = 0x0071_7e50;
const PLAY_FOOTSTEP: u32 = 0x0083_7cc0;
const PLAY_EFFECT_NOTE: u32 = 0x0083_a930;
const SHAKE_CAMERA: u32 = 0x008d_1960;
const PLAY_IMPACT_HIT_SHADER: u32 = 0x0096_2290;
const HANDLE_SET_VOLUME: u32 = 0x00ad_89e0;
const HANDLE_SET_POSITION: u32 = 0x00ad_8b60;

/// Calls the six sequential field setters of the `0x20`-byte helper object in exe order.
fn apply_six_setters(e: &mut Engine, object: Ptr, vals: [u32; 6]) {
    typed_call!(
        save::FAMILY,
        0x0053_7e90,
        save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(object),
            vals[0]
        )
    );
    typed_call!(
        ai::FAMILY,
        0x006e_cd40,
        ai::fields::combatprocedureattackmelee_write_u32_at_4(e, object, vals[1])
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0040_3550,
        cell_refs::extra_list::set_next(e, object.addr(), vals[2])
    );
    typed_call!(
        magic::FAMILY,
        0x0041_fd00,
        magic::fields::non_actor_magic_caster_set_current_spell(e, object, vals[3])
    );
    typed_call!(
        FAMILY,
        0x0060_0ab0,
        super::super::unplaced_a_006::set_word_14(e, object, vals[4])
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0043_7730,
        cell_refs::records::set_extra_say_to_topic_info_p_topic(e, object, vals[5])
    );
}

// Typed from 00537d60
/// Allocates `0x20` bytes (`00aa13e0`), constructs via `00537e30`, and populates its six setter
/// fields with `(fifth, first, second, third, fourth, 0)`.
pub fn alloc_and_init_record_20(
    e: &mut Engine,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
) -> Ptr {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x20));
    let object = if block != 0 {
        typed_call!(FAMILY, 0x0053_7e30, init_record_20(e, Ptr::new(block)))
    } else {
        Ptr::new(0)
    };
    if !object.is_null() {
        apply_six_setters(e, object, [fifth, first, second, third, fourth, 0]);
    }
    object
}

// Typed from 00537e30
/// Constructs the `0x20`-byte helper object: zeroes all six setter fields and words `+0x18`, `+0x1c`.
pub fn init_record_20(e: &mut Engine, this: Ptr) -> Ptr {
    apply_six_setters(e, this, [0; 6]);
    e.mem.set_u32(this.addr().wrapping_add(0x18), 0);
    e.mem.set_u32(this.addr().wrapping_add(0x1c), 0);
    this
}

// Typed from 005380d0
/// Returns `0` when `object` is null, otherwise calls `object`'s virtual slot `+0xa0` and returns `AL`.
pub fn vcall_slot_a0_or_zero(e: &mut Engine, _this: Ptr, object: u32) -> u8 {
    if object == 0 {
        0
    } else {
        e.vcall(object, 0xa0, &args![]).u8()
    }
}

/// Shared `NiTMapBase` destructor body: installs `vtable`, calls `RemoveAll` (`00438af0`), and
/// frees the bucket array at `+0x8` (`00aa10f0`).
fn destroy_ni_tmap(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr().wrapping_add(8));
    typed_call!(
        dispatch::FAMILY,
        0x00aa_10f0,
        dispatch::object_callbacks::release(e, Ptr::new(buckets))
    );
}

// Typed from 00558f80
/// Destructor body for `NiTMapBase<..., TESObjectREFR*, NiNode*>`.
pub fn map_refr_node_destruct(e: &mut Engine, this: Ptr) {
    destroy_ni_tmap(e, this, VTABLE_MAP_REFR_NODE);
}

// Typed from 00559080
/// Destructor body for `NiTMapBase<..., TESForm*, TESObjectREFR*>`.
pub fn map_form_refr_destruct(e: &mut Engine, this: Ptr) {
    destroy_ni_tmap(e, this, VTABLE_MAP_FORM_REFR);
}

// Typed from 00559230
/// Destructor body for `NiTMapBase<..., TESObjectREFR*, NiPointer<BSMultiBoundNode>>`.
pub fn map_refr_multibound_destruct(e: &mut Engine, this: Ptr) {
    destroy_ni_tmap(e, this, VTABLE_MAP_REFR_MULTIBOUND);
}

// Typed from 00559490
/// Writes the 16-bit `value` to `this + 0xe`.
pub fn set_u16_at_0e(e: &mut Engine, this: Ptr, value: u16) {
    e.mem.set_u16(this.addr().wrapping_add(0xe), value);
}

// Typed from 005594e0
/// `NiTMapBase::SetAt` for a 1-byte value: hashes `key` (slot `+4`), updates any matching bucket
/// item (slots `+8`, `+0x10`, `+0xc`), or allocates (slot `+0x14`), populates, prepends, and
/// increments count at `+0xc`.
pub fn map_set_at_u8(e: &mut Engine, this: Ptr, key: u32, value: u8) {
    let map = this.addr();
    let bucket = e.vcall(map, 4, &args![key]).u32();
    let bucket_slot = |e: &Engine| {
        e.mem
            .u32(map.wrapping_add(8))
            .wrapping_add(bucket.wrapping_mul(4))
    };
    let mut item = e.mem.u32(bucket_slot(e));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(4));
        if e.vcall(map, 8, &args![key, item_key]).u8() != 0 {
            e.vcall(map, 0x10, &args![item]);
            e.vcall(map, 0xc, &args![item, key, u32::from(value)]);
            return;
        }
        item = e.mem.u32(item);
    }
    let item = e.vcall(map, 0x14, &args![]).u32();
    e.vcall(map, 0xc, &args![item, key, u32::from(value)]);
    let head = e.mem.u32(bucket_slot(e));
    e.mem.set_u32(item, head);
    let slot_addr = bucket_slot(e);
    e.mem.set_u32(slot_addr, item);
    let count = e.mem.u32(map.wrapping_add(0xc)).wrapping_add(1);
    e.mem.set_u32(map.wrapping_add(0xc), count);
}

// Typed from 0056e690
/// `bhkConvexShape` constructor: runs `bhkSphereRepShape` ctor, sets vtable `01030a24`, and
/// increments the instance counter at `01268250`.
pub fn bhk_convex_shape_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0056_e6c0, bhk_sphere_rep_shape_construct(e, this));
    e.mem.set_u32(this.addr(), VTABLE_BHK_CONVEX_SHAPE);
    let count = e.mem.u32(BHKS_CONVEX_COUNT).wrapping_add(1);
    e.mem.set_u32(BHKS_CONVEX_COUNT, count);
    this
}

// Typed from 0056e6c0
/// `bhkSphereRepShape` constructor: runs `bhkRefObject` ctor (`0056e6f0`), sets vtable `01030b0c`,
/// and increments the instance counter at `01268274`.
pub fn bhk_sphere_rep_shape_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        havok::FAMILY,
        0x0056_e6f0,
        havok::methods::bhkrefobject_construct(e, this)
    );
    e.mem.set_u32(this.addr(), VTABLE_BHK_SPHERE_REP_SHAPE);
    let count = e.mem.u32(BHKS_SPHERE_REP_COUNT).wrapping_add(1);
    e.mem.set_u32(BHKS_SPHERE_REP_COUNT, count);
    this
}

// Typed from 0059bb30
/// Reads the 32-bit word at `this + 0x24`.
pub fn word_at_24(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x24))
}

// Typed from 005ae270
/// Resets four words in the current thread's TLS block: `+0x288=0`, `+0x284=0`, `+0x280=-1`, `+0x27c=0`.
pub fn reset_tls_words(e: &mut Engine) {
    let tls = e.tls();
    e.mem.set_u32(tls.wrapping_add(0x288), 0);
    e.mem.set_u32(tls.wrapping_add(0x284), 0);
    e.mem.set_u32(tls.wrapping_add(0x280), u32::MAX);
    e.mem.set_u32(tls.wrapping_add(0x27c), 0);
}

// Typed from 005ae3d0
/// Prepends `*other` to a `BSSimpleList` head at `this`: ignores null `*other`, copies directly
/// into an empty list, or allocates a node (`00401000` + `00470440`) for the displaced head and
/// reloads `*other` as the new head.
pub fn simple_list_prepend(e: &mut Engine, this: Ptr, other: Ptr) {
    if e.mem.u32(other.addr()) == 0 {
        return;
    }
    if e.mem.u32(this.addr()) != 0 {
        let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 8));
        let node = if block.is_null() {
            0
        } else {
            typed_call!(
                scene::FAMILY,
                0x0047_0440,
                scene::containers::node_new(e, block, this)
            )
            .addr()
        };
        let first = e.mem.u32(this.addr().wrapping_add(4));
        e.mem.set_u32(node.wrapping_add(4), first);
        e.mem.set_u32(this.addr().wrapping_add(4), node);
    }
    let incoming = e.mem.u32(other.addr());
    e.mem.set_u32(this.addr(), incoming);
}

// Typed from 005c8740
/// Script command body: parses target, word, two optional package locations, and two flags, then
/// either activates or starts a package on `this_obj` toward `target`.
#[allow(clippy::too_many_arguments)]
pub fn cmd_start_package_or_activate(
    e: &mut Engine,
    param_info: u32,
    script_data: u32,
    this_obj: u32,
    containing_obj: u32,
    script_obj: u32,
    event_list: u32,
    _result: u32,
    opcode_offset: u32,
) -> bool {
    let parsed = e.with_stack(24, |e, block| {
        let outs = [
            block.addr(),
            block.addr().wrapping_add(4),
            block.addr().wrapping_add(8),
            block.addr().wrapping_add(12),
            block.addr().wrapping_add(16),
            block.addr().wrapping_add(20),
        ];
        for (out, default) in outs.into_iter().zip([0u32, 0, 0, 0, 1, 0]) {
            e.mem.set_u32(out, default);
        }
        let words = [
            param_info,
            script_data,
            opcode_offset,
            this_obj,
            containing_obj,
            script_obj,
            event_list,
            outs[0],
            outs[1],
            outs[2],
            outs[3],
            outs[4],
            outs[5],
        ];
        let ok = e.call(PARSE_PARAMETERS, &words).u32() & 0xff != 0;
        ok.then(|| outs.map(|out| e.mem.u32(out)))
    });
    let Some([target, word, loc_1, loc_2, flag_1, flag_2]) = parsed else {
        return false;
    };
    if this_obj == 0
        || target == 0
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this_obj))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, target))
    {
        return true;
    }
    e.with_stack(24, |e, locs| {
        let first = locs.addr();
        let second = locs.addr().wrapping_add(12);
        let mut first_used = 0u32;
        let mut second_used = 0u32;
        typed_call!(
            FAMILY,
            0x0067_f030,
            lifecycle::package_location_package_location(e, Ptr::new(first))
        );
        typed_call!(
            FAMILY,
            0x0067_f030,
            lifecycle::package_location_package_location(e, Ptr::new(second))
        );
        if loc_1 != 0 {
            first_used = first;
            typed_call!(
                FAMILY,
                0x0067_f3c0,
                lifecycle::package_location_set_loc_reference(e, Ptr::new(first), Ptr::new(loc_1))
            );
        }
        if loc_2 != 0 {
            second_used = second;
            typed_call!(
                FAMILY,
                0x0067_f3c0,
                lifecycle::package_location_set_loc_reference(e, Ptr::new(second), Ptr::new(loc_2))
            );
        }
        let actor = if e.vcall(this_obj, 0x100, &args![]).u8() != 0 {
            this_obj
        } else {
            0
        };
        let other = if e.vcall(target, 0x100, &args![]).u8() != 0 {
            target
        } else {
            typed_call!(
                cell_refs::FAMILY,
                0x0057_8950,
                cell_refs::methods::tes_object_refr_add_talking_activator_mobile_object_refr(
                    e,
                    Ptr::new(target)
                )
            )
        };
        let refused = actor == 0
            || other == 0
            || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, actor))
            || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, other))
            || e.vcall(actor, 0x214, &args![]).u32() == 9
            || typed_call!(
                scripts::FAMILY,
                0x005a_a6d0,
                scripts::tesscript::script_is_pending_fade_disabled_reference(e, actor)
            )
            || typed_call!(
                scripts::FAMILY,
                0x005a_a6d0,
                scripts::tesscript::script_is_pending_fade_disabled_reference(e, other)
            );
        if refused {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(this_obj),
                    crate::word_as(target),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        } else if actor == e.global::<u32>(PLAYER_GLOBAL) {
            let player: u32 = e.global(PLAYER_GLOBAL);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(other),
                    crate::word_as(player),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        } else if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, other)) != 0
        {
            e.vcall(
                actor,
                0x280,
                &args![
                    other,
                    first_used,
                    second_used,
                    u32::from(flag_1 == 1),
                    u32::from(flag_2 == 1),
                    0u32,
                    word,
                    0u32,
                    0u32
                ],
            );
            let pkg = typed_call!(
                ai_queries::FAMILY,
                0x0093_44a0,
                ai_queries::queries::current_package(e, actor)
            );
            if pkg != 0
                && typed_call!(
                    ai_queries::FAMILY,
                    0x0041_ca90,
                    ai_queries::queries::package_type(e, pkg)
                ) == 0x1c
            {
                let player: u32 = e.global(PLAYER_GLOBAL);
                typed_call!(
                    ai::FAMILY,
                    0x005c_8a30,
                    ai::fields::middle_high_process_set_bs_bound(
                        e,
                        Ptr::new(player),
                        Ptr::new(pkg)
                    )
                );
            }
        }
        typed_call!(
            FAMILY,
            0x0067_f110,
            methods::packagelocation_clear_i_rad(e, Ptr::new(second))
        );
        typed_call!(
            FAMILY,
            0x0067_f110,
            methods::packagelocation_clear_i_rad(e, Ptr::new(first))
        );
    });
    true
}

/// Computes the `0x200000` player flag bit for animation sounds.
#[inline]
fn sound_player_flag(e: &Engine, reference: u32) -> u32 {
    if reference == e.global::<u32>(PLAYER_GLOBAL) {
        0x0020_0000
    } else {
        0
    }
}

/// Computes `frequency * 1.0` through x87 (`FLD`, `FLD1`, `FMULP`, `FSTP`, `FLD`, `FSTP`).
#[inline]
fn scaled_note_frequency(frequency: u32) -> u32 {
    x87_quiet_bits(x87_store32(x87_mul(x87_load32(frequency), 1.0)))
}

/// Reads the 3-word position vector returned by `reference`'s vtable slot `+0x1f4`.
fn ref_position(e: &mut Engine, reference: u32) -> [u32; 3] {
    let pt = e.vcall(reference, 0x1f4, &[]).u32();
    [
        e.mem.u32(pt),
        e.mem.u32(pt.wrapping_add(4)),
        e.mem.u32(pt.wrapping_add(8)),
    ]
}

/// Calls `in_hearing_range` (`0082eca0`) with position words and scale `1.0`.
fn sound_in_range(e: &mut Engine, sound: u32, pos: [u32; 3]) -> bool {
    typed_call!(
        main_unit::FAMILY,
        0x0082_eca0,
        main_unit::resource_management::in_hearing_range(
            e,
            sound,
            f32::from_bits(pos[0]),
            f32::from_bits(pos[1]),
            f32::from_bits(pos[2]),
            1.0f32
        )
    )
}

/// Scales `frequency` by `00507b20` for animation groups `0xb1..=0xc7` when `has_speed_obj` holds.
fn apply_group_speed_factor(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    has_speed_obj: bool,
    frequency: u32,
) -> u32 {
    if has_speed_obj
        && typed_call!(
            animation::FAMILY,
            0x005f_2420,
            animation::anim_group::kind(e, this)
        ) as i32
            >= 0xb1
        && typed_call!(
            animation::FAMILY,
            0x005f_2420,
            animation::anim_group::kind(e, this)
        ) as i32
            <= 0xc7
    {
        let speed_obj = e.vcall(reference, 0x1e4, &[]).u32();
        let factor = typed_call!(
            FAMILY,
            0x0050_7b20,
            fields::teseffectshader_read_f32_at_118(e, Ptr::new(speed_obj))
        );
        x87_store32(x87_mul(f64::from(factor), x87_m32(frequency)))
    } else {
        frequency
    }
}

fn handle_set_pos(e: &mut Engine, handle: u32, pos: [u32; 3]) {
    e.call(
        HANDLE_SET_POSITION,
        &args![
            handle,
            x87_quiet_bits(pos[0]),
            x87_quiet_bits(pos[1]),
            x87_quiet_bits(pos[2])
        ],
    );
}

fn handle_set_follow(e: &mut Engine, handle: u32, reference: u32) {
    let target = e.vcall(reference, 0x1d0, &[]).u32();
    typed_call!(
        bs_audio::FAMILY,
        0x00ad_8f20,
        bs_audio::handle::set_object_to_follow(e, Ptr::new(handle), target)
    );
}

fn set_frequency(e: &mut Engine, handle: u32, bits: u32) {
    typed_call!(
        bs_audio::FAMILY,
        0x00ad_8a90,
        bs_audio::handle::set_mod_frequency(e, Ptr::new(handle), f32::from_bits(bits))
    );
}

fn play_handle(e: &mut Engine, handle: u32, wait: bool) {
    typed_call!(
        bs_audio::FAMILY,
        0x00ad_8830,
        bs_audio::handle::play(e, Ptr::new(handle), u8::from(wait))
    );
}

/// Sets default volume (`010205fc`), mod frequency, plays, and destroys `handle`.
fn finish_handle_play(e: &mut Engine, handle: u32, frequency: u32) {
    let volume = x87_quiet_bits(e.global::<u32>(CONST_NOTE_VOL_F32));
    e.call(HANDLE_SET_VOLUME, &args![handle, volume]);
    set_frequency(e, handle, scaled_note_frequency(frequency));
    play_handle(e, handle, false);
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
}

/// Extracts and parses a numeric text-key parameter from `sequence` for `note`.
fn parse_text_key_number(e: &mut Engine, sequence: u32, note: u32, extra_off: u32) -> Option<f64> {
    let (count, keys) = e.with_stack(4, |e, count_slot| {
        let source = typed_call!(
            interface::FAMILY,
            0x0070_0300,
            interface::interface_ranges::fn_00700300(e, Ptr::new(sequence))
        );
        let keys = typed_call!(
            animation::FAMILY,
            0x0049_5f30,
            animation::anim_object::text_key_entries(e, Ptr::new(source), count_slot)
        );
        (e.mem.u32(count_slot.addr()), keys)
    });
    if count == 0 {
        return None;
    }
    let packed = e.mem.u32(note.wrapping_add(8));
    let key = keys.wrapping_add((packed & 0xff).wrapping_mul(8));
    let part = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(key))
    );
    let text = typed_call!(
        dispatch::FAMILY,
        0x0043_b1b0,
        dispatch::forward::modelloader_forward(e, Ptr::new(part))
    );
    let offset = (e.mem.u32(note.wrapping_add(8)) & 0xffff_ff00) >> 8;
    let addr = text.wrapping_add(offset).wrapping_add(extra_off);
    Some(typed_call!(
        crt::FAMILY,
        0x00ec_a573,
        crt::str2::atof(e, Ptr::new(addr))
    ))
}

/// Handles a direct sound-form animation note (`[note + 0xc] != 0`).
fn handle_sound_note(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    note: u32,
    has_speed_obj: bool,
    frequency: u32,
) -> u32 {
    e.with_stack(0x80, |e, locals| {
        let handle = locals.addr();
        let data_a = handle.wrapping_add(0x10);
        let data_b = handle.wrapping_add(0x34);
        let data_c = handle.wrapping_add(0x58);

        let sound = e.mem.u32(note.wrapping_add(0xc));
        let data = typed_call!(
            cell_refs::FAMILY,
            0x004e_75d0,
            cell_refs::reference_updates::copy_water_matrix(e, sound, data_a)
        );
        let looping = e.mem.u32(data.wrapping_add(4)) & 0x40 != 0;

        let sound = e.mem.u32(note.wrapping_add(0xc));
        let data = typed_call!(
            cell_refs::FAMILY,
            0x004e_75d0,
            cell_refs::reference_updates::copy_water_matrix(e, sound, data_b)
        );
        let flags = e.mem.u32(data.wrapping_add(4));
        let extra_flags = typed_call!(FAMILY, 0x005e_39b0, run_005e::map_sound_flags(e, flags));

        let pos = ref_position(e, reference);
        if extra_flags == 0 {
            let sound = e.mem.u32(note.wrapping_add(0xc));
            if !sound_in_range(e, sound, pos) {
                return frequency;
            }
        }
        let frequency = apply_group_speed_factor(e, this, reference, has_speed_obj, frequency);
        let player: u32 = e.global(PLAYER_GLOBAL);
        let quiet_flag = if reference == player
            && typed_call!(
                FAMILY,
                0x0052_4d10,
                fields::tesobjectweap_read_u8_at_64b(e, Ptr::new(player))
            ) == 0
        {
            0x0004_0000
        } else {
            0
        };
        let kind = if looping { 1u32 } else { 2 };
        let sound_arg = e.mem.u32(note.wrapping_add(0xc));
        let handle_flags =
            kind | 0x100 | quiet_flag | sound_player_flag(e, reference) | extra_flags | 0x4000_0000;
        let sound_for_name = e.mem.u32(note.wrapping_add(0xc));
        let filename = typed_call!(
            dispatch::FAMILY,
            0x0051_1840,
            dispatch::forward::forward_to_member_get_location_name(e, Ptr::new(sound_for_name))
        );
        let audio_inst = typed_call!(
            game_update::FAMILY,
            0x0045_3a70,
            game_update::readers::audio(e)
        );
        typed_call!(
            audio::FAMILY,
            0x00ad_7480,
            audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                e,
                crate::word_as(audio_inst),
                Ptr::new(handle),
                Ptr::new(filename),
                handle_flags,
                sound_arg
            )
        );
        handle_set_pos(e, handle, pos);
        let vol = x87_store32(x87_div(
            f64::from(e.mem.u8(note.wrapping_add(4))),
            e.global::<f64>(CONST_255_F64),
        ));
        e.call(HANDLE_SET_VOLUME, &args![handle, x87_quiet_bits(vol)]);
        handle_set_follow(e, handle, reference);
        let note_freq = x87_store32(x87_mul(
            x87_load32(e.mem.u32(note.wrapping_add(8))),
            x87_m32(frequency),
        ));
        set_frequency(e, handle, x87_quiet_bits(note_freq));
        let sound = e.mem.u32(note.wrapping_add(0xc));
        let data = typed_call!(
            cell_refs::FAMILY,
            0x004e_75d0,
            cell_refs::reference_updates::copy_water_matrix(e, sound, data_c)
        );
        let flags = e.mem.u32(data.wrapping_add(4));
        let wait = typed_call!(FAMILY, 0x005e_39b0, run_005e::map_sound_flags(e, flags)) != 0;
        play_handle(e, handle, wait);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, handle)
        );
        frequency
    })
}

/// Handles a typed (non-sound-form) animation note via the executable's jump table (`0..=30`).
fn handle_typed_note(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    note: u32,
    sequence: u32,
    has_speed_obj: bool,
    frequency: u32,
) -> u32 {
    let note_type = e.mem.u8(note.wrapping_add(4));
    match note_type {
        0..=3 => {
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x0083_7cc0,
                crate::audio::impactmixer::impact_mixer_play_footstep(
                    e,
                    crate::word_as(reference),
                    crate::word_as(u32::from(note_type))
                )
            );
        }
        4..=6 | 23..=30 => {
            if !e.vcall(reference, 0x100, &[]).bool()
                || reference == 0
                || !e.vcall(reference, 0x21c, &[]).bool()
            {
                return frequency;
            }
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let current_type = e.mem.u8(note.wrapping_add(4));
            let kind = if current_type < 0x16 {
                u32::from(current_type)
            } else {
                u32::from(e.mem.u8(note.wrapping_add(4))) - 0xb
            };
            let sound = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_92d0,
                crate::forms::creature::pick_sound(e, crate::word_as(base), crate::word_as(kind))
            );
            let pos = ref_position(e, reference);
            if sound == 0 || !sound_in_range(e, sound, pos) {
                return frequency;
            }
            return e.with_stack(0x10, |e, handle| {
                let handle = handle.addr();
                let flags = sound_player_flag(e, reference) | 0x4000_0102;
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                let audio_inst = typed_call!(
                    game_update::FAMILY,
                    0x0045_3a70,
                    game_update::readers::audio(e)
                );
                typed_call!(
                    audio::FAMILY,
                    0x00ad_73b0,
                    audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                        e,
                        crate::word_as(audio_inst),
                        Ptr::new(handle),
                        id,
                        flags
                    )
                );
                let frequency =
                    apply_group_speed_factor(e, this, reference, has_speed_obj, frequency);
                handle_set_pos(e, handle, pos);
                handle_set_follow(e, handle, reference);
                finish_handle_play(e, handle, frequency);
                frequency
            });
        }
        9 | 10 => {
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x0083_a930,
                crate::audio::impactmixer::fn_0083a930(
                    e,
                    crate::word_as(reference),
                    crate::word_as(u32::from(note_type))
                )
            );
        }
        11 => {
            if sequence != 0 {
                if let Some(raw) = parse_text_key_number(e, sequence, note, 0x12) {
                    let strength = x87_store32(raw);
                    if x87_load32(strength) > e.global::<f64>(CONST_ZERO_F64) {
                        let pt = e.vcall(reference, 0x1f4, &[]).u32();
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x008d_1960,
                            crate::ai::camera_shake::shake(
                                e,
                                crate::word_as(x87_quiet_bits(strength)),
                                crate::word_as(pt)
                            )
                        );
                    }
                }
            }
        }
        12 => {
            let volume = match parse_text_key_number(e, sequence, note, 0x11) {
                Some(raw) => x87_store32(raw),
                None => 1.0f32.to_bits(),
            };
            let target = e.vcall(reference, 0x1d0, &[]).u32();
            let audio_inst = typed_call!(
                game_update::FAMILY,
                0x0045_3a70,
                game_update::readers::audio(e)
            );
            typed_call!(
                audio::FAMILY,
                0x00ad_8570,
                audio::bsaudio::bs_audio_stop_moving_sounds(
                    e,
                    crate::word_as(audio_inst),
                    target,
                    f32::from_bits(x87_quiet_bits(volume)),
                    0x4000_0000
                )
            );
        }
        13 => {
            let player: u32 = e.global(PLAYER_GLOBAL);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_2290,
                crate::ai::player_character_p3::player_character_play_impact_based_hit_shader(
                    e,
                    crate::word_as(player),
                    crate::word_as(reference)
                )
            );
        }
        16 => {
            if !e.vcall(reference, 0x100, &[]).bool() {
                return frequency;
            }
            let weapon = typed_call!(
                ai::FAMILY,
                0x008a_1710,
                ai::actor_update::current_weapon(e, Ptr::new(reference))
            );
            if weapon == 0 {
                return frequency;
            }
            let sound = typed_call!(
                ai::FAMILY,
                0x008b_ffa0,
                ai::actor_steps::word_228(e, Ptr::new(weapon))
            );
            if sound == 0 {
                return frequency;
            }
            e.with_stack(0x10, |e, handle| {
                let handle = handle.addr();
                let flags = sound_player_flag(e, reference) | 0x4000_0102;
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                let audio_inst = typed_call!(
                    game_update::FAMILY,
                    0x0045_3a70,
                    game_update::readers::audio(e)
                );
                typed_call!(
                    audio::FAMILY,
                    0x00ad_73b0,
                    audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                        e,
                        crate::word_as(audio_inst),
                        Ptr::new(handle),
                        id,
                        flags
                    )
                );
                let pos = ref_position(e, reference);
                handle_set_pos(e, handle, pos);
                handle_set_follow(e, handle, reference);
                finish_handle_play(e, handle, frequency);
            });
        }
        17..=22 => {
            if !e.vcall(reference, 0x100, &[]).bool() {
                return frequency;
            }
            let armor = typed_call!(
                ai::FAMILY,
                0x0089_1b90,
                ai::actor_p2_items::armor_being_worn(e, Ptr::new(reference), 2)
            );
            if armor == 0 {
                return frequency;
            }
            let armor_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, armor));
            let kind = u32::from(e.mem.u8(note.wrapping_add(4)));
            let sound = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_2d40,
                crate::forms::entry_list_lookup::fn_00512d40(
                    e,
                    crate::word_as(armor_form),
                    crate::word_as(kind)
                )
            );
            let pos = ref_position(e, reference);
            if sound != 0 && sound_in_range(e, sound, pos) {
                e.with_stack(0x20, |e, locals| {
                    let handle = locals.addr();
                    let temp = handle.wrapping_add(0x10);
                    typed_call!(
                        extra_data::FAMILY,
                        0x0041_a250,
                        extra_data::access::sound_handle_init(e, handle)
                    );
                    if reference == e.global::<u32>(PLAYER_GLOBAL) {
                        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                        let audio_inst = typed_call!(
                            game_update::FAMILY,
                            0x0045_3a70,
                            game_update::readers::audio(e)
                        );
                        let made = typed_call!(
                            audio::FAMILY,
                            0x00ad_73b0,
                            audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                                e,
                                crate::word_as(audio_inst),
                                Ptr::new(temp),
                                id,
                                0x4020_0101
                            )
                        );
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_8900,
                            extra_data::access::sound_handle_copy(e, handle, made.addr())
                        );
                        typed_call!(
                            dispatch::FAMILY,
                            0x0048_3710,
                            dispatch::refs::nothing_1(e, temp)
                        );
                    } else {
                        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
                        let audio_inst = typed_call!(
                            game_update::FAMILY,
                            0x0045_3a70,
                            game_update::readers::audio(e)
                        );
                        let made = typed_call!(
                            audio::FAMILY,
                            0x00ad_73b0,
                            audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                                e,
                                crate::word_as(audio_inst),
                                Ptr::new(temp),
                                id,
                                0x4000_0102
                            )
                        );
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_8900,
                            extra_data::access::sound_handle_copy(e, handle, made.addr())
                        );
                        typed_call!(
                            dispatch::FAMILY,
                            0x0048_3710,
                            dispatch::refs::nothing_1(e, temp)
                        );
                        handle_set_pos(e, handle, pos);
                        handle_set_follow(e, handle, reference);
                    }
                    finish_handle_play(e, handle, frequency);
                });
            }
            typed_call!(
                cell_refs::FAMILY,
                0x0044_59e0,
                cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    Ptr::new(armor),
                    1
                )
            );
        }
        _ => {}
    }
    frequency
}

// Typed from 005f2b60
/// Plays animation-group notes whose timestamps lie in `(from, to]` (or wrap around when
/// `from > to`), dispatching direct sound notes and typed notes (footsteps, creature/weapon/armor
/// sounds, camera shake, stop moving sounds, effect notes, and impact hit shader).
pub fn anim_group_play_notes(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    from: f32,
    to: f32,
    sequence: u32,
) {
    let mut frequency = 1.0f32.to_bits();
    let has_speed_obj = e.vcall(reference, 0x1e4, &[]).u32() != 0;
    let start = x87_load32(from.to_bits());
    let end = x87_load32(to.to_bits());
    let wraps = start > end;
    let mut index = 0u32;
    while index < typed_call!(ai::FAMILY, 0x005f_36f0, ai::movement::word_at_34(e, this)) {
        let note = typed_call!(FAMILY, 0x005f_3710, anim_note_at(e, this, index));
        let time = x87_load32(e.mem.u32(note));
        let in_window = if wraps {
            start < time || end >= time
        } else {
            start < time && end >= time
        };
        if in_window {
            if e.mem.u32(note.wrapping_add(0xc)) != 0 {
                frequency = handle_sound_note(e, this, reference, note, has_speed_obj, frequency);
            } else {
                frequency =
                    handle_typed_note(e, this, reference, note, sequence, has_speed_obj, frequency);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 005f3710
/// Returns the address of 16-byte note `index` from `[this + 0x38]` if `index < [this + 0x34]`, else `0`.
pub fn anim_note_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let base = this.addr();
    if index < e.mem.u32(base.wrapping_add(0x34)) {
        (index << 4).wrapping_add(e.mem.u32(base.wrapping_add(0x38)))
    } else {
        0
    }
}

// Typed from 005f7460
/// Base-adjusting thunk: calls `TESActorBaseData::GetCalculatedLevel` (`0047ded0`) on `this - 0xd0`.
pub fn actor_base_calc_level_thunk(e: &mut Engine, this: Ptr) -> u32 {
    let base_data = this.addr().wrapping_sub(0xd0);
    u32::from(typed_call!(
        FAMILY,
        0x0047_ded0,
        actor_base_data::calculated_level(e, base_data)
    ))
}

// Typed from 005f7480
/// Queries virtual slot `+8` with `av_code` and converts the returned `i32` to `f64` (`FILD`).
pub fn actor_value_get_f64(e: &mut Engine, this: Ptr, av_code: u32) -> f64 {
    let result = e.vcall(this.addr(), 8, &args![av_code]).i32();
    f64::from(result)
}

// Typed from 005f74b0
/// Truncates float `value` via `_ftol2` (`00ec62c0`) and forwards `(av_code, truncated)` to slot `+0x194`.
pub fn actor_value_set_from_f32(e: &mut Engine, this: Ptr, av_code: u32, value: u32) -> u32 {
    let wide = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, x87_load32(value))
    );
    let whole = u32::try_from(wide & u64::from(u32::MAX)).unwrap();
    e.vcall(this.addr(), 0x194, &args![av_code, whole]).u32()
}

// Typed from 005f74e0
/// Adds `delta` to the integer from sub-object `+0x100` slot `+8` and forwards to slot `+0x194`.
pub fn actor_value_mod_i32(e: &mut Engine, this: Ptr, av_code: u32, delta: u32) -> u32 {
    let current = e
        .vcall(this.addr().wrapping_add(0x100), 8, &args![av_code])
        .u32();
    let updated = current.wrapping_add(delta);
    e.vcall(this.addr(), 0x194, &args![av_code, updated]).u32()
}

// Typed from 005f7520
/// Adds float `delta` to the float from sub-object `+0x100` slot `+0xc` via x87 `FADD`/`FSTP` and
/// forwards `(av_code, sum)` to slot `+0x190`.
pub fn actor_value_mod_f32(e: &mut Engine, this: Ptr, av_code: u32, delta: u32) -> u32 {
    let current = e
        .vcall(this.addr().wrapping_add(0x100), 0xc, &args![av_code])
        .f64();
    let sum = x87_store32(x87_add(current, x87_m32(delta)));
    e.vcall(this.addr(), 0x190, &args![av_code, x87_quiet_bits(sum)])
        .u32()
}

// Typed from 005f7570
/// Returns `this - 0x100` (adjusting from the embedded `ActorValueOwner` sub-object).
pub fn actor_value_owner_to_actor_base(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_sub(0x100))
}

// Typed from 005f75b0
/// Scalar deleting destructor for `TESCreature`: calls `005f7900` and frees when `flags & 1 != 0`.
pub fn tes_creature_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x005f_7900,
        entry_conditions::tes_creature_destruct(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 005f8bb0
/// Stores `value` at `this + 0x14c`.
pub fn set_word_14c(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x14c), value);
}

// Typed from 005f8bf0
/// `TESCreature::Clone3D` (vtable `+0x178`): if template data applies to non-leveled `reference`,
/// applies template and delegates to the base form's slot `+0x178`; else calls `TESBoundObject::Clone3D`.
pub fn tes_creature_clone_3d(e: &mut Engine, this: Ptr, reference: Ptr) -> u32 {
    let base_data = this.addr().wrapping_add(0x30);
    if typed_call!(
        FAMILY,
        0x0047_cdb0,
        actor_base_data::has_actor_template_again(e, base_data)
    ) && !reference.is_null()
        && typed_call!(
            cell_refs::FAMILY,
            0x0056_afc0,
            cell_refs::refr_members::has_leveled_creature(e, reference.addr())
        ) == 0
    {
        typed_call!(
            FAMILY,
            0x0047_ce10,
            actor_base_data::apply_template(e, base_data, reference.addr())
        );
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        return e.vcall(base_form, 0x178, &args![reference]).u32();
    }
    typed_call!(
        FAMILY,
        0x0050_ee50,
        object::bound_object_clone_3d(e, this.addr(), reference.addr(), 0u8)
    )
}

// Typed from 005f8c70
/// Registers each model path derived from the skeleton path (`+0xdc` slot `+0x14`) and the model
/// list embedded at `+0x118`, then forwards `argument` to `0050fbf0`.
pub fn tes_creature_register_models(e: &mut Engine, this: Ptr, argument: u32) {
    let mut node = this.addr().wrapping_add(0x118);
    e.with_stack(0x10c, |e, buf| {
        let buffer = buf.addr();
        while node != 0 {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                break;
            }
            let model_sub = this.addr().wrapping_add(0xdc);
            let model_name = e.vcall(model_sub, 0x14, &args![]).u32();
            typed_call!(
                crt::FAMILY,
                0x0040_6d30,
                crt::game_wrappers::strcpy_s(e, Ptr::new(buffer), 0x104, Ptr::new(model_name))
            );
            let slash = typed_call!(
                dispatch::FAMILY,
                0x0040_ab30,
                dispatch::forward::magicitem_forward_crt_strrchr(e, Ptr::new(buffer), 0x5c)
            )
            .addr();
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let suffix = e.mem.u32(item);
            let room = 0x104u32
                .wrapping_sub(slash.wrapping_sub(buffer))
                .wrapping_sub(1);
            typed_call!(
                crt::FAMILY,
                0x0040_6d30,
                crt::game_wrappers::strcpy_s(
                    e,
                    Ptr::new(slash.wrapping_add(1)),
                    room,
                    Ptr::new(suffix)
                )
            );
            let sink: u32 = e.global(PATH_SINK_GLOBAL);
            typed_call!(
                cell_refs::FAMILY,
                0x0045_a5e0,
                cell_refs::tes_p2::fn_0045a5e0(e, Ptr::new(sink), buffer)
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
    typed_call!(
        FAMILY,
        0x0050_fbf0,
        object::register_form_model(e, this.addr(), argument)
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0053_7d60,
            alloc_and_init_record_20(u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x0053_7e30, init_record_20(Ptr) -> Ptr),
        entry!(0x0053_80d0, vcall_slot_a0_or_zero(Ptr, u32) -> u8),
        entry!(0x0055_8f80, map_refr_node_destruct(Ptr)),
        entry!(0x0055_9080, map_form_refr_destruct(Ptr)),
        entry!(0x0055_9230, map_refr_multibound_destruct(Ptr)),
        entry!(0x0055_9490, set_u16_at_0e(Ptr, u16)),
        entry!(0x0055_94e0, map_set_at_u8(Ptr, u32, u8)),
        entry!(0x0056_e690, bhk_convex_shape_construct(Ptr) -> Ptr),
        entry!(0x0056_e6c0, bhk_sphere_rep_shape_construct(Ptr) -> Ptr),
        entry!(0x0059_bb30, word_at_24(Ptr) -> u32),
        entry!(0x005a_e270, reset_tls_words()),
        entry!(0x005a_e3d0, simple_list_prepend(Ptr, Ptr)),
        entry!(
            0x005c_8740,
            cmd_start_package_or_activate(u32, u32, u32, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(0x005f_2b60, anim_group_play_notes(Ptr, u32, f32, f32, u32)),
        entry!(0x005f_3710, anim_note_at(Ptr, u32) -> u32),
        entry!(0x005f_7460, actor_base_calc_level_thunk(Ptr) -> u32),
        entry!(0x005f_7480, actor_value_get_f64(Ptr, u32) -> f64),
        entry!(0x005f_74b0, actor_value_set_from_f32(Ptr, u32, u32) -> u32),
        entry!(0x005f_74e0, actor_value_mod_i32(Ptr, u32, u32) -> u32),
        entry!(0x005f_7520, actor_value_mod_f32(Ptr, u32, u32) -> u32),
        entry!(0x005f_7570, actor_value_owner_to_actor_base(Ptr) -> Ptr),
        entry!(0x005f_75b0, tes_creature_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005f_8bb0, set_word_14c(Ptr, u32)),
        entry!(0x005f_8bf0, tes_creature_clone_3d(Ptr, Ptr) -> u32),
        entry!(0x005f_8c70, tes_creature_register_models(Ptr, u32)),
    ]
}
