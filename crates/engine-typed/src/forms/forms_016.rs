//! Native typed conversions for forms-016: 29 claimed functions.
//!
//! Converted callees use `typed_call!` (the variadic `00406f60` with explicit words); unconverted,
//! overridable, and virtual calls remain calls by address. The overridable `004f15a0` is
//! deliberately not registered.
use engine_core::x87::x87_step;
// =====================================================================
// Module: form_map_support (source: form_map_support.rs)
// Addresses: 0043a080
// =====================================================================
pub mod form_map_support {
    use engine_core::{entry, typed_call, AbiFn, Engine};

    const FREE_HEAD: u32 = 0x011c_5f58;
    const BLOCK_HEAD: u32 = 0x011c_5f54;
    const BLOCK_COUNT: u32 = 0x0118_8f7c;
    // Typed from 0043a080
    /// Refills the free list from a fresh block of twelve-byte nodes.
    pub fn refill(e: &mut Engine) {
        let bytes = e.mem.u32(BLOCK_COUNT).saturating_mul(12);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, bytes)
        )
        .addr();
        e.mem.set_u32(FREE_HEAD, block);
        let span = e.mem.u32(BLOCK_COUNT).wrapping_mul(12);
        let last = e.mem.u32(FREE_HEAD).wrapping_add(span).wrapping_sub(12);
        e.mem.set_u32(last, 0);
        let mut index = 1u32;
        loop {
            let node = e.mem.u32(FREE_HEAD).wrapping_add(index.wrapping_mul(12));
            e.mem.set_u32(node, node.wrapping_add(12));
            let bound = e.mem.u32(BLOCK_COUNT).wrapping_sub(2);
            let previous = index;
            index = index.wrapping_add(1);
            if previous >= bound {
                break;
            }
        }
        if e.mem.u32(BLOCK_HEAD) != 0 {
            let head = e.mem.u32(FREE_HEAD);
            let old = e.mem.u32(BLOCK_HEAD);
            e.mem.set_u32(head, old);
            e.mem.set_u32(BLOCK_HEAD, e.mem.u32(FREE_HEAD));
        } else {
            e.mem.set_u32(BLOCK_HEAD, e.mem.u32(FREE_HEAD));
            let head = e.mem.u32(BLOCK_HEAD);
            e.mem.set_u32(head, 0);
        }
        e.mem
            .set_u32(FREE_HEAD, e.mem.u32(FREE_HEAD).wrapping_add(12));
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![entry!(0x0043_a080, self::refill())]
    }
}

// =====================================================================
// Module: bgstouchspellform (source: bgstouchspellform.rs)
// Addresses: 0047beb0
// =====================================================================
pub mod bgstouchspellform {
    use engine_core::typed::leaf;
    use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

    /// `.?AVTESForm@@` and `.?AVMagicItemForm@@`: the type descriptors of the cast.
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const MAGIC_ITEM_FORM_TYPE: u32 = 0x0118_395c;
    /// "MASTERFILE: Unable to find Actor Effect (%08X) on owner object \"%s\"."
    const MISSING_ON_OWNER_NAME: u32 = 0x0101_aff8;
    /// "MASTERFILE: Unable to find Actor Effect (%08X) on owner object (%08X)."
    const MISSING_ON_OWNER_ID: u32 = 0x0101_afb0;
    /// "MASTERFILE: Unable to find Actor Effect (%08X) on unknown owner."
    const MISSING_ON_UNKNOWN_OWNER: u32 = 0x0101_af68;
    /// "MASTERFILE: Enchanting (%08X) '%s' has invalid effect trigger type or effect for object
    /// (%08X) '%s'."
    const INVALID_ENCHANTMENT: u32 = 0x0101_af00;
    /// The warning printer (`005b5e40`, cdecl, a format and its words).
    /// In overridable.tsv (YUP,xNVSE) — stays `e.call`.
    const WARNING: u32 = 0x005b_5e40;
    // Typed from 0047beb0
    /// Resolves the touch spell's form id to its magic-item form.
    pub fn bgs_touch_spell_form_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
        let base = this.addr();
        let loaded = e.mem.u32(base + 4);
        if loaded == 0 {
            return;
        }
        let id = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), loaded);
            if !owner.is_null() {
                let file = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4e60,
                    crate::forms::tesform::get_file(
                        e,
                        crate::word_as(owner),
                        crate::word_as(-1i32)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_5d50,
                    crate::forms::tesform::add_compile_index(
                        e,
                        crate::word_as(slot),
                        crate::word_as(file)
                    )
                );
            }
            e.mem.u32(slot.addr())
        });
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let spell = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TES_FORM_TYPE),
                crate::word_as(MAGIC_ITEM_FORM_TYPE),
                0u32
            )
        );
        e.mem.set_u32(base + 4, spell);
        if e.mem.u32(base + 4) == 0 {
            if owner.is_null() {
                e.call(WARNING, &args![MISSING_ON_UNKNOWN_OWNER, id]);
            } else if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
                let name = e.vcall(owner.addr(), 0x130, &args![]).u32();
                e.call(WARNING, &args![MISSING_ON_OWNER_NAME, id, name]);
            } else {
                let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
                e.call(WARNING, &args![MISSING_ON_OWNER_ID, id, owner_id]);
            }
        }
        let spell = e.mem.u32(base + 4);
        let enchantment = if spell != 0 {
            let kind = e.vcall(spell + 0x18, 0x18, &args![]).u32();
            if kind == 6 {
                e.mem.u32(base + 4)
            } else {
                0
            }
        } else {
            0
        };
        if enchantment == 0 || owner.is_null() {
            return;
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_94f0,
            crate::magic::enchantment_item::suits_form(
                e,
                crate::word_as(enchantment),
                crate::word_as(owner)
            )
        ) {
            return;
        }
        let owner_name = e.vcall(owner.addr(), 0x130, &args![]).u32();
        let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
        let spell = e.mem.u32(base + 4);
        let spell_name = e.vcall(spell, 0x130, &args![]).u32();
        let spell = e.mem.u32(base + 4);
        let spell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, spell));
        e.call(
            WARNING,
            &args![
                INVALID_ENCHANTMENT,
                spell_id,
                spell_name,
                owner_id,
                owner_name
            ],
        );
        e.mem.set_u32(base + 4, 0);
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![entry!(
            0x0047_beb0,
            self::bgs_touch_spell_form_init_item(Ptr, Ptr)
        )]
    }
}

// =====================================================================
// Module: formcomponentcollection (source: formcomponentcollection.rs)
// Addresses: 0047c070
// =====================================================================
pub mod formcomponentcollection {
    use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

    /// The `TypeDescriptor` every cast starts from (`.?AVTESForm@@`).
    const TES_FORM_TYPE: u32 = 0x0118_3028;

    /// The casts `InitFormComponentArray` makes, in the exe's order: the slot
    /// offset the result is stored at and the target `TypeDescriptor`.
    const COMPONENT_CASTS: [(u32, u32); 37] = [
        (0x04, 0x0118_6cd4), // TESAIForm
        (0x0c, 0x0118_6cb4), // TESActorBaseData
        (0x10, 0x0118_6c90), // TESAttackDamageForm
        (0x14, 0x0118_6c74), // TESAttributes
        (0x18, 0x0118_3978), // TESBipedModelForm
        (0x1c, 0x0118_6c58), // TESContainer
        (0x20, 0x0118_38f8), // TESDescription
        (0x24, 0x0118_39b4), // TESEnchantableForm
        (0x28, 0x0118_3158), // TESFullName
        (0x2c, 0x0118_6c3c), // TESHealthForm
        (0x30, 0x0118_3218), // TESTexture
        (0x34, 0x0118_6c1c), // TESLeveledList
        (0x38, 0x0118_31e8), // TESModel
        (0x3c, 0x0118_6bfc), // TESProduceForm
        (0x40, 0x0118_6bdc), // TESQualityForm
        (0x44, 0x0118_6bc0), // TESRaceForm
        (0x48, 0x0118_3254), // TESScriptableForm
        (0x4c, 0x0118_6ba4), // TESSpellList
        (0x50, 0x0118_6b88), // TESUsesForm
        (0x54, 0x0118_6b6c), // TESValueForm
        (0x58, 0x0118_3274), // TESWeightForm
        (0x5c, 0x0118_6b50), // TESSoundFile
        (0x60, 0x0118_6b30), // TESReactionForm
        (0x08, 0x0118_584c), // TESAnimation
        (0x64, 0x0118_6b14), // TESModelList
        (0x68, 0x0118_68d4), // BGSClipRoundsForm
        (0x6c, 0x0118_6890), // BGSAmmoForm
        (0x70, 0x0118_69f8), // BGSIdleCollection
        (0x74, 0x0118_32ac), // BGSDestructibleObjectForm
        (0x78, 0x0118_6a64), // BGSRepairItemList
        (0x7c, 0x0118_3290), // BGSEquipType
        (0x80, 0x0118_68b0), // BGSBipedModelList
        (0x84, 0x0118_6ae8), // TESImageSpaceModifiableForm
        (0x88, 0x0118_6ab0), // TESImageSpaceModifiableCountForm<5>
        (0x8c, 0x0118_3234), // BGSMessageIcon
        (0x90, 0x0118_6a8c), // BGSTouchSpellForm
        (0x94, 0x0118_32d4), // BGSPickupPutdownSounds
    ];
    // Typed from 0047c070
    /// Fills the component array by casting the form to each component.
    pub fn form_component_collection_init_form_component_array(
        e: &mut Engine,
        this: Ptr,
        form: Ptr,
    ) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_c540,
            crate::dispatch::forward::formcomponentcollection_forward_memset(e, this)
        );
        e.mem.set_u32(this.addr(), form.addr());
        for (offset, target) in COMPONENT_CASTS {
            let component = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(TES_FORM_TYPE),
                    crate::word_as(target),
                    0u32
                )
            );
            e.mem.set_u32(this.addr() + offset, component);
        }
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![entry!(
            0x0047_c070,
            self::form_component_collection_init_form_component_array(Ptr, Ptr)
        )]
    }
}

// =====================================================================
// Module: bgsworldlocation (source: bgsworldlocation.rs)
// Addresses: 00527a40, 00527a80, 00527ac0
// =====================================================================
pub mod bgsworldlocation {
    use engine_core::x87::x87_step;
    use engine_core::x87::{x87_quiet, x87_store32};
    use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

    /// The far distance answered for points in different spaces: the `float`
    /// at `01016970` (`FLT_MAX` in the exe).
    const FAR_DISTANCE: u32 = 0x0101_6970;
    /// The `NiPoint3` the default location copies (`011f426c`).
    #[allow(dead_code)]
    const DEFAULT_POINT: u32 = 0x011f_426c;

    /// `FLD a; FMUL dword b; FSTP dword`: `a` is loaded from a `float` (so a
    /// signalling NaN comes in quiet), `b` is the memory operand as stored.
    /// The exact product of two floats fits a double, so the product is
    /// rounded once. NaNs follow the x87 rules.
    fn x87_mul_store(a: f32, b: f32) -> f32 {
        let a = x87_quiet(a);
        let significand = |v: f32| v.to_bits() & 0x007f_ffff;
        match (a.is_nan(), b.is_nan()) {
            (true, true) => {
                if b.to_bits() & 0x0040_0000 == 0 {
                    a
                } else if significand(b) > significand(a) {
                    b
                } else if significand(b) < significand(a) || a.is_sign_positive() {
                    a
                } else {
                    b
                }
            }
            (true, false) => a,
            (false, true) => x87_quiet(b),
            (false, false) => {
                let product = (x87_step(a as f64) * b as f64).value();
                if product.is_nan() {
                    f32::from_bits(0xffc0_0000)
                } else {
                    f32::from_bits(x87_store32(product))
                }
            }
        }
    }

    /// The far distance as `FLD` loads it.
    fn far_distance(e: &Engine) -> f32 {
        x87_quiet(e.global::<f32>(FAR_DISTANCE))
    }

    /// `other - this` (`00439ef0` on `other`) into a stack point, then `length`
    /// on it; the far distance when the spaces differ.
    fn measure(e: &mut Engine, this: Ptr, other: Ptr, length: u32) -> f32 {
        // pSpace is at +0xC in BGSWorldLocation.
        if e.mem.u32(this.addr() + 0xc) != e.mem.u32(other.addr() + 0xc) {
            return far_distance(e);
        }
        e.with_stack(0xc, |e, difference| {
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(other),
                    crate::word_as(difference),
                    crate::word_as(this)
                )
            );
            let point = difference;
            if length == 0x004a_7290 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_7290,
                    crate::pathing::point::length_squared(e, crate::word_as(point))
                )
            } else {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(point))
                )
            }
        })
    }
    // Typed from 00527a40
    /// Squared distance between two locations, far float across spaces.
    pub fn bgs_world_location_get_distance_squared(e: &mut Engine, this: Ptr, other: Ptr) -> f32 {
        measure(e, this, other, 0x004a_7290)
    }
    // Typed from 00527a80
    /// Distance between two locations, far float across spaces.
    pub fn bgs_world_location_get_distance(e: &mut Engine, this: Ptr, other: Ptr) -> f32 {
        measure(e, this, other, 0x0045_7990)
    }
    // Typed from 00527ac0
    /// Squared distance of the point difference scaled per axis.
    pub fn fn_00527ac0(e: &mut Engine, this: Ptr, other: Ptr, scale: Ptr) -> f32 {
        if e.mem.u32(this.addr() + 0xc) != e.mem.u32(other.addr() + 0xc) {
            return far_distance(e);
        }
        e.with_stack(0xc, |e, difference| {
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(other),
                    crate::word_as(difference),
                    crate::word_as(this)
                )
            );
            for axis in 0..3u32 {
                let at = difference.addr() + 4 * axis;
                let product = x87_mul_store(e.mem.f32(at), e.mem.f32(scale.addr() + 4 * axis));
                e.mem.set_u32(at, product.to_bits());
            }
            typed_call!(
                crate::pathing::FAMILY,
                0x004a_7290,
                crate::pathing::point::length_squared(e, crate::word_as(difference))
            )
        })
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![
            entry!(
                0x0052_7a40,
                self::bgs_world_location_get_distance_squared(Ptr, Ptr) -> f32
            ),
            entry!(
                0x0052_7a80,
                self::bgs_world_location_get_distance(Ptr, Ptr) -> f32
            ),
            entry!(0x0052_7ac0, self::fn_00527ac0(Ptr, Ptr, Ptr) -> f32),
        ]
    }
}

// =====================================================================
// Module: experiencepoints (source: experiencepoints.rs)
// Addresses: 006705b0
// =====================================================================
pub mod experiencepoints {
    use engine_core::{entry, typed_call, AbiFn, Engine};

    /// The five tables of five (threshold, value) object pairs `006705b0` chooses from, by kind.
    const EXPERIENCE_TABLES: [u32; 5] = [
        0x0119_bbcc,
        0x0119_bbf4,
        0x0119_bc1c,
        0x0119_bc44,
        0x0119_bc6c,
    ];
    // Typed from 006705b0
    /// Experience for a level from the kind's table of five pairs.
    pub fn experience_points_get_experience_points(e: &mut Engine, kind: u32, level: i32) -> i32 {
        match kind {
            0..=4 => typed_call!(
                crate::forms::FAMILY,
                0x0067_0670,
                crate::forms::component_queries::experiencepoints_query_stride(
                    e,
                    level,
                    EXPERIENCE_TABLES[kind as usize],
                    5i32
                );
                inline
            ),
            _ => 0,
        }
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![entry!(
            0x0067_05b0,
            self::experience_points_get_experience_points(u32, i32) -> i32
        )]
    }
}

// =====================================================================
// Module: bgstalkingactivator (source: bgstalkingactivator.rs)
// Addresses: 004fe890, 004ff0e0, 004ff1a0, 004ff980
// =====================================================================
pub mod bgstalkingactivator {
    use engine_core::typed::leaf;
    use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
    use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

    /// Chunk ids, as the little-endian words of their four letters.
    const CHUNK_FULL: u32 = 0x4c4c_5546;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODD: u32 = 0x4444_4f4d;
    const CHUNK_MOSD: u32 = 0x4453_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const CHUNK_EDID: u32 = 0x4449_4445;
    const CHUNK_OBND: u32 = 0x444e_424f;
    const CHUNK_DSTD: u32 = 0x4454_5344;
    const CHUNK_DEST: u32 = 0x5453_4544;
    const CHUNK_SCRI: u32 = 0x4952_4353;
    const CHUNK_INAM: u32 = 0x4d41_4e49;
    const CHUNK_SNAM: u32 = 0x4d41_4e53;
    const CHUNK_VNAM: u32 = 0x4d41_4e56;

    /// The form's virtual slot called with the file for an `OBND` chunk.
    const SLOT_LOAD_BOUNDS: u32 = 0xe0;
    /// The form's virtual slot called with the text of an `EDID` chunk.
    const SLOT_SET_EDITOR_ID: u32 = 0x134;
    /// The form's virtual slot giving its editor id (no words).
    const SLOT_GET_EDITOR_ID: u32 = 0x130;
    /// The most an `EDID` chunk is read with.
    const EDITOR_ID_MAXIMUM: u32 = 0x200;

    /// Component offsets on the PC.
    const FULL_NAME: u32 = 0x30;
    const MODEL: u32 = 0x3c;
    const SCRIPTABLE: u32 = 0x5c;
    const DESTRUCTIBLE: u32 = 0x68;

    /// The warning printer (`005b5e40`, cdecl(format, ...)). In overridable.tsv.
    const WARNING: u32 = 0x005b_5e40;
    /// `"DEFAULT: Radio station exterior position ref '%s' (%08X) is not placed
    /// in an exterior."`.
    const POSITION_REF_WARNING: u32 = 0x0102_57e0;
    /// `"DEFAULT: Radio station ref '%s' (%08X) is set to worldspace and
    /// connected interiors but is not placed in an exterior."`.
    const WORLDSPACE_WARNING: u32 = 0x0102_5768;

    /// `BGSTalkingActivator::RadioStationList` (Xbox PDB static): a
    /// `BSSimpleList<TESObjectREFR*>`.
    const RADIO_STATION_LIST: u32 = 0x011c_8264;
    /// The list's add (`005ae3d0`, thiscall(item address)). NOT converted.
    const LIST_ADD: u32 = 0x005a_e3d0;

    /// The reference virtual giving its position (`+0x1F4`).
    const SLOT_GET_POSITION: u32 = 0x1f4;
    /// `PathingLocation::PathingLocation` (Xbox PDB overload `_ov3`;
    /// thiscall(reference)) and its destructor body (`004ff7e0`).
    const PATHING_LOCATION_CONSTRUCT: u32 = 0x006d_cd70;
    const PATHING_LOCATION_SIZE: u32 = 0x28;
    /// `TeleportPath::TeleportPath` and `~TeleportPath` (Xbox PDB), 0x38 bytes.
    const TELEPORT_PATH_SIZE: u32 = 0x38;
    /// `FLT_MAX` and `-1.0` (`float`s in `.rdata`).
    const FLOAT_MAX: u32 = 0x0101_6970;
    const MINUS_ONE: u32 = 0x0101_2054;
    /// `0.0` (`double`).
    const ZERO: u32 = 0x0101_2060;

    /// Reference virtual slots as this code uses them: 0x100 (`bool` test, no
    /// arguments), 0x48 / 0x4C (one word: flag bits set / cleared).
    const SLOT_100: u32 = 0x100;
    const SLOT_SET_FLAGS: u32 = 0x48;
    const SLOT_CLEAR_FLAGS: u32 = 0x4c;

    /// Reads the current chunk into a word (zeroed first) and returns it.
    fn chunk_word(e: &mut Engine, file: Ptr) -> u32 {
        e.with_stack(4, |e, word| {
            e.mem.set_u32(word.addr(), 0);
            typed_call!(
                crate::forms::FAMILY,
                0x0047_27f0,
                crate::forms::operations::tes_file_get_chunk_data(e, file, word)
            );
            e.mem.u32(word.addr())
        })
    }

    /// `this + offset`, or null for a null `this` (the code's base-class
    /// adjustment).
    fn component(this: Ptr, offset: u32) -> u32 {
        if this.is_null() {
            0
        } else {
            this.addr() + offset
        }
    }
    // Typed from 004fe890
    /// The talking activator's record load, chunk by chunk.
    pub fn fn_004fe890(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5110,
            crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ab0,
            crate::forms::tesform::set_flag_8(e, crate::word_as(this), false)
        );
        loop {
            let chunk = typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, file)
            );
            if chunk == 0 {
                break;
            }
            match chunk {
                CHUNK_FULL => {
                    let full_name = component(this, FULL_NAME);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_7050,
                        crate::forms::form_components::load_full_name(
                            e,
                            crate::word_as(full_name),
                            crate::word_as(file)
                        )
                    );
                }
                CHUNK_MODL | CHUNK_MODD | CHUNK_MOSD | CHUNK_MODT => {
                    let model = component(this, MODEL);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_92d0,
                        crate::forms::models::load_model(
                            e,
                            crate::word_as(model),
                            crate::word_as(file)
                        )
                    );
                }
                CHUNK_EDID => {
                    let size = typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(e, file)
                    );
                    let reserved = size.wrapping_add(15) & !15;
                    e.with_stack(reserved, |e, buffer| {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2890,
                            crate::forms::plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                buffer,
                                EDITOR_ID_MAXIMUM
                            )
                        );
                        e.vcall(this.addr(), SLOT_SET_EDITOR_ID, &args![buffer]);
                    });
                }
                CHUNK_OBND => {
                    e.vcall(this.addr(), SLOT_LOAD_BOUNDS, &args![file]);
                }
                CHUNK_MODS => {
                    let size = typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(e, file)
                    );
                    let reserved = size.wrapping_add(15) & !15;
                    e.with_stack(reserved, |e, buffer| {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2890,
                            crate::forms::plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                buffer,
                                size
                            )
                        );
                        let word = typed_call!(
                            crate::magic::FAMILY,
                            0x0040_3570,
                            crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                        );
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0048_a7b0,
                            crate::forms::texture_swaps::unpack(
                                e,
                                crate::word_as(this.addr() + MODEL),
                                crate::word_as(buffer),
                                size,
                                u32::from(word)
                            )
                        );
                    });
                }
                CHUNK_DSTD | CHUNK_DEST => {
                    let destructible = component(this, DESTRUCTIBLE);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_81e0,
                        crate::forms::impact_records::bgs_destructible_object_form_load_chunk(
                            e,
                            crate::word_as(destructible),
                            file
                        )
                    );
                }
                CHUNK_SCRI => {
                    let script = chunk_word(e, file);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x006e_cd40,
                        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(this.addr() + SCRIPTABLE),
                            script
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_cd90,
                        crate::forms::inventory_updates::tes_scriptable_form_init_item(
                            e,
                            crate::word_as(this.addr() + SCRIPTABLE),
                            this
                        )
                    );
                }
                CHUNK_SNAM => {
                    let value = chunk_word(e, file);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_ebb0,
                        crate::forms::fields::bgstalkingactivator_write_u32_at_74(e, this, value)
                    );
                }
                CHUNK_INAM => {
                    let value = chunk_word(e, file);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_ebd0,
                        crate::forms::fields::bgstalkingactivator_write_u32_at_7c(e, this, value)
                    );
                }
                CHUNK_VNAM => {
                    let value = chunk_word(e, file);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_ebf0,
                        crate::forms::fields::bgstalkingactivator_write_u32_at_94(e, this, value)
                    );
                }
                _ => {}
            }
            if !typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, file)
            ) {
                break;
            }
        }
        true
    }
    // Typed from 004ff0e0
    /// Sets the temp reference and the activator's flag for it.
    pub fn fn_004ff0e0(e: &mut Engine, this: Ptr, reference: Ptr) {
        if !reference.is_null() && !e.vcall(reference.addr(), SLOT_100, &[]).bool() {
            return;
        }
        e.mem.set_u32(this.addr() + 0x90, reference.addr());
        let slot = if reference.is_null() {
            SLOT_CLEAR_FLAGS
        } else {
            SLOT_SET_FLAGS
        };
        e.vcall(this.addr(), slot, &args![0x0080_0000u32]);
    }

    /// True when the reference's and the station's cells (`008d6f30`) are both
    /// not null and the same (the code calls each getter again for the
    /// comparison).
    fn same_cell(e: &mut Engine, reference: Ptr, station: u32) -> bool {
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        ) == 0
        {
            return false;
        }
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(station))
        ) == 0
        {
            return false;
        }
        let mine = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        let theirs = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(station))
        );
        mine == theirs
    }

    /// The two stack `PathingLocation`s of the path calls: `from` built on the
    /// reference first, `to` on the station; `f` gets `(to, from)`; then `to`'s
    /// destructor and `from`'s.
    fn with_locations<R>(
        e: &mut Engine,
        reference: Ptr,
        station: u32,
        f: impl FnOnce(&mut Engine, u32, u32) -> R,
    ) -> R {
        e.with_stack(PATHING_LOCATION_SIZE, |e, from| {
            e.with_stack(PATHING_LOCATION_SIZE, |e, to| {
                // 006dcd70 (PathingLocation ctor) is NOT converted — stays e.call.
                let from = e
                    .call(PATHING_LOCATION_CONSTRUCT, &args![from, reference])
                    .u32();
                let to = e
                    .call(PATHING_LOCATION_CONSTRUCT, &args![to, station])
                    .u32();
                let result = f(e, to, from);
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(to))
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
                );
                result
            })
        })
    }

    /// Whether the path's spaces pass: with `world_space` `Some(w)`, none has a
    /// world space other than null and `w`; with `None`, none has a world
    /// space. Stops at the first that fails.
    fn path_spaces_pass(e: &mut Engine, path: Ptr, world_space: Option<u32>) -> bool {
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, path));
        let mut index = 0u32;
        while index < count {
            let space = typed_call!(
                crate::pathing::FAMILY,
                0x006a_7af0,
                crate::pathing::navmesh::entry_12_of(e, crate::word_as(path), index)
            );
            let space_world = e.mem.u32(space.wrapping_add(4));
            let fails = match world_space {
                Some(allowed) => space_world != 0 && space_world != allowed,
                None => space_world != 0,
            };
            if fails {
                return false;
            }
            index += 1;
        }
        true
    }
    // Typed from 004ff1a0
    /// Collects the radio stations in range of a reference.
    pub fn bgs_talking_activator_get_radio_stations_in_range_of_ref(
        e: &mut Engine,
        reference: Ptr,
        stations: Ptr,
        distances: Ptr,
    ) {
        if stations.is_null()
            || reference.is_null()
            || typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            ) == 0
        {
            return;
        }
        let world_space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, reference)
        );
        let cell = if world_space == 0 {
            typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            )
        } else {
            0
        };
        let float_max = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
        e.with_stack(4, |e, station_slot| {
            e.with_stack(4, |e, distance| {
                e.mem.set_u32(distance.addr(), float_max);
                let mut node = RADIO_STATION_LIST;
                while node != 0
                    && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
                {
                    let item =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let station = e.mem.u32(item);
                    e.mem.set_u32(station_slot.addr(), station);
                    let mut in_range = false;
                    let float_max = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
                    e.mem.set_u32(distance.addr(), float_max);
                    let skipped =
                        typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, station))
                            && world_space != 0;
                    if !skipped {
                        let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
                        match typed_call!(crate::cell_refs::FAMILY, 0x0056_b210, crate::cell_refs::refr_members::radio_data_4(
                                e,
                                crate::word_as(station)
                            )) {
                            0 => {
                                let mut position = typed_call!(crate::cell_refs::FAMILY, 0x0056_b140, crate::cell_refs::refr_members::radio_data_c(
                                        e,
                                        crate::word_as(station)
                                    ));
                                if position == 0 {
                                    position = station;
                                }
                                let position_world = typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                                        e,
                                        crate::word_as(position)
                                    ));
                                if position_world == 0 {
                                    let form_id = typed_call!(
                                        leaf::FAMILY,
                                        0x0084_e3a0,
                                        leaf::word_at_c(e, position)
                                    );
                                    let name = e
                                        .vcall(position, SLOT_GET_EDITOR_ID, &args![])
                                        .u32();
                                    e.call(WARNING, &args![POSITION_REF_WARNING, name, form_id]);
                                } else {
                                    if world_space != 0 && world_space == position_world {
                                        let point = e
                                            .vcall(position, SLOT_GET_POSITION, &args![])
                                            .u32();
                                        let measured = typed_call!(crate::refr_3d::FAMILY, 0x0057_2380, crate::refr_3d::queries::fn_00572380(
                                                e,
                                                reference,
                                                point
                                            ));
                                        e.mem.set_u32(
                                            distance.addr(),
                                            x87_store32(f64::from(measured)),
                                        );
                                    } else if world_space == 0 {
                                        let radius = typed_call!(crate::cell_refs::FAMILY, 0x0056_b190, crate::cell_refs::refr_members::radio_data_0(
                                                e,
                                                crate::word_as(station)
                                            ));
                                        let measured = with_locations(
                                            e,
                                            reference,
                                            station,
                                            |e, to, from| {
                                                typed_call!(crate::pathing::FAMILY, 0x006d_4eb0, crate::pathing::pathfind_solvers_b::compute_teleport_door_path_length(
                                                        e,
                                                        crate::word_as(to),
                                                        crate::word_as(from),
                                                        radius,
                                                        0u32,
                                                        3u32
                                                    ))
                                            },
                                        );
                                        e.mem.set_u32(
                                            distance.addr(),
                                            x87_store32(f64::from(measured)),
                                        );
                                    }
                                    let radius = typed_call!(crate::cell_refs::FAMILY, 0x0056_b190, crate::cell_refs::refr_members::radio_data_0(
                                            e,
                                            crate::word_as(station)
                                        ));
                                    // `FLD distance; FCOMPP; TEST AH,5; JP`: in range
                                    // only for distance < radius (not for NaN).
                                    if x87_load32(e.mem.u32(distance.addr())) < f64::from(radius) {
                                        in_range = true;
                                    }
                                }
                            }
                            1 => {
                                in_range = true;
                                e.mem.set_u32(distance.addr(), minus_one);
                            }
                            2 => {
                                let station_world = typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                                        e,
                                        crate::word_as(station)
                                    ));
                                if station_world == 0 {
                                    let form_id = typed_call!(
                                        leaf::FAMILY,
                                        0x0084_e3a0,
                                        leaf::word_at_c(e, station)
                                    );
                                    let name = e
                                        .vcall(station, SLOT_GET_EDITOR_ID, &args![])
                                        .u32();
                                    e.call(WARNING, &args![WORLDSPACE_WARNING, name, form_id]);
                                } else if world_space != 0 {
                                    if world_space == station_world {
                                        in_range = true;
                                        e.mem.set_u32(distance.addr(), minus_one);
                                    }
                                } else {
                                    e.with_stack(TELEPORT_PATH_SIZE, |e, path| {
                                        typed_call!(crate::pathing::FAMILY, 0x006f_48b0, crate::pathing::teleport::teleport_path_new(
                                                e,
                                                crate::word_as(path)
                                            ));
                                        let built = with_locations(
                                            e,
                                            reference,
                                            station,
                                            |e, to, from| {
                                                typed_call!(crate::pathing::FAMILY, 0x006d_4d20, crate::pathing::pathfind_solvers_c::build_teleport_door_path(
                                                        e,
                                                        crate::word_as(to),
                                                        crate::word_as(from),
                                                        path,
                                                        1u32,
                                                        0.0f32,
                                                        0u32,
                                                        1u32
                                                    ))
                                            },
                                        );
                                        if built {
                                            in_range = true;
                                            e.mem.set_u32(distance.addr(), minus_one);
                                            if !path_spaces_pass(e, path, Some(station_world)) {
                                                in_range = false;
                                            }
                                        }
                                        typed_call!(crate::pathing::FAMILY, 0x006f_4930, crate::pathing::teleport::teleport_path_dtor(
                                                e,
                                                crate::word_as(path)
                                            ));
                                    });
                                }
                            }
                            3 => {
                                if cell != 0 {
                                    e.with_stack(TELEPORT_PATH_SIZE, |e, path| {
                                        typed_call!(crate::pathing::FAMILY, 0x006f_48b0, crate::pathing::teleport::teleport_path_new(
                                                e,
                                                crate::word_as(path)
                                            ));
                                        let connected = same_cell(e, reference, station)
                                            || with_locations(
                                                e,
                                                reference,
                                                station,
                                                |e, to, from| {
                                                    typed_call!(crate::pathing::FAMILY, 0x006d_4d20, crate::pathing::pathfind_solvers_c::build_teleport_door_path(
                                                            e,
                                                            crate::word_as(to),
                                                            crate::word_as(from),
                                                            path,
                                                            2u32,
                                                            0.0f32,
                                                            0u32,
                                                            1u32
                                                        ))
                                                },
                                            );
                                        if connected {
                                            in_range = true;
                                            e.mem.set_u32(distance.addr(), minus_one);
                                            if !path_spaces_pass(e, path, None) {
                                                in_range = false;
                                            }
                                        }
                                        typed_call!(crate::pathing::FAMILY, 0x006f_4930, crate::pathing::teleport::teleport_path_dtor(
                                                e,
                                                crate::word_as(path)
                                            ));
                                    });
                                }
                            }
                            4 if same_cell(e, reference, station) => {
                                in_range = true;
                                e.mem.set_u32(distance.addr(), minus_one);
                            }
                            _ => {}
                        }
                        if in_range {
                            engine_core::typed_call!(crate::forms::FAMILY, 0x005a_e3d0, crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(e, crate::word_as(stations), crate::word_as(station_slot)));
                            if !distances.is_null() {
                                typed_call!(
                                    crate::forms::FAMILY,
                                    0x004f_f980,
                                    crate::forms::forms_016::fn_004ff980(e, distances, distance)
                                );
                            }
                        }
                    }
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                }
            });
        });
    }
    // Typed from 004ff980
    /// Adds a float to the front of a float list unless it is zero.
    pub fn fn_004ff980(e: &mut Engine, this: Ptr, value: Ptr) {
        let zero: f64 = e.global(ZERO);
        // `FCOMP; TEST AH,0x44; JP`: equal (ordered) means 0.0.
        if x87_load32(e.mem.u32(value.addr())) == zero {
            return;
        }
        let head = this.addr();
        if x87_load32(e.mem.u32(head)) == zero {
            let bits = x87_quiet_bits(e.mem.u32(value.addr()));
            e.mem.set_u32(head, bits);
            return;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let node = if block == 0 {
            0
        } else {
            typed_call!(
                crate::forms::FAMILY,
                0x004f_fa60,
                crate::forms::methods::initialize_offset_3(e, crate::word_as(block), this)
            )
            .addr()
        };
        let next = e.mem.u32(head + 4);
        e.mem.set_u32(node.wrapping_add(4), next);
        e.mem.set_u32(head + 4, node);
        let bits = x87_quiet_bits(e.mem.u32(value.addr()));
        e.mem.set_u32(head, bits);
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![
            entry!(0x004f_e890, self::fn_004fe890(Ptr, Ptr) -> bool),
            entry!(0x004f_f0e0, self::fn_004ff0e0(Ptr, Ptr)),
            entry!(
                0x004f_f1a0,
                self::bgs_talking_activator_get_radio_stations_in_range_of_ref(Ptr, Ptr, Ptr)
            ),
            entry!(0x004f_f980, self::fn_004ff980(Ptr, Ptr)),
        ]
    }
}

// =====================================================================
// Module: bgstextureset (source: bgstextureset.rs)
// Addresses: 005928a0, 00593140
// =====================================================================
pub mod bgstextureset {
    use engine_core::typed::leaf;
    use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

    /// The six texture paths (`TESTexture`s of 0xc bytes) from +0x38.
    const TEXTURES: u32 = 0x38;
    /// The null texture set (`011ca898`).
    const NULL_TEXTURE_SET: u32 = 0x011c_a898;
    /// `"NullTextureSet"` and `"Data\\Textures\\"`.
    const NULL_TEXTURE_SET_NAME: u32 = 0x0103_3eac;
    const TEXTURES_DIRECTORY: u32 = 0x0103_3e9c;
    /// The data handler (`011c3f2c`).
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    /// Chunk codes `005928a0` reads (the four characters, first byte lowest).
    const CHUNK_EDID: u32 = 0x4449_4445;
    const CHUNK_OBND: u32 = 0x444e_424f;
    const CHUNK_DNAM: u32 = 0x4d41_4e44;
    const CHUNK_DODT: u32 = 0x5444_4f44;
    const CHUNK_TX00: u32 = 0x3030_5854;
    const CHUNK_TX01: u32 = 0x3130_5854;
    const CHUNK_TX02: u32 = 0x3230_5854;
    const CHUNK_TX03: u32 = 0x3330_5854;
    const CHUNK_TX04: u32 = 0x3430_5854;
    const CHUNK_TX05: u32 = 0x3530_5854;
    // Typed from 00593140
    /// Creates and files the null texture set when none exists.
    pub fn bgs_texture_set_create_null_texture_set(e: &mut Engine) {
        if e.global::<u32>(NULL_TEXTURE_SET) != 0 {
            return;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xa0u32)
        );
        let set = if block != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0059_22e0,
                crate::forms::lifecycle::bgstextureset_bgstextureset(e, Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        e.set_global(NULL_TEXTURE_SET, set);
        let set = e.global::<u32>(NULL_TEXTURE_SET);
        e.vcall(set, 0x128, &args![0x28u32, 1u32]);
        let set = e.global::<u32>(NULL_TEXTURE_SET);
        e.vcall(set, 0x134, &args![NULL_TEXTURE_SET_NAME]);
        let set = e.global::<u32>(NULL_TEXTURE_SET);
        let data_handler = e.global::<u32>(DATA_HANDLER);
        typed_call!(
            crate::forms::FAMILY,
            0x0046_03b0,
            crate::forms::plugin_loading::add_form_to_data_handler(
                e,
                crate::word_as(data_handler),
                crate::word_as(set)
            )
        );
    }
    // Typed from 005928a0
    /// The texture set's record load, chunk by chunk.
    pub fn fn_005928a0(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
        let base = this.addr();
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5110,
            crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ab0,
            crate::forms::tesform::set_flag_8(e, crate::word_as(this), false)
        );
        loop {
            let chunk = typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, file)
            );
            if chunk == 0 {
                break;
            }
            match chunk {
                CHUNK_TX00 | CHUNK_TX01 | CHUNK_TX02 | CHUNK_TX03 | CHUNK_TX04 | CHUNK_TX05 => {
                    // The last character is the texture index.
                    let index = (chunk >> 24) - u32::from(b'0');
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_e3d0,
                        crate::forms::record_loaders::load_texture(
                            e,
                            Ptr::new(base + TEXTURES + index * 0xc),
                            file
                        )
                    );
                }
                CHUNK_DNAM => {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2840,
                        crate::forms::operations::tes_file_get_chunk_data_ov2(
                            e,
                            file,
                            Ptr::new(base + 0x84)
                        )
                    );
                }
                CHUNK_DODT => {
                    if e.mem.u32(base + 0x80) == 0 {
                        let block = typed_call!(
                            crate::crt::FAMILY,
                            0x0040_1000,
                            crate::crt::crt_a::operator_new(e, 0x24u32)
                        )
                        .addr();
                        let decal = if block != 0 {
                            typed_call!(
                                crate::forms::FAMILY,
                                0x0059_3240,
                                crate::forms::components::construct_4(e, Ptr::new(block))
                            )
                            .addr()
                        } else {
                            0
                        };
                        e.mem.set_u32(base + 0x80, decal);
                    }
                    let decal = e.mem.u32(base + 0x80);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0059_3450,
                        crate::forms::methods::tes_file_invoke_tes_file_get_chunk_data(
                            e,
                            Ptr::new(decal),
                            file
                        )
                    );
                }
                CHUNK_EDID => {
                    let size = typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(e, file)
                    );
                    e.with_stack(size, |e, name| {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0047_2890,
                            crate::forms::plugin_loading::read_sized_chunk(
                                e,
                                crate::word_as(file),
                                name,
                                0x200u32
                            )
                        );
                        e.vcall(base, 0x134, &args![name]);
                    });
                }
                CHUNK_OBND => {
                    e.vcall(base, 0xe0, &args![file]);
                }
                _ => {}
            }
            if !typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, file)
            ) {
                break;
            }
        }
        // The exe's stack: directory hash (8 bytes), archive path (0x104), name hash (8 bytes),
        // full path (0x104), one after the other.
        e.with_stack(0x218, |e, locals| {
            let directory_hash = locals.addr();
            let archive_path = locals.addr() + 8;
            let name_hash = locals.addr() + 0x10c;
            let full_path = locals.addr() + 0x114;
            for index in 0..6u32 {
                let text = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(base + TEXTURES + index * 0xc)
                    )
                );
                if text == 0 || e.mem.u8(text) == 0 {
                    continue;
                }
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        Ptr::new(full_path),
                        0x104u32,
                        Ptr::new(TEXTURES_DIRECTORY)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        Ptr::new(full_path),
                        0x104u32,
                        Ptr::new(text)
                    )
                );
                typed_call!(
                    crate::archives::FAMILY,
                    0x00af_4200,
                    crate::archives::paths::data_relative_path(
                        e,
                        Ptr::new(full_path),
                        Ptr::new(archive_path),
                        0x104u32
                    )
                );
                typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, directory_hash)
                );
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, name_hash));
                typed_call!(
                    crate::archives::FAMILY,
                    0x00af_d270,
                    crate::archives::finder::hash_path(
                        e,
                        Ptr::new(archive_path),
                        Ptr::new(directory_hash),
                        Ptr::new(name_hash)
                    )
                );
                let entry = typed_call!(
                    crate::archives::FAMILY,
                    0x00af_6540,
                    crate::archives::find_file::entry_of_type(
                        e,
                        1u8,
                        directory_hash,
                        name_hash,
                        archive_path
                    )
                );
                e.mem.set_u32(base + 0x88 + index * 4, entry);
            }
        });
        true
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![
            entry!(0x0059_3140, self::bgs_texture_set_create_null_texture_set()),
            entry!(0x0059_28a0, self::fn_005928a0(Ptr, Ptr) -> bool),
        ]
    }
}

// =====================================================================
// Module: medialocationcontroller (source: medialocationcontroller.rs)
// Addresses: 00596190
// =====================================================================
pub mod medialocationcontroller {
    use engine_core::typed::leaf;
    use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

    /// RTTI type descriptor `.?AVTESForm@@`.
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    /// RTTI type descriptor `.?AVMediaSet@@`.
    const TYPE_MEDIA_SET: u32 = 0x0118_6168;
    /// The warning printer (`005b5e40`, `cdecl`, format and arguments). In overridable.tsv.
    const PRINT_WARNING: u32 = 0x005b_5e40;
    /// "MASTERFILE: Could not find MediaSet (%08X) for %s."
    const MISSING_MEDIA_SET: u32 = 0x0103_4210;
    /// The form's vtable slot +0x90: fills a `BSStringT` with the form's name
    /// for the warning.
    const NAME_STRING_SLOT: u32 = 0x90;
    // Typed from 00596190
    /// Resolves each list item's form id and casts it to a media set.
    pub fn media_location_controller_init_item_list(e: &mut Engine, this: Ptr, list: u32) {
        let mut node = list;
        let mut previous = 0u32;
        // The exe's locals: +0 the form id, +4 the found set, +8 the string (8
        // bytes), +0x10 the copy of the id handed to 00905330.
        e.with_stack(0x14, |e, locals| {
            let base = locals.addr();
            let form_id = base;
            let found = base + 4;
            let string = base + 8;
            let copy = base + 0x10;
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                e.mem.set_u32(form_id, e.mem.u32(slot));
                let file = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4e60,
                    crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(-1i32))
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_5d50,
                    crate::forms::tesform::add_compile_index(
                        e,
                        crate::word_as(form_id),
                        crate::word_as(file)
                    )
                );
                let id = e.mem.u32(form_id);
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(id))
                );
                let set = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(form),
                        0u32,
                        crate::word_as(TYPE_TES_FORM),
                        crate::word_as(TYPE_MEDIA_SET),
                        0u32
                    )
                );
                e.mem.set_u32(found, set);
                if set == 0 {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37b0,
                        crate::magic::lifecycle::calendar_get_date_string(e, Ptr::new(string))
                    );
                    e.vcall(this.addr(), NAME_STRING_SLOT, &args![string]);
                    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
                    let id = e.mem.u32(form_id);
                    e.call(PRINT_WARNING, &args![MISSING_MEDIA_SET, id, text]);
                    if previous != 0 {
                        e.mem.set_u32(copy, e.mem.u32(form_id));
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0090_5330,
                            crate::ai::combat_behavior::remove_list_item_by_pointer(
                                e,
                                Ptr::new(previous),
                                Ptr::new(copy)
                            )
                        );
                        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
                    } else {
                        typed_call!(
                            crate::sky::FAMILY,
                            0x0063_f7b0,
                            crate::sky::runs::pop_first_node(e, Ptr::new(node))
                        );
                    }
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37d0,
                        crate::magic::lifecycle::destruct(e, Ptr::new(string))
                    );
                } else {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            Ptr::new(node),
                            crate::word_as(found)
                        )
                    );
                    previous = node;
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                }
            }
        });
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![entry!(
            0x0059_6190,
            self::media_location_controller_init_item_list(Ptr, u32)
        )]
    }
}

// =====================================================================
// Module: mediaset (source: mediaset.rs)
// Addresses: 00598bc0, 005991b0
// =====================================================================
pub mod mediaset {
    use engine_core::typed::leaf;
    use engine_core::x87::x87_quiet_bits;
    use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

    /// `"Data\\Music\\"`.
    const MUSIC_FOLDER: u32 = 0x0103_4470;

    /// `name` (four characters) as a chunk type.
    const fn chunk(name: &[u8; 4]) -> u32 {
        u32::from_le_bytes(*name)
    }

    /// The track name chunks and their tracks' offsets.
    const TRACK_NAMES: [(u32, u32); 6] = [
        (chunk(b"NAM2"), 0x48),
        (chunk(b"NAM3"), 0x58),
        (chunk(b"NAM4"), 0x68),
        (chunk(b"NAM5"), 0x78),
        (chunk(b"NAM6"), 0x88),
        (chunk(b"NAM7"), 0x98),
    ];
    /// The `float` chunks and their fields, in the exe's three groups.
    const FLOATS: [(u32, u32); 16] = [
        (chunk(b"NAM8"), 0x50),
        (chunk(b"NAM9"), 0x60),
        (chunk(b"NAM0"), 0x70),
        (chunk(b"ANAM"), 0x80),
        (chunk(b"BNAM"), 0x90),
        (chunk(b"CNAM"), 0xa0),
        (chunk(b"JNAM"), 0x54),
        (chunk(b"KNAM"), 0x64),
        (chunk(b"LNAM"), 0x74),
        (chunk(b"MNAM"), 0x84),
        (chunk(b"NNAM"), 0x94),
        (chunk(b"ONAM"), 0xa4),
        (chunk(b"DNAM"), 0xac),
        (chunk(b"ENAM"), 0xb0),
        (chunk(b"FNAM"), 0xb4),
        (chunk(b"GNAM"), 0xb8),
    ];

    /// A track name chunk: when not empty, `"Data\\Music\\"` (`0040c0e0`) plus
    /// the chunk's text (`BSStringT::operator+=`, `00404820`) in a local string
    /// that is set into the track (`BSStringT::Set`, `00438470`) and destroyed
    /// (`004037d0`).
    fn load_track_name(e: &mut Engine, file: Ptr, track: u32) {
        let size = typed_call!(
            crate::forms::FAMILY,
            0x0040_1660,
            crate::forms::records::get_tes_file_m_actual_chunk_size(e, file)
        );
        if size == 0 {
            return;
        }
        let size = typed_call!(
            crate::forms::FAMILY,
            0x0040_1660,
            crate::forms::records::get_tes_file_m_actual_chunk_size(e, file)
        );
        e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), text, 0u32)
            );
            e.with_stack(8, |e, path| {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_c0e0,
                    crate::magic::lifecycle::construct(e, path, MUSIC_FOLDER)
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_4820,
                    crate::magic::operations::bs_string_append(e, path, text)
                );
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_8470,
                    crate::extra_data::object_templates::bs_string_t_set(
                        e,
                        crate::word_as(track),
                        crate::word_as(path)
                    )
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, path)
                );
            });
        });
    }
    // Typed from 00598bc0
    /// The media set's record load, chunk by chunk.
    pub fn media_set_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
        let base = this.addr();
        let kind = e.mem.alloc(4);
        e.mem.set_u32(kind, 0);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5110,
            crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ab0,
            crate::forms::tesform::set_flag_8(e, crate::word_as(this), false)
        );
        loop {
            let chunk_type = typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, file)
            );
            if chunk_type == 0 {
                break;
            }
            if let Some(&(_, track)) = TRACK_NAMES.iter().find(|(c, _)| *c == chunk_type) {
                load_track_name(e, file, base + track);
            } else if let Some(&(_, field)) = FLOATS.iter().find(|(c, _)| *c == chunk_type) {
                let value = e.with_stack(4, |e, slot| {
                    e.mem.set_f32(slot.addr(), 0.0);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(e, file, slot)
                    );
                    e.mem.u32(slot.addr())
                });
                e.mem.set_u32(base + field, x87_quiet_bits(value));
            } else if chunk_type == chunk(b"NAM1") {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(e, file, Ptr::new(kind))
                );
                e.mem.set_u32(base + 0x44, e.mem.u32(kind));
            } else if chunk_type == chunk(b"HNAM") || chunk_type == chunk(b"INAM") {
                let id = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), 0);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(e, file, slot)
                    );
                    e.mem.u32(slot.addr())
                });
                let field = if chunk_type == chunk(b"HNAM") {
                    0xbc
                } else {
                    0xc0
                };
                e.mem.set_u32(base + field, id);
            } else if chunk_type == chunk(b"PNAM") {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_61f0,
                    crate::forms::tesform::load_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(file),
                        base + 0xa8,
                        1u16
                    )
                );
            } else if chunk_type == chunk(b"EDID") {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(e, file)
                );
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            text,
                            0x200u32
                        )
                    );
                    e.vcall(base, 0x134, &args![text]);
                });
            } else if chunk_type == chunk(b"OBND") {
                e.vcall(base, 0xe0, &args![file]);
            } else if chunk_type == chunk(b"FULL") {
                let full = if this.is_null() { 0 } else { base + 0x18 };
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(full),
                        crate::word_as(file)
                    )
                );
            }
            if !typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, file)
            ) {
                break;
            }
        }
        e.mem.free(kind);
        true
    }
    // Typed from 005991b0
    /// Saves the media set's names, tracks, floats and form ids.
    pub fn media_set_save(e: &mut Engine, this: Ptr) {
        let base = this.addr();
        typed_call!(
            crate::forms::FAMILY,
            0x0048_55a0,
            crate::forms::tesform::start_form(e, crate::word_as(this))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_7010,
            crate::forms::methods::tes_full_name_save(e, Ptr::new(base + 0x18))
        );
        let kind = e.mem.u32(base + 0x44);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, chunk(b"NAM1"), kind)
        );
        for (tag, offset) in TRACK_NAMES {
            let name = base + offset;
            let length = engine_core::typed_call!(
                crate::magic::FAMILY,
                0x004048e0,
                crate::magic::methods::effectitem_query_offset(e, crate::word_as(name))
            );
            if length != 0 {
                let length = engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x004048e0,
                    crate::magic::methods::effectitem_query_offset(e, crate::word_as(name))
                );
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_56f0,
                    crate::forms::tesform::add_chunk_array(
                        e,
                        tag,
                        crate::word_as(text),
                        length.wrapping_add(1)
                    )
                );
            }
        }
        let save_float = |e: &mut Engine, (tag, offset): (u32, u32)| {
            let value = x87_quiet_bits(e.mem.u32(base + offset));
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(e, tag, value)
            );
        };
        for entry in &FLOATS[..12] {
            save_float(e, *entry);
        }
        let flag = e.mem.u8(base + 0xa8);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_58f0,
            crate::forms::tesform::add_chunk_byte(e, chunk(b"PNAM"), u32::from(flag))
        );
        for entry in &FLOATS[12..] {
            save_float(e, *entry);
        }
        for (tag, offset) in [(chunk(b"HNAM"), 0xbcu32), (chunk(b"INAM"), 0xc0)] {
            let form = e.mem.u32(base + offset);
            if form != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_5910,
                    crate::forms::tesform::add_chunk_word(e, tag, id)
                );
            }
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5e00,
            crate::forms::tesform::save_data(e, crate::word_as(this))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5680,
            crate::forms::tesform::close_form(e, crate::word_as(this))
        );
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![
            entry!(0x0059_8bc0, self::media_set_load(Ptr, Ptr) -> bool),
            entry!(0x0059_91b0, self::media_set_save(Ptr)),
        ]
    }
}

// =====================================================================
// Module: creaturesounds (source: creaturesounds.rs)
// Addresses: 005f0480
// =====================================================================
pub mod creaturesounds {
    use engine_core::typed::leaf;
    use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

    /// The chunk tags `CSDI`, `CSDF` and `CSDC`.
    const CHUNK_CSDI: u32 = 0x4944_5343;
    const CHUNK_CSDF: u32 = 0x4644_5343;
    const CHUNK_CSDC: u32 = 0x4344_5343;
    /// The type descriptors the cast passes (source and target type).
    const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
    const CAST_TARGET_TYPE: u32 = 0x0118_32fc;
    /// Byte offset of the creature's vtable slot whose result the warning prints
    /// as `%s` (no stack words).
    const NAME_FOR_WARNING_SLOT: u32 = 0x130;
    /// `005b5e40` (`cdecl`, variable): prints a warning. In overridable.tsv.
    const PRINT_WARNING: u32 = 0x005b_5e40;
    /// The warning's format string, "AUDIO: Unable to find CreatureSound ID
    /// (%08X) for creature '%s' (%08X)." (`010475a0`).
    const UNKNOWN_SOUND_FORMAT: u32 = 0x0104_75a0;
    // Typed from 005f0480
    /// Loads one creature sound, resolving its form id.
    pub fn creature_sounds_load_creature_sound(
        e: &mut Engine,
        this: Ptr,
        file: Ptr,
        sound_type: u32,
        creature: Ptr,
    ) -> bool {
        let mut loaded = false;
        if file.is_null() {
            return loaded;
        }
        let mut sound: u32 = 0;
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, file)
        ) == CHUNK_CSDI
        {
            e.with_stack(4, |e, form_id| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(e, file, form_id)
                );
                sound = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 8u32)
                )
                .addr();
                if e.mem.u32(form_id.addr()) == 0 {
                    e.mem.set_u32(sound, 0);
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_5d50,
                        crate::forms::tesform::add_compile_index(
                            e,
                            crate::word_as(form_id),
                            crate::word_as(file)
                        )
                    );
                    let id = e.mem.u32(form_id.addr());
                    let form = typed_call!(
                        crate::forms::FAMILY,
                        0x0048_39c0,
                        crate::forms::tesform::form_by_id(e, crate::word_as(id))
                    );
                    let cast = typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_43fb,
                        crate::crt::rtti::rt_dyn_cast(
                            e,
                            crate::word_as(form),
                            0u32,
                            crate::word_as(CAST_SOURCE_TYPE),
                            crate::word_as(CAST_TARGET_TYPE),
                            0u32
                        )
                    );
                    e.mem.set_u32(sound, cast);
                    if e.mem.u32(sound) == 0 {
                        let word =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, creature));
                        let name = e
                            .vcall(creature.addr(), NAME_FOR_WARNING_SLOT, &args![])
                            .u32();
                        let id = e.mem.u32(form_id.addr());
                        e.call(PRINT_WARNING, &args![UNKNOWN_SOUND_FORMAT, id, name, word]);
                    }
                }
            });
            typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, file)
            );
        } else if typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, file)
        ) == CHUNK_CSDF
        {
            e.with_stack(0x104, |e, name| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        name,
                        0x104u32
                    )
                );
                sound = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 8u32)
                )
                .addr();
                let found = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_3570,
                    crate::forms::record_values::tessound_query_sound_list(e, crate::word_as(name))
                );
                e.mem.set_u32(sound, found);
            });
            typed_call!(
                crate::forms::FAMILY,
                0x0047_26f0,
                crate::forms::components::tes_file_next_chunk(e, file)
            );
        }
        if sound != 0 {
            if typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, file)
            ) == CHUNK_CSDC
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        Ptr::new(sound.wrapping_add(4)),
                        1u32
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x005f_0900,
                    crate::forms::run_005e::creature_sounds_add(
                        e,
                        crate::word_as(this),
                        crate::word_as(sound),
                        sound_type as i32
                    )
                );
                loaded = true;
            } else {
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, Ptr::new(sound))
                );
            }
        }
        loaded
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![entry!(
            0x005f_0480,
            self::creature_sounds_load_creature_sound(Ptr, Ptr, u32, Ptr) -> bool
        )]
    }
}

// =====================================================================
// Module: bgstextureusemap (source: bgstextureusemap.rs)
// Addresses: 004aa900
// =====================================================================
pub mod bgstextureusemap {
    use engine_core::typed::leaf;
    use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

    /// `BSFile::Open` (Xbox PDB, `00aff300`; `RET 8`), `bool` in `AL`.
    /// NOT converted — stays e.call.
    const BS_FILE_OPEN: u32 = 0x00af_f300;
    /// The PC size of the `BSFile` the function keeps on its stack.
    const BS_FILE_STACK_SIZE: u32 = 0x158;
    const KEY_RTTI: u32 = 0x011f_444c;
    /// The user count of the record's list (`005ae380`, on `UserList`).
    /// NOT converted — stays e.call.
    const LIST_COUNT: u32 = 0x005a_e380;
    /// Format string for one texture entry.
    const TEXTURE_LINE: u32 = 0x0101_f534;
    /// Format string for one user entry.
    const USER_LINE: u32 = 0x0101_f524;
    /// `"\r\n"`.
    const END_LINE: u32 = 0x0101_f520;
    // Typed from 004aa900
    /// Writes the texture use map's entries as text lines to a file.
    pub fn bgs_texture_use_map_write_to_file(e: &mut Engine, this: Ptr, name: Ptr) -> bool {
        let map = this.addr() + 4; // UserMap at +4
        e.with_stack(BS_FILE_STACK_SIZE, |e, file| {
            let mut opened = false;
            typed_call!(
                crate::archives::FAMILY,
                0x00b0_0260,
                crate::archives::files::construct(e, file, name, 1u32, 0x400u32, 1u8)
            );
            if e.call(BS_FILE_OPEN, &args![file, 0u32, 0u32]).bool() {
                opened = true;
                e.with_stack(0xc, |e, locals| {
                    let position = locals;
                    let key = locals.byte_add(4);
                    let value = locals.byte_add(8);
                    let first = typed_call!(
                        crate::scene::FAMILY,
                        0x004b_9ba0,
                        crate::scene::maths::map_first(e, Ptr::new(map))
                    );
                    e.mem.set_u32(position.addr(), first);
                    while e.mem.u32(position.addr()) != 0 {
                        e.mem.set_u32(key.addr(), 0);
                        e.mem.set_u32(value.addr(), 0);
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006b_7f20,
                            crate::pathing::navmesh_info_map::map_step(
                                e,
                                Ptr::new(map),
                                position,
                                key,
                                value
                            )
                        );
                        let key_word = e.mem.u32(key.addr());
                        let texture = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0065_3270,
                            crate::dispatch::scene::cast_if(e, KEY_RTTI, key_word)
                        );
                        let data = e.mem.u32(value.addr());
                        if texture == 0 || data == 0 {
                            continue;
                        }
                        write_texture(e, file, texture, data);
                    }
                });
                typed_call!(
                    crate::archives::FAMILY,
                    0x00af_fd10,
                    crate::archives::files::close(e, file)
                );
            }
            typed_call!(
                crate::archives::FAMILY,
                0x00af_f240,
                crate::archives::files::destruct(e, file)
            );
            opened
        })
    }

    /// One texture's lines of `bgs_texture_use_map_write_to_file`.
    fn write_texture(e: &mut Engine, file: Ptr, texture: u32, data: u32) {
        e.with_stack(8, |e, text| {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37b0,
                crate::magic::lifecycle::calendar_get_date_string(e, text)
            );
            // TEX_USER_DATA (Xbox PDB): ulTextureSize +4, UserList +8.
            let users = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(data + 8))
            ))
            .u32();
            let size = e.mem.u32(data + 4);
            let object = e.vcall(texture, 0x9c, &[]).u32();
            let texture_text = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, Ptr::new(object))
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_6f60,
                crate::magic::methods::format_string(
                    e,
                    &args![text, TEXTURE_LINE, texture_text, size, users]
                );
                words text, TEXTURE_LINE, texture_text, size, users
            );
            typed_call!(
                crate::archives::FAMILY,
                0x00af_fbb0,
                crate::archives::files::write(e, file, text, 1u8)
            );
            let mut node = data + 8;
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let form = e.mem.u32(item);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                let slot_text = e.vcall(form, 0x130, &[]).u32();
                let form_text = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_0e30,
                    crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                        e,
                        Ptr::new(form)
                    )
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_6f60,
                    crate::magic::methods::format_string(
                        e,
                        &args![text, USER_LINE, form_text, slot_text, form_id]
                    );
                    words text, USER_LINE, form_text, slot_text, form_id
                );
                typed_call!(
                    crate::archives::FAMILY,
                    0x00af_fbb0,
                    crate::archives::files::write(e, file, text, 1u8)
                );
            }
            typed_call!(
                crate::magic::FAMILY,
                0x0040_6f60,
                crate::magic::methods::format_string(e, &args![text, END_LINE]);
                words text, END_LINE
            );
            typed_call!(
                crate::archives::FAMILY,
                0x00af_fbb0,
                crate::archives::files::write(e, file, text, 1u8)
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, text)
            );
        });
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![entry!(
            0x004a_a900,
            self::bgs_texture_use_map_write_to_file(Ptr, Ptr) -> bool
        )]
    }
}

// =====================================================================
// Module: gameplayformulas (source: gameplayformulas.rs)
// Addresses: 00648090, 00648230, 00648810, 00648c10, 00648cb0, 00648d70,
//            00648e30, 00648e50, 00648ea0, 00648fa0, 00649050
// =====================================================================
pub mod gameplayformulas {
    use engine_core::x87::{
        x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
    };
    use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

    /// The two doubles `fn_00648c10` scales and offsets by (0.5 and 10.0 in the exe).
    const SCALE_DOUBLE: u32 = 0x0101_1588;
    const OFFSET_DOUBLE: u32 = 0x0102_0758;
    /// The exe's `double` constants these formulas read.
    const HUNDRED: u32 = 0x0101_7a40;
    const TEN: u32 = OFFSET_DOUBLE;
    const HALF: u32 = SCALE_DOUBLE;
    const TENTH: u32 = 0x0101_ffa0;
    const FIFTH: u32 = 0x0101_8a90;
    const SEVEN_TENTHS: u32 = 0x0104_ee98;

    /// The bits of a float setting's value (`00403e20` answers its address).
    fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
        let at = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, setting)
        );
        e.mem.u32(at)
    }

    /// `*out = setting * (*out * factor) + *out` as `FLD [out]; FMUL factor;
    /// FSTP double; FLD [setting]; FMUL double; FADD [out]; FSTP [out]`.
    fn grow_factor_last(e: &mut Engine, out: u32, factor: u32, setting: u32) {
        let product = x87_mul(x87_load32(e.mem.u32(out)), x87_m32(factor));
        let value = setting_bits(e, setting);
        let product = x87_mul(x87_load32(value), product);
        let sum = x87_add(product, x87_m32(e.mem.u32(out)));
        e.mem.set_u32(out, x87_store32(sum));
    }

    /// `setting * (*from * factor)` as `FLD [from]; FMUL factor; FSTP double;
    /// FLD [setting]; FMUL double`, unrounded.
    fn scaled_term(e: &mut Engine, from: u32, factor: u32, setting: u32) -> f64 {
        let product = x87_mul(x87_load32(e.mem.u32(from)), x87_m32(factor));
        let value = setting_bits(e, setting);
        x87_mul(x87_load32(value), product)
    }
    // Typed from 00648090
    /// The repaired condition from the skill and two conditions.
    pub fn game_play_formulas_get_repaired_condition(
        e: &mut Engine,
        skill: i32,
        first: f32,
        second: f32,
        out: Ptr,
    ) -> f32 {
        let ten = e.global::<f64>(TEN);
        let hundred = e.global::<f64>(HUNDRED);
        let first = x87_store32(x87_div(x87_load32(first.to_bits()), ten));
        let second = x87_store32(x87_div(x87_load32(second.to_bits()), ten));
        let high = setting_bits(e, 0x011c_ffa0);
        let low = setting_bits(e, 0x011d_0880);
        let difference = x87_sub(x87_load32(high), x87_m32(low));
        let skill_part = x87_store32(x87_div(x87_mul(difference, f64::from(skill)), hundred));
        let mult = setting_bits(e, 0x011d_0748);
        let lesser = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                f32::from_bits(x87_quiet_bits(first)),
                f32::from_bits(x87_quiet_bits(second))
            )
        );
        let lesser_part = x87_store32(x87_mul(f64::from(lesser), x87_m32(mult)));
        let unused_base = setting_bits(e, 0x011d_0ff0);
        let unused_high = setting_bits(e, 0x011d_018c);
        let unused_low = setting_bits(e, 0x011d_0ff0);
        let unused = x87_sub(x87_load32(unused_high), x87_m32(unused_low));
        let unused = x87_div(x87_mul(unused, f64::from(skill)), hundred);
        let _ = x87_store32(x87_add(unused, x87_m32(unused_base)));
        let greater = x87_store32(f64::from(typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(
                e,
                f32::from_bits(x87_quiet_bits(first)),
                f32::from_bits(x87_quiet_bits(second))
            )
        )));
        let base = setting_bits(e, 0x011d_0880);
        let condition = x87_add(x87_load32(greater), x87_m32(base));
        let condition = x87_add(condition, x87_m32(skill_part));
        let condition = x87_store32(x87_add(condition, x87_m32(lesser_part)));
        if !out.is_null() {
            let one = 1.0f32.to_bits();
            let scaled = x87_store32(x87_mul(x87_load32(condition), hundred));
            let value = typed_call!(
                crate::forms::FAMILY,
                0x004b_d510,
                crate::forms::inventory_stacks::round_to_multiple(
                    e,
                    f32::from_bits(x87_quiet_bits(scaled)),
                    f32::from_bits(one)
                )
            );
            let condition_percent = crate::crt::low_word(typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, f64::from(value))
            )) as i32;
            let scaled = x87_store32(x87_mul(x87_load32(greater), hundred));
            let value = typed_call!(
                crate::forms::FAMILY,
                0x004b_d510,
                crate::forms::inventory_stacks::round_to_multiple(
                    e,
                    f32::from_bits(x87_quiet_bits(scaled)),
                    f32::from_bits(one)
                )
            );
            let greater_percent = crate::crt::low_word(typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, f64::from(value))
            )) as i32;
            if condition_percent <= greater_percent {
                let raised = x87_add(x87_load32(greater), e.global::<f64>(TENTH));
                let low = setting_bits(e, 0x011d_0ff0);
                let numerator = x87_mul(x87_sub(raised, x87_load32(low)), hundred);
                let high = setting_bits(e, 0x011d_018c);
                let low = setting_bits(e, 0x011d_0ff0);
                let denominator = x87_sub(x87_load32(high), x87_m32(low));
                let ratio = x87_div(numerator, denominator);
                let word = crate::crt::low_word(typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, ratio)
                )) as u32;
                e.mem.set_u32(out.addr(), word);
            }
        }
        let answer = x87_store32(x87_mul(x87_load32(condition), ten));
        f32::from_bits(x87_quiet_bits(answer))
    }
    // Typed from 00648230
    /// The repair cost from the skill, a condition and a value.
    pub fn game_play_formulas_get_repair_cost(
        e: &mut Engine,
        skill: i32,
        condition: f32,
        value: f32,
    ) -> i32 {
        let ten = e.global::<f64>(TEN);
        let hundred = e.global::<f64>(HUNDRED);
        let base = setting_bits(e, 0x011d_0ff0);
        let high = setting_bits(e, 0x011d_018c);
        let low = setting_bits(e, 0x011d_0ff0);
        let skill_part = x87_sub(x87_load32(high), x87_m32(low));
        let skill_part = x87_div(x87_mul(skill_part, f64::from(skill)), hundred);
        let skill_part = x87_store32(x87_add(skill_part, x87_m32(base)));
        let condition = x87_store32(x87_div(x87_load32(condition.to_bits()), ten));
        let mult = setting_bits(e, 0x011d_1158);
        let scale = x87_mul(x87_load32(mult), x87_m32(value.to_bits()));
        let share = x87_sub(x87_load32(skill_part), x87_m32(condition));
        let share = x87_div(share, ten);
        let cost = x87_store32(x87_mul(scale, share));
        // FCOMP; FNSTSW; TEST AH,0x41; JNZ: only above 0.5.
        if x87_load32(cost) > e.global::<f64>(HALF) {
            let rounded = typed_call!(
                crate::forms::FAMILY,
                0x004b_d510,
                crate::forms::inventory_stacks::round_to_multiple(
                    e,
                    f32::from_bits(x87_quiet_bits(cost)),
                    1.0f32
                )
            );
            let whole = crate::crt::low_word(typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, f64::from(rounded))
            )) as u32;
            return typed_call!(
                crate::forms::FAMILY,
                0x0064_7b70,
                crate::forms::methods::object_get_3(e, whole as i32, 1i32)
            );
        }
        0
    }
    // Typed from 00648810
    /// The one-value formula through the combine helper.
    #[allow(clippy::too_many_arguments)]
    pub fn fn_00648810(
        e: &mut Engine,
        out: Ptr,
        second: f32,
        third: f32,
        mode: u32,
        flag: bool,
        first_factor: f32,
        second_factor: f32,
        third_factor: f32,
        other_flag: bool,
    ) {
        let a = out.addr();
        let (f1, f2, f3) = (
            first_factor.to_bits(),
            second_factor.to_bits(),
            third_factor.to_bits(),
        );
        let base = setting_bits(e, 0x011d_198c);
        // FLD1; FDIVRP (DE F1): one over the setting.
        let inverse = x87_store32(x87_div(1.0, x87_load32(base)));
        let ratio = x87_div(x87_load32(third.to_bits()), x87_m32(second.to_bits()));
        let divisor = setting_bits(e, 0x011d_1998);
        let value = x87_store32(x87_div(ratio, x87_load32(divisor)));
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x004d_d130,
            crate::dispatch::forward::renderer_forward_powf(
                e,
                f32::from_bits(x87_quiet_bits(value)),
                f32::from_bits(x87_quiet_bits(inverse))
            )
        );
        e.mem.set_u32(a, x87_store32(f64::from(result)));
        // `setting * (*out * factor) * third_factor` through `s0108`, added.
        let chained = |e: &mut Engine, factor: u32, setting: u32| {
            let term = scaled_term(e, a, factor, setting);
            let term = x87_mul(term, x87_m32(f3));
            let value = setting_bits(e, 0x011d_0108);
            let term = x87_mul(x87_load32(value), term);
            let sum = x87_add(term, x87_m32(e.mem.u32(a)));
            e.mem.set_u32(a, x87_store32(sum));
        };
        match mode.wrapping_sub(1) {
            0 | 1 => {
                if mode == 1 && !flag && !other_flag {
                    grow_factor_last(e, a, f1, 0x011d_0f3c);
                }
                if flag && !other_flag {
                    grow_factor_last(e, a, f2, 0x011c_ff40);
                }
            }
            2 => grow_factor_last(e, a, f3, 0x011d_0108),
            3 => {
                if !flag && !other_flag {
                    chained(e, f1, 0x011d_0f3c);
                } else {
                    grow_factor_last(e, a, f3, 0x011d_0108);
                }
            }
            4 => {
                if flag && !other_flag {
                    chained(e, f2, 0x011c_ff40);
                } else {
                    grow_factor_last(e, a, f3, 0x011d_0108);
                }
            }
            _ => {}
        }
    }
    // Typed from 00648c10
    /// A whole number from a scaled float, plus one when odd.
    pub fn fn_00648c10(e: &mut Engine, first: i32, second: i32) -> i32 {
        let scaled = x87_mul(f64::from(first), e.mem.f64(SCALE_DOUBLE));
        let sum = x87_store32(x87_add(scaled, e.mem.f64(OFFSET_DOUBLE)));
        let value = typed_call!(
            crate::crt::FAMILY,
            0x0040_6cc0,
            crate::crt::game_wrappers::floor_float_copy(e, f32::from_bits(x87_quiet_bits(sum)))
        );
        let mut result = crate::crt::low_word(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, f64::from(value))
        )) as i32;
        if second % 2 == 0 && first % 2 == 1 {
            result = result.wrapping_add(1);
        }
        result
    }
    // Typed from 00648cb0
    /// A multiplier by kind and type, from a table or 1.0.
    pub fn fn_00648cb0(e: &mut Engine, kind: u32, kind_type: u32, flag: bool) -> f32 {
        let table = match kind_type {
            0x10 if flag => 0x0119_b310u32,
            0x10 => 0x0119_b324,
            0x18 => 0x0119_b338,
            _ => return 1.0,
        };
        let setting = e.global::<u32>(table.wrapping_add(kind.wrapping_mul(4)));
        f32::from_bits(x87_quiet_bits(setting_bits(e, setting)))
    }
    // Typed from 00648d70
    /// Splits two floats and a percentage into three out weights.
    pub fn fn_00648d70(
        e: &mut Engine,
        first_out: Ptr,
        second_out: Ptr,
        third_out: Ptr,
        first: f32,
        second: f32,
        percent: i32,
    ) {
        let hundred = e.global::<f64>(HUNDRED);
        let seven = e.global::<f64>(SEVEN_TENTHS);
        let fifth = e.global::<f64>(FIFTH);
        let tenth = e.global::<f64>(TENTH);
        let (first, second) = (first.to_bits(), second.to_bits());
        let low = |percent_part: f64| {
            let total = x87_mul(percent_part, seven);
            // FLD x; FLD1; FSUBRP (DE E1): one minus x.
            let term = x87_mul(x87_sub(1.0, x87_load32(first)), fifth);
            let total = x87_add(total, term);
            let term = x87_mul(x87_sub(1.0, x87_load32(second)), tenth);
            x87_store32(x87_add(total, term))
        };
        let value = low(x87_div(f64::from(percent), hundred));
        e.mem.set_u32(first_out.addr(), value);
        // FSUBR double: 100 minus the percentage.
        let rest = x87_div(x87_sub(hundred, f64::from(percent)), hundred);
        let total = x87_mul(rest, seven);
        let total = x87_add(total, x87_mul(x87_load32(first), fifth));
        let total = x87_add(total, x87_mul(x87_load32(second), tenth));
        e.mem.set_u32(second_out.addr(), x87_store32(total));
        let value = low(x87_div(f64::from(percent), hundred));
        e.mem.set_u32(third_out.addr(), value);
    }
    // Typed from 00648e30
    /// The wound value times a half, rounded to a float.
    pub fn game_play_formulas_get_pain_caused_by_wound(e: &mut Engine, value: f32) -> f32 {
        let product = x87_mul(x87_load32(value.to_bits()), e.global::<f64>(HALF));
        f32::from_bits(x87_quiet_bits(x87_store32(product)))
    }
    // Typed from 00648e50
    /// A product of two float helpers over a ratio of the arguments.
    pub fn fn_00648e50(e: &mut Engine, first: f32, second: f32, third: f32) -> f32 {
        let difference = x87_sub(x87_load32(second.to_bits()), x87_m32(third.to_bits()));
        let ratio = x87_store32(x87_div(difference, x87_m32(second.to_bits())));
        let inner = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, 0.0f32, f32::from_bits(x87_quiet_bits(ratio)))
        );
        let inner = x87_store32(f64::from(inner));
        let outer = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, 1.0f32, f32::from_bits(inner))
        );
        let outer = x87_store32(f64::from(outer));
        let product = x87_store32(x87_mul(x87_load32(first.to_bits()), x87_m32(outer)));
        f32::from_bits(x87_quiet_bits(product))
    }
    // Typed from 00648ea0
    /// A chance in percent from two floats and a whole number.
    pub fn fn_00648ea0(e: &mut Engine, first: f32, second: f32, third: i32) -> i32 {
        let hundred = e.global::<f64>(HUNDRED);
        let scale = setting_bits(e, 0x011d_0c90);
        let offset = setting_bits(e, 0x011d_07c0);
        let term = x87_sub(x87_load32(first.to_bits()), x87_m32(offset));
        let term = x87_div(x87_mul(term, x87_m32(scale)), hundred);
        // FLD1; FADDP.
        let first_factor = x87_store32(x87_add(term, 1.0));
        let scale = setting_bits(e, 0x011d_1110);
        let offset = setting_bits(e, 0x011d_0a24);
        let term = x87_sub(x87_load32(second.to_bits()), x87_m32(offset));
        let term = x87_div(x87_mul(term, x87_m32(scale)), hundred);
        let second_factor = x87_store32(x87_add(term, 1.0));
        let rest = 100i32.wrapping_sub(third);
        let third_factor = x87_store32(x87_div(f64::from(rest), hundred));
        let chance = x87_mul(x87_load32(first_factor), x87_m32(second_factor));
        let chance = x87_store32(x87_mul(chance, x87_m32(third_factor)));
        let limit = setting_bits(e, 0x011d_00f0);
        // FLD chance; FLD limit; FCOMPP; TEST AH,5; JP: rounded unless the
        // limit is below the chance.
        if x87_load32(limit) < x87_load32(chance) {
            return 100;
        }
        let value = x87_mul(x87_load32(chance), hundred);
        let value = x87_add(value, e.global::<f64>(HALF));
        crate::crt::low_word(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        )) as i32
    }
    // Typed from 00648fa0
    /// Two surgery attempt percentages from a value and a level.
    pub fn game_play_formulas_get_surgery_auto_attempt_percentages(
        e: &mut Engine,
        first_out: Ptr,
        second_out: Ptr,
        value: i32,
        level: u8,
        other: f32,
    ) {
        let hundred = e.global::<f64>(HUNDRED);
        let half = e.global::<f64>(HALF);
        let share = x87_div(x87_mul(f64::from(value), hundred), hundred);
        // FLD1; FADDP; FMULP.
        let bonus = x87_add(x87_mul(f64::from(level), half), 1.0);
        let first = x87_store32(x87_mul(share, bonus));
        let owner = typed_call!(
            crate::forms::FAMILY,
            0x0047_6c00,
            crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
        );
        let result = typed_call!(
            crate::forms::FAMILY,
            0x0047_6b90,
            crate::forms::inventory_updates::bgsdestructibleobjectform_query_two_pow_32(
                e,
                owner,
                0.0f32,
                f32::from_bits(x87_quiet_bits(first))
            )
        );
        e.mem
            .set_u32(first_out.addr(), x87_store32(f64::from(result)));
        let part = x87_div(x87_sub(f64::from(value), hundred), hundred);
        let other_part = x87_div(x87_sub(x87_load32(other.to_bits()), hundred), hundred);
        let product = x87_mul(x87_mul(part, other_part), hundred);
        // FLD1; FSUBRP (DE E1): one minus the half byte; FMULP.
        let malus = x87_sub(1.0, x87_mul(f64::from(level), half));
        let second = x87_store32(x87_mul(product, malus));
        let owner = typed_call!(
            crate::forms::FAMILY,
            0x0047_6c00,
            crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
        );
        let result = typed_call!(
            crate::forms::FAMILY,
            0x0047_6b90,
            crate::forms::inventory_updates::bgsdestructibleobjectform_query_two_pow_32(
                e,
                owner,
                0.0f32,
                f32::from_bits(x87_quiet_bits(second))
            )
        );
        e.mem
            .set_u32(second_out.addr(), x87_store32(f64::from(result)));
    }
    // Typed from 00649050
    /// The buy and sell barter multipliers from a whole number.
    pub fn game_play_formulas_get_barter_multipliers(
        e: &mut Engine,
        value: i32,
        buy: Ptr,
        sell: Ptr,
    ) {
        let hundred = e.global::<f64>(HUNDRED);
        for (out, base, mult) in [
            (buy.addr(), 0x011d_03c4u32, 0x011d_040cu32),
            (sell.addr(), 0x011d_0760, 0x011d_0370),
        ] {
            let base = setting_bits(e, base);
            let mult = setting_bits(e, mult);
            let product = x87_div(x87_mul(f64::from(value), x87_m32(mult)), hundred);
            let sum = x87_add(product, x87_m32(base));
            e.mem.set_u32(out, x87_store32(sum));
        }
    }

    pub fn funcs() -> Vec<(u32, AbiFn)> {
        vec![
            entry!(
                0x0064_8090,
                self::game_play_formulas_get_repaired_condition(i32, f32, f32, Ptr) -> f32
            ),
            entry!(
                0x0064_8230,
                self::game_play_formulas_get_repair_cost(i32, f32, f32) -> i32
            ),
            entry!(
                0x0064_8810,
                self::fn_00648810(Ptr, f32, f32, u32, bool, f32, f32, f32, bool)
            ),
            entry!(0x0064_8c10, self::fn_00648c10(i32, i32) -> i32),
            entry!(0x0064_8cb0, self::fn_00648cb0(u32, u32, bool) -> f32),
            entry!(0x0064_8d70, self::fn_00648d70(Ptr, Ptr, Ptr, f32, f32, i32)),
            entry!(
                0x0064_8e30,
                self::game_play_formulas_get_pain_caused_by_wound(f32) -> f32
            ),
            entry!(0x0064_8e50, self::fn_00648e50(f32, f32, f32) -> f32),
            entry!(0x0064_8ea0, self::fn_00648ea0(f32, f32, i32) -> i32),
            entry!(
                0x0064_8fa0,
                self::game_play_formulas_get_surgery_auto_attempt_percentages(
                    Ptr, Ptr, i32, u8, f32
                )
            ),
            entry!(
                0x0064_9050,
                self::game_play_formulas_get_barter_multipliers(i32, Ptr, Ptr)
            ),
        ]
    }
}

pub use bgstalkingactivator::bgs_talking_activator_get_radio_stations_in_range_of_ref;
pub use bgstalkingactivator::fn_004fe890;
pub use bgstalkingactivator::fn_004ff0e0;
pub use bgstalkingactivator::fn_004ff980;
pub use bgstextureset::bgs_texture_set_create_null_texture_set;
pub use bgstextureset::fn_005928a0;
pub use bgstextureusemap::bgs_texture_use_map_write_to_file;
pub use bgstouchspellform::bgs_touch_spell_form_init_item;
pub use bgsworldlocation::bgs_world_location_get_distance;
pub use bgsworldlocation::bgs_world_location_get_distance_squared;
pub use bgsworldlocation::fn_00527ac0;
pub use creaturesounds::creature_sounds_load_creature_sound;
pub use experiencepoints::experience_points_get_experience_points;
pub use form_map_support::refill;
pub use formcomponentcollection::form_component_collection_init_form_component_array;
pub use gameplayformulas::fn_00648810;
pub use gameplayformulas::fn_00648c10;
pub use gameplayformulas::fn_00648cb0;
pub use gameplayformulas::fn_00648d70;
pub use gameplayformulas::fn_00648e50;
pub use gameplayformulas::fn_00648ea0;
pub use gameplayformulas::game_play_formulas_get_barter_multipliers;
pub use gameplayformulas::game_play_formulas_get_pain_caused_by_wound;
pub use gameplayformulas::game_play_formulas_get_repair_cost;
pub use gameplayformulas::game_play_formulas_get_repaired_condition;
pub use gameplayformulas::game_play_formulas_get_surgery_auto_attempt_percentages;
pub use medialocationcontroller::media_location_controller_init_item_list;
pub use mediaset::media_set_load;
pub use mediaset::media_set_save;

/// All forms-016 registrations.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    let mut all = Vec::new();
    all.extend(form_map_support::funcs());
    all.extend(bgstouchspellform::funcs());
    all.extend(formcomponentcollection::funcs());
    all.extend(bgsworldlocation::funcs());
    all.extend(experiencepoints::funcs());
    all.extend(bgstalkingactivator::funcs());
    all.extend(bgstextureset::funcs());
    all.extend(medialocationcontroller::funcs());
    all.extend(mediaset::funcs());
    all.extend(creaturesounds::funcs());
    all.extend(bgstextureusemap::funcs());
    all.extend(gameplayformulas::funcs());
    all
}
