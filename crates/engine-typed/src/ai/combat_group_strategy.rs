use engine_core::prelude::*;
use engine_core::units::crt::glue::alloca16_esp;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `CombatGroupData` (Xbox PDB), 0x38 bytes: only the fields used so far.
    pub struct CombatGroupData: 0x38 {
        /// `pCombatGroup` (Xbox PDB): `CombatGroup*`.
        0x00 pCombatGroup: Ptr<CombatGroup>,
        /// `fMemberHealthPercentage` (Xbox PDB): cached, 0 means not computed.
        0x14 fMemberHealthPercentage: f32,
    }
}

layout! {
    /// `CombatGroup` (Xbox PDB), 0x15c bytes, every scalar field the
    /// constructor sets. Embedded `CombatTimer`s, `BGSWorldLocation`s and
    /// `BSSimpleArray`s are addressed with the offset constants of
    /// `impl CombatGroup`.
    pub struct CombatGroup: 0x15c {
        /// `iGroupNum` (Xbox PDB).
        0x00 iGroupNum: u32,
        /// `iGroupID` (Xbox PDB).
        0x04 iGroupID: u32,
        /// `pGroupStrategy` (Xbox PDB): `CombatGroupStrategy*`.
        0x28 pGroupStrategy: Ptr,
        /// `bStrategyForced` (Xbox PDB).
        0x2c bStrategyForced: bool,
        /// `iLastGroupStrategyChosenIndex` (Xbox PDB).
        0x40 iLastGroupStrategyChosenIndex: u32,
        /// `fLastGroupStrategyChosenTimeStamp` (Xbox PDB).
        0x44 fLastGroupStrategyChosenTimeStamp: f32,
        /// `fMemberCombatStrength` (Xbox PDB).
        0xc0 fMemberCombatStrength: f32,
        /// `fAverageMemberDamagePerSecond` (Xbox PDB).
        0xc4 fAverageMemberDamagePerSecond: f32,
        /// `fTargetCombatStrength` (Xbox PDB).
        0xc8 fTargetCombatStrength: f32,
        /// `fAverageTargetCombatStrength` (Xbox PDB).
        0xcc fAverageTargetCombatStrength: f32,
        /// `iSearchCount` (Xbox PDB).
        0xd0 iSearchCount: u32,
        /// `spPathingLOSGridMap` (Xbox PDB): an `NiPointer`.
        0xd4 spPathingLOSGridMap: Ptr,
        /// `fSearchStartedTimeStamp` (Xbox PDB).
        0xe8 fSearchStartedTimeStamp: f32,
        /// `pSearchingMember` (Xbox PDB): `Actor*`.
        0xec pSearchingMember: Ptr,
        /// `fSearchRadius` (Xbox PDB).
        0x10c fSearchRadius: f32,
        /// `spSearchDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0x130 spSearchDebugGeometry: Ptr,
        /// `bUpdateSearchDebugGeometry` (Xbox PDB).
        0x134 bUpdateSearchDebugGeometry: bool,
        /// `iInitializedMemberCount` (Xbox PDB).
        0x148 iInitializedMemberCount: u32,
        /// `iFleeingMemberCount` (Xbox PDB).
        0x14c iFleeingMemberCount: u32,
        /// `iNonFleeingMemberCount` (Xbox PDB).
        0x150 iNonFleeingMemberCount: u32,
        /// `cCombatMusicState` (Xbox PDB); -1 until the music timer decides.
        0x154 cCombatMusicState: i8,
        /// `spDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0x158 spDebugGeometry: Ptr,
    }
}

layout! {
    /// `CombatGroupStrategy` (Xbox PDB), 0x8 bytes; the four subclasses
    /// add no fields. Vtable slots: +0 `CanExecute`, +4 `Execute`,
    /// +8 `Update`.
    pub struct CombatGroupStrategy: 0x08 {
        /// `eType` (Xbox PDB): `COMBAT_GROUP_STRATEGY`.
        0x04 eType: u32,
    }
}
/// cdecl, printf-style: formats and prints a debug message (`005b5e40`).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// `"COMBAT: Could not create combat group strategy of type %i"`.
const CREATE_FAILED_FORMAT: u32 = 0x0108_d8fc;
/// The four strategy names (`const char*[4]`, the first is
/// `"COMBAT_GROUP_STRATEGY_FALLBACK"`).
const STRATEGY_NAMES: u32 = 0x011a_4ed0;
/// Object whose `00408d60` result (a byte) disables the strategy choice
/// when nonzero.
const CHOICE_DISABLED_HOLDER: u32 = 0x011f_18d8;
/// Initial value of `SortRangedMembers`' centre (three words copied as an
/// `NiPoint3`).
const SORT_CENTER_START: u32 = 0x011f_426c;
/// `double` 0.5: the ranged share above which Flank sends ranged members.
const FLANK_RANGED_SHARE: u32 = 0x0101_1588;
const ACTOR_SLOT_POSITION: u32 = 0x1f4;
const DATA_RANGED_MEMBERS: u32 = 0x18;

/// `FISTP qword` with truncation, low word: NaN and values outside the
/// 64-bit range store the integer indefinite `0x8000000000000000`.
fn fistp_truncate_low(value: f64) -> u32 {
    let bound = (1u64 << 63) as f64;
    if value.is_nan() || !(-bound..bound).contains(&value) {
        0
    } else {
        value.trunc() as i64 as u32
    }
}

// Typed from 0098fdf0
/// Mapped to `CombatGroupStrategy::InitGroupStrategies` (Xbox PDB name of
/// this range); the body creates one strategy object of `strategy_type`
/// (0 FallBack, 1 Advance, 2 Flank, 3 Ambush) with the game's allocator,
/// null if the allocation fails; another type prints
/// `"COMBAT: Could not create combat group strategy of type %i"` and
/// returns null.
pub fn fn_0098fdf0(e: &mut Engine, strategy_type: u32) -> Ptr<CombatGroupStrategy> {
    let construct: u32 = match strategy_type {
        0 => 0x0098_ffe0,
        1 => 0x0099_0040,
        2 => 0x0098_ff80,
        3 => 0x0099_0010,
        _ => {
            e.call(PRINT_MESSAGE, &args![CREATE_FAILED_FORMAT, strategy_type]);
            return Ptr::NULL;
        }
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
    )
    .into_ret()
    .ptr::<CombatGroupStrategy>();
    if block.is_null() {
        return Ptr::NULL;
    }
    e.call(construct, &args![block, strategy_type]).ptr()
}

// Typed from 009900f0
/// Chooses the group's strategy: null when the choice is disabled
/// (`00408d60` on `011f18d8` gives a nonzero byte) or the group has fewer
/// than two members; otherwise the first table strategy (in table order)
/// that is the current one (returned as it is) or whose `CanExecute`
/// accepts the group, after `0098a3c0` on the group and its `Execute`;
/// null if none. The `CombatGroupData` is built on the stack and destroyed
/// (`009863b0`) on every path past it.
pub fn fn_009900f0(e: &mut Engine, group: Ptr<CombatGroup>) -> Ptr<CombatGroupStrategy> {
    let disabled = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(CHOICE_DISABLED_HOLDER))
    )
    .into_ret()
    .u32();
    if e.mem.u8(disabled) != 0 {
        return Ptr::NULL;
    }
    e.with_stack(CombatGroupData::SIZE, |e, block| {
        let data = block.cast::<CombatGroupData>();
        e.inline_helper().call(0x0099_0320, &args![data, group]);
        let current = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, group));
        let result = if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, data))
            .into_ret()
            .i32()
            < 2
        {
            0
        } else {
            let mut chosen = 0;
            for index in 0..4u32 {
                let strategy = typed_call!(
                    crate::ai::FAMILY,
                    0x0098_e980,
                    crate::ai::actor_state::combatgroup_get_strategy_table(
                        e,
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if strategy == 0 {
                    continue;
                }
                if strategy == current {
                    chosen = current;
                    break;
                }
                if e.vcall(strategy, 0x00, &args![group, data]).bool() {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0098_a3c0,
                        crate::ai::combat_roster::reset_member_strategies(e, crate::word_as(group))
                    );
                    e.vcall(strategy, 0x04, &args![group, data]);
                    chosen = strategy;
                    break;
                }
            }
            chosen
        };
        typed_call!(
            crate::ai::FAMILY,
            0x0098_63b0,
            crate::ai::lifecycle::combatgroup_destruct(e, crate::word_as(data))
        );
        Ptr::new(result)
    })
}

// Typed from 00990250
/// `CombatGroupStrategy::GetCombatGroupStrategyByName` (Xbox PDB): copies
/// `name` into a 0x104-byte buffer, upper-cases it (`toupper` per byte) and
/// returns table strategy `i` (`0098e980`) for the first of the four
/// strategy names that compares equal (`004812f0`), null if none does.
pub fn combat_group_strategy_get_combat_group_strategy_by_name(
    e: &mut Engine,
    name: Ptr,
) -> Ptr<CombatGroupStrategy> {
    e.with_stack(0x104, |e, buffer| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                crate::word_as(0x104u32),
                crate::word_as(name)
            )
        );
        let mut at = buffer.addr();
        while e.mem.u8(at) != 0 {
            let upper = typed_call!(
                crate::crt::FAMILY,
                0x00ec_a7f4,
                crate::crt::string::toupper(e, crate::word_as(e.mem.u8(at) as i8 as i32))
            )
            .into_ret()
            .u8();
            e.mem.set_u8(at, upper);
            at += 1;
        }
        for index in 0..4u32 {
            let strategy_name: u32 = e.global(STRATEGY_NAMES + index * 4);
            if typed_call!(
                crate::forms::FAMILY,
                0x0048_12f0,
                crate::forms::component_members::find_substring(
                    e,
                    crate::word_as(strategy_name),
                    crate::word_as(buffer)
                )
            )
            .into_ret()
            .u32()
                != 0
            {
                return typed_call!(
                    crate::ai::FAMILY,
                    0x0098_e980,
                    crate::ai::actor_state::combatgroup_get_strategy_table(
                        e,
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .ptr();
            }
        }
        Ptr::NULL
    })
}

/// `SortRangedMembers`' fixed frame under `EBP`: `SUB ESP,0x64` and two pushes.
const SORT_FIXED_FRAME: u32 = 0x6c;

// Typed from 00990640
/// `CombatGroupData::SortRangedMembers` (Xbox PDB): sorts `RangedMembers`
/// by each actor's squared distance to their centre, nearest first (selection
/// sort; ties keep the first). The positions (actor slot 0x1f4) and squared
/// distances live in two `_alloca16` tables (`00ec5ec0`), placed in the exe's
/// frame with [`alloca16_esp`]: the positions from `ESP = EBP-0x6c`, the
/// distances under them, so their addresses and alignment are the exe's. With no
/// ranged member the exe would run its outer loop over `0xffffffff` indices;
/// callers never do that.
pub fn combat_group_data_sort_ranged_members(e: &mut Engine, this: Ptr<CombatGroupData>) {
    let ranged = this.addr() + DATA_RANGED_MEMBERS;
    let count = typed_call!(
        crate::ai::FAMILY,
        0x0099_0890,
        crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(this.cast::<()>()))
    )
    .into_ret()
    .u32();
    // The exe's frame: `EBP` is the top of one block holding the fixed locals
    // (`SUB ESP,0x64` and two pushes: `ESP = EBP-0x6c` before the first
    // `_alloca16`), both tables and both alignment pads.
    let block_size = SORT_FIXED_FRAME
        .wrapping_add(count.wrapping_mul(0xc + 4))
        .wrapping_add(0x20);
    e.with_stack(block_size, |e, block| {
        let ebp = block.addr().wrapping_add(block_size);
        let center = ebp - 0xc;
        let difference = ebp - 0x50;
        let positions = alloca16_esp(ebp - SORT_FIXED_FRAME, count.wrapping_mul(0xc));
        for word in 0..3 {
            let value: u32 = e.global(SORT_CENTER_START + word * 4);
            e.mem.set_u32(center + word * 4, value);
        }
        for index in 0..count {
            let entry = typed_call!(
                crate::main_unit::FAMILY,
                0x0084_4160,
                crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                    e,
                    crate::word_as(ranged),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            let actor = e.mem.u32(entry);
            let position = e.vcall(actor, ACTOR_SLOT_POSITION, &[]).u32();
            let slot = positions + index * 0xc;
            for word in 0..3 {
                let value = e.mem.u32(position + word * 4);
                e.mem.set_u32(slot + word * 4, value);
            }
            typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(e, crate::word_as(center), crate::word_as(slot))
            );
        }
        typed_call!(
            crate::animation::FAMILY,
            0x0049_41c0,
            crate::animation::anim_object::vector_scale_inverse(
                e,
                crate::word_as(center),
                crate::word_as((count as f32).to_bits())
            )
        );
        let distances = alloca16_esp(positions, count.wrapping_mul(4));
        for index in 0..count {
            let slot = positions + index * 0xc;
            let result = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(slot),
                    crate::word_as(difference),
                    crate::word_as(center)
                )
            )
            .addr();
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x004a_7290,
                crate::pathing::point::length_squared(e, crate::word_as(result))
            )
            .into_ret()
            .f32();
            e.mem.set_f32(distances + index * 4, length);
        }
        let distance = |e: &Engine, i: u32| e.mem.u32(distances + i * 4);
        let mut first = 0u32;
        while first < count.wrapping_sub(1) {
            let mut nearest = first;
            let mut nearest_distance = f32::from_bits(x87_quiet_bits(distance(e, first)));
            let mut other = first + 1;
            while other < count {
                let value = f32::from_bits(distance(e, other));
                if value < nearest_distance {
                    nearest = other;
                    nearest_distance = x87_quiet(value);
                }
                other += 1;
            }
            if first != nearest {
                let saved = x87_quiet_bits(distance(e, first));
                let moved = x87_quiet_bits(distance(e, nearest));
                e.mem.set_u32(distances + first * 4, moved);
                e.mem.set_u32(distances + nearest * 4, saved);
                let a = typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_50d0,
                    crate::pathing::search::entry_8(
                        e,
                        crate::word_as(ranged),
                        crate::word_as(first)
                    )
                )
                .into_ret()
                .u32();
                let first_entry = (e.mem.u32(a), e.mem.u32(a + 4));
                let b = typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_50d0,
                    crate::pathing::search::entry_8(
                        e,
                        crate::word_as(ranged),
                        crate::word_as(nearest)
                    )
                )
                .into_ret()
                .u32();
                let nearest_entry = (e.mem.u32(b), e.mem.u32(b + 4));
                let a = typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_50d0,
                    crate::pathing::search::entry_8(
                        e,
                        crate::word_as(ranged),
                        crate::word_as(first)
                    )
                )
                .into_ret()
                .u32();
                e.mem.set_u32(a, nearest_entry.0);
                e.mem.set_u32(a + 4, nearest_entry.1);
                let b = typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_50d0,
                    crate::pathing::search::entry_8(
                        e,
                        crate::word_as(ranged),
                        crate::word_as(nearest)
                    )
                )
                .into_ret()
                .u32();
                e.mem.set_u32(b, first_entry.0);
                e.mem.set_u32(b + 4, first_entry.1);
            }
            first += 1;
        }
    });
}

// Typed from 00990930
/// `CombatGroupStrategyFlank::Execute` (Xbox PDB): every melee member gets
/// assignment 1; when the ranged share of the members is above 0.5, the
/// ranged members are sorted by squared distance to their centre and the farthest
/// `trunc((share - 0.5) * ranged)` of them get assignment 1 too.
pub fn combat_group_strategy_flank_execute(
    e: &mut Engine,
    _this: Ptr<CombatGroupStrategy>,
    group: Ptr<CombatGroup>,
    data: Ptr<CombatGroupData>,
) {
    let melee = typed_call!(
        crate::ai::FAMILY,
        0x0099_0a60,
        crate::ai::methods::combatgroupstrategy_melee_members(e, crate::word_as(data))
    )
    .into_ret()
    .u32();
    for index in 0..melee {
        let entry = typed_call!(
            crate::dispatch::FAMILY,
            0x0099_0a80,
            crate::dispatch::forward::combatgroupstrategy_forward_to_member_array_element(
                e,
                crate::word_as(data),
                crate::word_as(index)
            )
        )
        .addr();
        let member = e.mem.u32(entry + 4);
        typed_call!(
            crate::ai::FAMILY,
            0x0098_a390,
            crate::ai::combat_roster::set_member_strategy(
                e,
                crate::word_as(group),
                crate::word_as(member),
                crate::word_as(1u32)
            )
        );
    }
    let ranged = typed_call!(
        crate::ai::FAMILY,
        0x0099_0890,
        crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(data.cast::<()>()))
    )
    .into_ret()
    .u32();
    let total = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, data));
    let share = (ranged as f64 / total as f64) as f32;
    let limit: f64 = e.global(FLANK_RANGED_SHARE);
    let mut flankers = 0u32;
    if share as f64 > limit {
        flankers = fistp_truncate_low(((x87_step(share as f64) - limit) * ranged as f64).value());
    }
    if flankers != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0099_0640,
            crate::ai::combat_group_strategy::combat_group_data_sort_ranged_members(
                e,
                crate::word_as(data)
            )
        );
        let mut index = ranged.wrapping_sub(flankers);
        while index < ranged {
            let entry = typed_call!(
                crate::dispatch::FAMILY,
                0x0099_0aa0,
                crate::dispatch::forward::combatgroupstrategy_forward_to_member_array_element_2(
                    e,
                    crate::word_as(data),
                    crate::word_as(index)
                )
            )
            .addr();
            let member = e.mem.u32(entry + 4);
            typed_call!(
                crate::ai::FAMILY,
                0x0098_a390,
                crate::ai::combat_roster::set_member_strategy(
                    e,
                    crate::word_as(group),
                    crate::word_as(member),
                    crate::word_as(1u32)
                )
            );
            index += 1;
        }
    }
}

impl CombatGroup {
    /// `TargetArray` (`BSSimpleArray<CombatTarget, 1024>`).
    pub const TARGET_ARRAY: u32 = 0x08;
    /// `MemberArray` (`BSSimpleArray<CombatMember, 1024>`).
    pub const MEMBER_ARRAY: u32 = 0x18;
    /// `ChooseStrategyTimer`, `UpdateStrategyTimer` (`CombatTimer`s).
    pub const CHOOSE_STRATEGY_TIMER: u32 = 0x30;
    pub const UPDATE_STRATEGY_TIMER: u32 = 0x38;
    /// `AvoidThreatDialogueTimer`, `CombatStrengthTimer`.
    pub const AVOID_THREAT_DIALOGUE_TIMER: u32 = 0x48;
    pub const COMBAT_STRENGTH_TIMER: u32 = 0x50;
    /// `DetectionDialogueTimers`: ten `CombatTimer`s.
    pub const DETECTION_DIALOGUE_TIMERS: u32 = 0x58;
    /// `TargetUpdateTimer`, `ClusterUpdateTimer`, `CombatMusicUpdateTimer`.
    pub const TARGET_UPDATE_TIMER: u32 = 0xa8;
    pub const CLUSTER_UPDATE_TIMER: u32 = 0xb0;
    pub const COMBAT_MUSIC_UPDATE_TIMER: u32 = 0xb8;
    /// `SearchUpdateTimer`, `SearchAreaUpdateTimer`.
    pub const SEARCH_UPDATE_TIMER: u32 = 0xd8;
    pub const SEARCH_AREA_UPDATE_TIMER: u32 = 0xe0;
    /// `SearchCenter` (`BGSWorldLocation`).
    pub const SEARCH_CENTER: u32 = 0xf0;
    /// `SearchFocalPoint` (`NiPoint3`).
    pub const SEARCH_FOCAL_POINT: u32 = 0x100;
    /// `SearchLocations` (`BSSimpleArray<CombatSearchLocation, 1024>`).
    pub const SEARCH_LOCATIONS: u32 = 0x110;
    /// `SearchTeleportDoors` (`BSSimpleArray<CombatSearchDoor, 1024>`).
    pub const SEARCH_TELEPORT_DOORS: u32 = 0x120;
    /// `ClusterArray` (`BSSimpleArray<CombatGroupCluster *, 1024>`).
    pub const CLUSTER_ARRAY: u32 = 0x138;
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0098_fdf0, fn_0098fdf0(u32) -> Ptr<CombatGroupStrategy>),
        entry!(
            0x0099_00f0,
            fn_009900f0(Ptr<CombatGroup>) -> Ptr<CombatGroupStrategy>
        ),
        entry!(0x0099_0250, combat_group_strategy_get_combat_group_strategy_by_name(Ptr) -> Ptr<CombatGroupStrategy>),
        entry!(
            0x0099_0640,
            combat_group_data_sort_ranged_members(Ptr<CombatGroupData>)
        ),
        entry!(
            0x0099_0930,
            combat_group_strategy_flank_execute(
                Ptr<CombatGroupStrategy>,
                Ptr<CombatGroup>,
                Ptr<CombatGroupData>,
            )
        ),
    ]
}
