use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `CombatManager` (Xbox PDB), 0x3C bytes. The `CombatGroups` array
    /// (`NiTPrimitiveArray<CombatGroup *>`) starts at +0 and is passed as
    /// `this` to the array accessors; the two `CombatTimer`s (+0x24, +0x2C)
    /// are addressed as `this + offset`.
    pub struct CombatManager: 0x3c {
        /// `pLocalActorTargetingMap` (Xbox PDB): `NiTMap<Actor *, __int64>*`.
        0x10 pLocalActorTargetingMap: Ptr,
        /// `pThreatMap` (Xbox PDB): `CombatThreatMap*`.
        0x14 pThreatMap: Ptr,
        /// `pCoverMap` (Xbox PDB): `CombatCoverMap*`.
        0x18 pCoverMap: Ptr,
        /// `pTargetMap` (Xbox PDB): `CombatTargetMap*`.
        0x1c pTargetMap: Ptr,
        /// `fCombatMusicStartedTimeStamp` (Xbox PDB).
        0x20 fCombatMusicStartedTimeStamp: f32,
        /// `iNextGroupID` (Xbox PDB).
        0x34 iNextGroupID: u32,
        /// `spDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0x38 spDebugGeometry: Ptr,
    }
}

/// Allocator (`MemoryManager::Allocate`-like, cdecl `(size)`).
const ALLOCATE: u32 = 0x0040_1000;
/// Scope guard constructor on a 4-byte stack object:
/// `(this, 0x2b, 1, source file name, line)`.
const SCOPE_GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DESTRUCT: u32 = 0x0040_4ee0;
/// Element count of an `NiTPrimitiveArray` (the word at +0xA).
const ARRAY_COUNT: u32 = 0x0065_8930;
/// `NiPointer` assignment `(this, new pointer)`.
const NI_POINTER_SET: u32 = 0x0066_b0d0;
/// Reads the word at +0x18 of a node.
const NODE_PARENT: u32 = 0x0096_11e0;
/// Number of members of a combat group (`group + 0x18`'s array count).
const MEMBER_COUNT: u32 = 0x0099_0890;
/// Member `(index)` of a combat group.
const MEMBER_AT: u32 = 0x0090_3600;
/// Combat group predicate used before updating or deleting a group.
const GROUP_PREDICATE: u32 = 0x0098_6c40;

/// The combat manager singleton pointer.
const COMBAT_MANAGER: u32 = 0x011f_1958;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout\AI\Combat\CombatManager.cpp"`.
const SOURCE_FILE: u32 = 0x0108_d9f0;
/// The player character pointer.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// The process lists object.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// A settings object whose first byte enables the debug drawing (`00408d60`
/// returns the address of that byte).
const DEBUG_DRAW_SETTING: u32 = 0x011f_197c;
/// RGBA components of the debug colors (`float` constants).
const COLOR_QUARTER: u32 = 0x0101_622c;
const COLOR_HALF: u32 = 0x0101_6248;
const COLOR_THREE_QUARTERS: u32 = 0x0101_6264;
const COLOR_GREEN_FACTOR: u32 = 0x0108_da38;
const COLOR_BLUE_FACTOR: u32 = 0x0108_aff0;
/// `32.0` (`double`): added to the target's radius word.
const RADIUS_PADDING: u32 = 0x0102_f070;
/// `2.0` (`float`): arrow size.
const ARROW_SIZE: u32 = 0x0101_62c0;

/// A float global as `FLD`/`FSTP` copies it.
fn float_global(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.global::<f32>(address))
}

fn group_count(e: &mut Engine, manager: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(manager))
    )
    .into_ret()
    .u32()
}

/// The group pointer stored in slot `index`.
fn group_at(e: &mut Engine, manager: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, manager, index)
    );
    e.mem.u32(slot)
}

fn member_count(e: &mut Engine, group: u32) -> u32 {
    typed_call!(
        crate::ai::FAMILY,
        0x0099_0890,
        crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(group))
    )
    .into_ret()
    .u32()
}

/// Allocates `size` bytes and, when the allocation succeeded, constructs the
/// object with `constructor(block, extra...)`; 0 when the allocation failed.
fn new_object(e: &mut Engine, size: u32, constructor: u32, extra: &[u32]) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    let mut words = vec![block];
    words.extend_from_slice(extra);
    e.call(constructor, &words).u32()
}

/// The shared tail of `00991310` and `00991770`: detaches the debug node
/// from the object it hangs on and clears the `NiPointer` at +0x38.
fn clear_debug_geometry(e: &mut Engine, manager: u32) {
    let pointer = manager.wrapping_add(0x38);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        if typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
        )
        .into_ret()
        .u32()
            != 0
        {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            let parent = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let child = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            // Virtual slot +0xE8 of the node's parent, with the node.
            e.vcall(parent, 0xe8, &args![child]);
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(pointer), crate::word_as(0u32))
    );
}

// Typed from 00990f20
/// Creates the combat manager when there is none: allocates and constructs
/// the 0x3C-byte object (`00991080`), stores it at `011f1958`, then runs the
/// initializers `0097a990`, `00984a50`, `00990070`, `009a6050` and
/// `00983910`. The whole body runs inside a scope guard.
pub fn fn_00990f20(e: &mut Engine) {
    if e.global::<u32>(COMBAT_MANAGER) != 0 {
        return;
    }
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(0x2bu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE),
                crate::word_as(0x43u32)
            )
        );
        let manager = new_object(e, 0x3c, 0x0099_1080, &[]);
        e.set_global(COMBAT_MANAGER, manager);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_a990,
            crate::ai::combat_actions::initialize_actions(e)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_4a50,
            crate::ai::process_tasks::initialize_globals(e)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0099_0070,
            crate::ai::combat_groups::combatgroupstrategy_initialize_globals(e)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x009a_6050,
            crate::ai::combat_procedures::initialize_globals(e)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_3910,
            crate::ai::methods::initialize_globals(e)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

// Typed from 009911c0
/// Creates the four sub-objects of the manager: the 0x1C-byte object
/// (`00983080`) into +0x18, the 0x18-byte object (`009a4fb0`) into +0x14,
/// the 0x10-byte object (`009a3e90`) into +0x1C and the 0x10-byte object
/// (`00993820(0x25)`) into +0x10. Each stays 0 when its allocation fails.
pub fn fn_009911c0(e: &mut Engine, this: Ptr<CombatManager>) {
    let cover_map = new_object(e, 0x1c, 0x0098_3080, &[]);
    e.set(this, CombatManager::pCoverMap, Ptr::new(cover_map));
    let threat_map = new_object(e, 0x18, 0x009a_4fb0, &[]);
    e.set(this, CombatManager::pThreatMap, Ptr::new(threat_map));
    let target_map = new_object(e, 0x10, 0x009a_3e90, &[]);
    e.set(this, CombatManager::pTargetMap, Ptr::new(target_map));
    let targeting_map = new_object(e, 0x10, 0x0099_3820, &[0x25]);
    e.set(
        this,
        CombatManager::pLocalActorTargetingMap,
        Ptr::new(targeting_map),
    );
}

// Typed from 00991600
/// Removes the groups for which `00986c40` is true: each is deleted
/// (`009914d0`, flag 1) and its slot set to null (`0096ae90(index, &0)`);
/// when `009938b0` (the word at +0xC) is then 0 the array is compacted
/// (`00600bc0`) and `00438af0` runs on the object at +0x10. Unless
/// `skip_member_pass` is nonzero, every member of every remaining group
/// then gets its virtual slot +0x428 called and `0097ef50` runs on a
/// nonzero result. Ends with `00991770`.
pub fn fn_00991600(e: &mut Engine, this: Ptr<CombatManager>, skip_member_pass: u8) {
    let manager = this.addr();
    let count = group_count(e, manager);
    if count != 0 {
        for index in 0..count {
            let group = group_at(e, manager, index);
            if group != 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0098_6c40,
                    crate::ai::combat_roster::members_empty(e, crate::word_as(group))
                )
                .into_ret()
                .bool()
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_14d0,
                    crate::ai::destroy::scalar_deleting_destructor_77(
                        e,
                        crate::word_as(Ptr::<()>::new(group)),
                        crate::word_as(1u32)
                    )
                );
                e.with_stack(4, |e, null_slot| {
                    e.mem.set_u32(null_slot.addr(), 0);
                    typed_call!(
                        crate::process::FAMILY,
                        0x0096_ae90,
                        crate::process::array::set_element(
                            e,
                            crate::word_as(manager),
                            crate::word_as(index),
                            crate::word_as(null_slot)
                        )
                    );
                });
            }
        }
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0099_38b0,
            crate::dispatch::scene::esize(e, crate::word_as(manager))
        )
        .into_ret()
        .u32()
            == 0
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0060_0bc0,
                crate::forms::unplaced_a_006::idle_array_compact(e, crate::word_as(manager))
            );
            let targeting_map = e.get(this, CombatManager::pLocalActorTargetingMap);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0043_8af0,
                crate::forms::shared_queries::clear_buckets(e, crate::word_as(targeting_map))
            );
        }
    }
    if skip_member_pass == 0 {
        let mut index = 0u32;
        while index < group_count(e, manager) {
            let group = group_at(e, manager, index);
            if group != 0 {
                let members = member_count(e, group);
                for member_index in 0..members {
                    let member = typed_call!(
                        crate::ai::FAMILY,
                        0x0090_3600,
                        crate::ai::methods::highprocess_query_offset(
                            e,
                            crate::word_as(group),
                            crate::word_as(member_index)
                        )
                    )
                    .into_ret()
                    .u32();
                    let target = e.vcall(member, 0x428, &args![]).u32();
                    if target != 0 {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0097_ef50,
                            crate::ai::process_actions::actor_is_pathing(e, crate::word_as(target))
                        );
                    }
                }
            }
            index += 1;
        }
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0099_1770,
        crate::ai::run_00990f20::fn_00991770(e, crate::word_as(this))
    );
}

// Typed from 00991770
/// Rebuilds the manager's debug drawing. Runs `00483710` on the threat map,
/// cover map and target map; for every group runs `009878b0(group, 0)` and
/// calls the members' virtual slot +0x428, passing a nonzero result to
/// `004534f0(result, 0)`; clears the debug geometry node. When the player
/// character has a process whose `00524cf0` answers nonzero and the setting
/// byte at `011f197c` is set, it creates the node (`NiNode`, 0xAC bytes,
/// `00a5ecb0(0)`) when missing, and for the player and every actor of the
/// process lists for which virtual slot +0x100 answers true it adds a sphere
/// (`00c56680`, radius = the target's first word + 32.0) at the target's
/// position and an arrow (`00c5a0f0`) from the actor's location (virtual
/// slot +0x1F4) to it. Finally, with a node present, it attaches a property
/// (0x1C bytes, `004391c0`), prepares the node and attaches it to the object
/// of the player's process, and updates it.
///
/// The three color objects (`00414430` RGBA): A (0, 0.25, 0.25, 0.5) for the
/// arrow's first color, B (0, 0.75, 0.75, 0.5) for the sphere and the arrow's
/// second color, and a third color (1.0, ...) that is built but never used.
pub fn fn_00991770(e: &mut Engine, this: Ptr<CombatManager>) {
    let manager = this.addr();
    // The threat map (+0x14), the cover map (+0x18) and the target map (+0x1C).
    for offset in [0x14u32, 0x18, 0x1c] {
        let map = e.mem.u32(manager + offset);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(map))
        );
    }
    let mut index = 0u32;
    while index < group_count(e, manager) {
        let group = group_at(e, manager, index);
        if group != 0 {
            e.call(0x0098_78b0, &args![group, 0u32]);
            let members = member_count(e, group);
            for member_index in 0..members {
                let member = typed_call!(
                    crate::ai::FAMILY,
                    0x0090_3600,
                    crate::ai::methods::highprocess_query_offset(
                        e,
                        crate::word_as(group),
                        crate::word_as(member_index)
                    )
                )
                .into_ret()
                .u32();
                if member != 0 {
                    let target = e.vcall(member, 0x428, &args![]).u32();
                    if target != 0 {
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x0045_34f0,
                            crate::dispatch::refs::nothing_2(
                                e,
                                crate::word_as(target),
                                crate::word_as(0u32)
                            )
                        );
                    }
                }
            }
        }
        index += 1;
    }
    clear_debug_geometry(e, manager);

    let player = e.global::<u32>(PLAYER_CHARACTER);
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let player_process = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0052_4cf0,
        crate::dispatch::forward::tesobjectweap_forward(e, crate::word_as(player_process))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(DEBUG_DRAW_SETTING))
    )
    .into_ret()
    .u32();
    if e.mem.u8(setting) != 0 {
        draw_debug_targets(e, this);
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, manager + 0x38)
    ) != 0
    {
        finish_debug_node(e, this);
    }
}

/// The first half of `00991770`'s drawing: makes sure the debug node exists
/// and adds the sphere and arrow of every qualifying actor.
fn draw_debug_targets(e: &mut Engine, this: Ptr<CombatManager>) {
    let manager = this.addr();
    let pointer = manager + 0x38;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
        )
        .into_ret()
        .u32();
        let node = if block == 0 {
            0
        } else {
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
            )
            .addr()
        };
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(pointer), crate::word_as(node))
        );
    }
    let process_lists = typed_call!(
        crate::ai::FAMILY,
        0x0071_7e50,
        crate::ai::baseprocess::fn_00717e50(e, crate::word_as(PROCESS_LISTS))
    )
    .into_ret()
    .u32();
    let actor_count = typed_call!(
        crate::process::FAMILY,
        0x005b_e5c0,
        crate::process::array::level_tail(e, crate::word_as(process_lists), crate::word_as(0u32))
    )
    .into_ret()
    .u32();
    let mut k = 0u32;
    while k < actor_count.wrapping_add(1) {
        let actor = if k == actor_count {
            e.global::<u32>(PLAYER_CHARACTER)
        } else {
            let process_lists = typed_call!(
                crate::ai::FAMILY,
                0x0071_7e50,
                crate::ai::baseprocess::fn_00717e50(e, crate::word_as(PROCESS_LISTS))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x0096_8670,
                crate::dispatch::refs::array_item(
                    e,
                    crate::word_as(process_lists),
                    crate::word_as(k)
                )
            )
            .into_ret()
            .u32()
        };
        if actor != 0 && e.vcall(actor, 0x100, &args![]).bool() {
            draw_debug_actor(e, manager, actor);
        }
        k = k.wrapping_add(1);
    }
}

/// One actor's sphere and arrow in `00991770`.
fn draw_debug_actor(e: &mut Engine, manager: u32, actor: u32) {
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let target = e.vcall(process, 0xf8, &args![actor]).u32();
    if target == 0 {
        return;
    }
    let pointer = manager + 0x38;
    e.with_stack(16, |e, color_a| {
        e.with_stack(16, |e, color_b| {
            e.with_stack(16, |e, color_c| {
                let quarter = float_global(e, COLOR_QUARTER);
                let half = float_global(e, COLOR_HALF);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(color_a),
                        crate::word_as(0.0f32),
                        crate::word_as(quarter),
                        crate::word_as(quarter),
                        crate::word_as(half)
                    )
                );
                let three_quarters = float_global(e, COLOR_THREE_QUARTERS);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(color_b),
                        crate::word_as(0.0f32),
                        crate::word_as(three_quarters),
                        crate::word_as(three_quarters),
                        crate::word_as(half)
                    )
                );
                let green = float_global(e, COLOR_GREEN_FACTOR);
                let blue = float_global(e, COLOR_BLUE_FACTOR);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(color_c),
                        crate::word_as(1.0f32),
                        crate::word_as(green),
                        crate::word_as(blue),
                        crate::word_as(half)
                    )
                );

                let radius_word = e.mem.i32(target);
                let padding = e.global::<f64>(RADIUS_PADDING);
                let radius = (f64::from(radius_word) + padding) as f32;
                let sphere = typed_call!(
                    crate::geometry::FAMILY,
                    0x00c5_6680,
                    crate::geometry::test_objects::sphere(
                        e,
                        crate::word_as(radius),
                        crate::word_as(10u32),
                        crate::word_as(10u32),
                        crate::word_as(color_b)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(sphere),
                        crate::word_as(target + 4)
                    )
                );
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                e.vcall(node, 0xdc, &args![sphere, 1u32]);

                let location = e.vcall(actor, 0x1f4, &args![]).u32();
                e.with_stack(12, |e, start| {
                    for word in 0..3 {
                        let value = e.mem.u32(location + 4 * word);
                        e.mem.set_u32(start.addr() + 4 * word, value);
                    }
                    let arrow_size = float_global(e, ARROW_SIZE);
                    let arrow = typed_call!(
                        crate::geometry::FAMILY,
                        0x00c5_a0f0,
                        crate::geometry::test_objects::solid_arrow(
                            e,
                            crate::word_as(start),
                            crate::word_as(target + 4),
                            crate::word_as(arrow_size),
                            crate::word_as(arrow_size),
                            crate::word_as(color_a),
                            crate::word_as(color_b)
                        )
                    )
                    .into_ret()
                    .u32();
                    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                    e.vcall(node, 0xdc, &args![arrow, 1u32]);
                });
            });
        });
    });
}

/// The last block of `00991770`: gives the debug node its property, prepares
/// it, attaches it to the player's process object and updates it.
fn finish_debug_node(e: &mut Engine, this: Ptr<CombatManager>) {
    let pointer = this.addr() + 0x38;
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x1cu32))
    )
    .into_ret()
    .u32();
    let property = if block == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_91c0,
            crate::cell_refs::operations::ni_alpha_property_construct(e, crate::word_as(block))
        )
        .addr()
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_ed90,
        crate::dispatch::forward::bgsautowater_forward(
            e,
            crate::word_as(property),
            crate::word_as(1u32)
        )
    );
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(node),
            crate::word_as(property)
        )
    );
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
    typed_call!(
        crate::forms::FAMILY,
        0x004b_6e90,
        crate::forms::impact_records::add_no_lighting_property_recurse(e, crate::word_as(node))
    );
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_7e30,
        crate::shader::manager::prepare_object(
            e,
            crate::word_as(node),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let process = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32();
    let attach_target = typed_call!(
        crate::dispatch::FAMILY,
        0x0052_4cf0,
        crate::dispatch::forward::tesobjectweap_forward(e, crate::word_as(process))
    )
    .into_ret()
    .u32();
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
    e.vcall(attach_target, 0xdc, &args![node, 1u32]);
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    e.with_stack(12, |e, update| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0099_0f20, fn_00990f20()),
        entry!(0x0099_11c0, fn_009911c0(Ptr<CombatManager>)),
        entry!(0x0099_1600, fn_00991600(Ptr<CombatManager>, u8)),
        entry!(0x0099_1770, fn_00991770(Ptr<CombatManager>)),
    ]
}
