//! Combat group lifetime and membership.
use super::combat_coordination::{CombatGroup, CombatTarget};
use super::combat_procedures::component_time_stamp_age as age;
use engine_core::{args, entry, typed::leaf, typed_call, AbiFn, Engine, Layout, Ptr};

const MANAGER: u32 = 0x011f_1958;

fn release_pointer(e: &mut Engine, field: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, field)
    );
}

// Typed from 00985f90
/// Unregister actors before freeing clusters and dismantling the arrays in reverse order.
/// Each actor list has a fixed trip count, but deleting a cluster can change the next bound.
pub fn destroy(e: &mut Engine, group: Ptr) {
    let targets = target_count(e, group);
    for index in 0..targets {
        let actor = target_actor(e, group, index);
        let manager = Ptr::new(e.mem.u32(MANAGER));
        typed_call!(
            super::FAMILY,
            0x0099_26e0,
            super::operations::combatmanager_invoke_2(e, manager, group, Ptr::new(actor))
        );
    }
    let members = typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, group)
    );
    for index in 0..members {
        let actor = typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(e, group, index)
        );
        let manager = Ptr::new(e.mem.u32(MANAGER));
        typed_call!(
            super::FAMILY,
            0x008d_0600,
            super::process_lists::print_lists(e, manager, group.addr(), actor)
        );
    }
    let clusters = group.byte_add(CombatGroup::CLUSTER_ARRAY);
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, clusters)) {
        let slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, clusters, index)
        );
        let cluster = Ptr::new(e.mem.u32(slot));
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, cluster)
        );
        index += 1;
    }
    e.call(0x0098_78b0, &args![group, 1u32]);
    release_pointer(e, group.byte_add(CombatGroup::spDebugGeometry.off));
    typed_call!(
        super::FAMILY,
        0x0098_f540,
        super::lifecycle::combatgroup_destruct_6(e, clusters)
    );
    release_pointer(e, group.byte_add(CombatGroup::spSearchDebugGeometry.off));
    typed_call!(
        super::FAMILY,
        0x0098_f4f0,
        super::lifecycle::combatgroup_destruct_5(
            e,
            group.byte_add(CombatGroup::SEARCH_TELEPORT_DOORS)
        )
    );
    typed_call!(
        super::FAMILY,
        0x0098_f2d0,
        super::lifecycle::combatgroup_destruct_4(e, group.byte_add(CombatGroup::SEARCH_LOCATIONS))
    );
    release_pointer(e, group.byte_add(CombatGroup::spPathingLOSGridMap.off));
    typed_call!(
        super::FAMILY,
        0x0098_f020,
        super::lifecycle::combatgroup_destruct_3(e, group.byte_add(CombatGroup::MEMBER_ARRAY))
    );
    typed_call!(
        super::FAMILY,
        0x0098_ed60,
        super::lifecycle::combatgroup_destruct_2(e, group.byte_add(8))
    );
}

fn start_timers(e: &mut Engine, group: Ptr, offsets: &[u32]) {
    for &offset in offsets {
        typed_call!(
            super::FAMILY,
            0x0090_6f60,
            super::lifecycle::construct_2(e, group.byte_add(offset))
        );
    }
}

fn init_pointer(e: &mut Engine, field: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, field, Ptr::NULL)
    );
}

// Typed from 00985d10
/// Set up the roster, strategy, detection and search state. Several flags occupy
/// just one byte and leave the rest of their word untouched.
pub fn construct(e: &mut Engine, group: Ptr, id: u32) -> Ptr {
    let base = group.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, id);
    typed_call!(
        super::FAMILY,
        0x0098_ed30,
        super::operations::combatgroup_construct(e, group.byte_add(8))
    );
    typed_call!(
        super::FAMILY,
        0x0098_eff0,
        super::operations::combatgroup_construct_2(e, group.byte_add(CombatGroup::MEMBER_ARRAY))
    );
    e.mem.set_u32(base + CombatGroup::pGroupStrategy.off, 0);
    e.mem.set_u8(base + CombatGroup::bStrategyForced.off, 0);
    start_timers(e, group, &[0x30, 0x38]);
    e.mem
        .set_u32(base + CombatGroup::iLastGroupStrategyChosenIndex.off, 0);
    typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(
            e,
            group.byte_add(CombatGroup::fLastGroupStrategyChosenTimeStamp.off)
        )
    );
    start_timers(e, group, &[0x48, 0x50]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            base + CombatGroup::DETECTION_DIALOGUE_TIMERS,
            8,
            10,
            0x0090_6f60
        )
    );
    start_timers(e, group, &[0xa8, 0xb0, 0xb8]);
    let unset = e.mem.u32(0x0101_2054);
    for offset in [0xc0, 0xc4, 0xc8, 0xcc] {
        e.mem.set_u32(base + offset, unset);
    }
    e.mem.set_u32(base + CombatGroup::iSearchCount.off, 0);
    init_pointer(e, group.byte_add(CombatGroup::spPathingLOSGridMap.off));
    start_timers(e, group, &[0xd8, 0xe0]);
    let earliest = -e.mem.f32(0x0108_d540);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            group.byte_add(CombatGroup::fSearchStartedTimeStamp.off),
            earliest
        )
    );
    e.mem.set_u32(base + CombatGroup::pSearchingMember.off, 0);
    typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(
            e,
            group.byte_add(CombatGroup::SEARCH_CENTER)
        )
    );
    for offset in [0, 4, 8] {
        e.mem.set_u32(
            base + CombatGroup::SEARCH_FOCAL_POINT + offset,
            e.mem.u32(0x011f_426c + offset),
        );
    }
    e.mem.set_u32(base + CombatGroup::fSearchRadius.off, 0);
    typed_call!(
        super::FAMILY,
        0x0098_f2a0,
        super::operations::combatgroup_construct_3(
            e,
            group.byte_add(CombatGroup::SEARCH_LOCATIONS)
        )
    );
    typed_call!(
        super::FAMILY,
        0x0098_f4c0,
        super::lifecycle::combatgroup_construct_3(
            e,
            group.byte_add(CombatGroup::SEARCH_TELEPORT_DOORS)
        )
    );
    init_pointer(e, group.byte_add(CombatGroup::spSearchDebugGeometry.off));
    e.mem
        .set_u8(base + CombatGroup::bUpdateSearchDebugGeometry.off, 0);
    typed_call!(
        super::FAMILY,
        0x0098_f510,
        super::lifecycle::combatgroup_construct_4(e, group.byte_add(CombatGroup::CLUSTER_ARRAY))
    );
    for offset in [0x148, 0x14c, 0x150] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem
        .set_u8(base + CombatGroup::cCombatMusicState.off, 0xff);
    init_pointer(e, group.byte_add(CombatGroup::spDebugGeometry.off));
    group
}

fn expired(e: &mut Engine, timer: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x008d_7f80,
        super::process_actions::highprocess_test_clock(e, timer)
    )
}

fn restart(e: &mut Engine, timer: Ptr, delay: f32) {
    typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(e, timer, delay)
    );
}

// Typed from 00986150
/// Refresh targeting, strategy and strength before deciding whether to start
/// the music timer or commit its result. Both strength thresholds are strict.
pub fn update(e: &mut Engine, group: Ptr<CombatGroup>) {
    use super::process_tasks::component_setting_float as setting;
    let raw = group.cast();
    typed_call!(
        super::FAMILY,
        0x0098_ce80,
        super::combat_groups::combat_group_update_counts(e, raw)
    );
    let target = group.byte_add(CombatGroup::TARGET_UPDATE_TIMER);
    if expired(e, target) {
        typed_call!(
            super::FAMILY,
            0x0098_cf70,
            super::combat_groups::combatgroup_update_target_count(e, raw)
        );
        typed_call!(
            super::FAMILY,
            0x0098_d030,
            super::combat_coordination::drop_invalid_targets(e, group)
        );
        let delay = e.mem.f32(0x0101_62c0);
        restart(e, target, delay);
    }
    typed_call!(
        super::FAMILY,
        0x0098_d1a0,
        super::combat_coordination::run_group_strategy(e, group)
    );
    typed_call!(
        super::FAMILY,
        0x0098_a580,
        super::combat_coordination::update_group_search(e, group)
    );
    let strength = group.byte_add(CombatGroup::COMBAT_STRENGTH_TIMER);
    if expired(e, strength) {
        typed_call!(
            super::FAMILY,
            0x0098_c870,
            super::combat_behavior::combat_group_update_combat_strength(e, raw)
        );
        let delay = setting(e, 0x011c_fe84);
        restart(e, strength, delay);
    }
    if typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, raw)
    ) > 1
    {
        typed_call!(
            super::FAMILY,
            0x0098_d2c0,
            super::combat_coordination::cluster_group_members(e, group)
        );
    }
    if e.get(group, CombatGroup::cCombatMusicState) != -1 {
        return;
    }
    let timer = group.byte_add(CombatGroup::COMBAT_MUSIC_UPDATE_TIMER);
    let running = typed_call!(
        super::FAMILY,
        0x0097_fa50,
        super::process_actions::combatcontroller_get_step(e, timer)
    );
    if !running {
        if typed_call!(
            super::FAMILY,
            0x0097_ef30,
            super::methods::get_offset_3(e, raw)
        ) == 0
        {
            let delay = setting(e, 0x011c_eb44);
            restart(e, timer, delay);
        }
        return;
    }
    if !expired(e, timer) {
        return;
    }
    e.set(group, CombatGroup::cCombatMusicState, 0);
    let opponent = e.get(group, CombatGroup::fTargetCombatStrength);
    if opponent > 0.0 {
        let ratio = e.get(group, CombatGroup::fMemberCombatStrength) / opponent;
        if setting(e, 0x011c_ee6c) < ratio && ratio < setting(e, 0x011c_f944) {
            e.set(group, CombatGroup::cCombatMusicState, 1);
        }
    }
}

// Typed from 009867d0
/// Existing members succeed immediately. New members must be able to fight every
/// target and must not be a target themselves.
pub fn add_member(e: &mut Engine, group: Ptr, actor: Ptr) -> bool {
    use super::combat_roster::{bool_setting, log_actor_message, CombatMember, TINT_SETTING};
    if actor.is_null() {
        return false;
    }
    if typed_call!(
        super::FAMILY,
        0x0098_6a80,
        super::operations::combat_group_is_member(e, group, actor)
    ) {
        return true;
    }
    let eligible = typed_call!(
        super::FAMILY, 0x0098_6aa0,
        super::combat_groups::combat_group_can_add_member(e, group, actor); inline
    );
    if !eligible {
        return false;
    }
    if typed_call!(
        super::FAMILY,
        0x0098_65b0,
        super::operations::combat_group_is_target(e, group, actor)
    ) {
        log_actor_message(e, actor, 0x0108_d600);
        return false;
    }
    e.with_stack(CombatMember::SIZE, |e, member| {
        typed_call!(
            super::FAMILY,
            0x0098_6950,
            super::methods::combatgroup_construct(e, member, actor)
        );
        let array = group.byte_add(CombatGroup::MEMBER_ARRAY).cast();
        typed_call!(
            super::FAMILY,
            0x0098_f180,
            super::combat_roster::append_member(e, array, member.cast())
        );
    });
    let manager = Ptr::new(e.mem.u32(MANAGER));
    typed_call!(
        super::FAMILY,
        0x0099_2700,
        super::operations::combatmanager_invoke_3(e, manager, group.addr(), actor)
    );
    if bool_setting(e, TINT_SETTING) && e.vcall(actor.addr(), 0x1d0, &[]).u32() != 0 {
        let number = e.mem.u32(group.addr());
        let colour = typed_call!(
            crate::scripts::FAMILY,
            0x005d_8550,
            crate::scripts::quest_commands::rotating_entry(e, number)
        );
        let [red, green, blue] = [0, 4, 8].map(|off| e.mem.f32(colour + off));
        e.with_stack(12, |e, rgb| {
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, rgb, red, green, blue)
            );
            let node = Ptr::new(e.vcall(actor.addr(), 0x1d0, &[]).u32());
            typed_call!(
                crate::forms::FAMILY,
                0x004b_6360,
                crate::forms::impact_records::tint_scenegraph(e, node, rgb, Ptr::NULL)
            );
        });
    }
    typed_call!(
        super::FAMILY,
        0x0097_f220,
        super::methods::set_float_minus_one(e, group.byte_add(CombatGroup::CLUSTER_UPDATE_TIMER))
    );
    true
}

fn outside_radius(e: &mut Engine, group: Ptr<CombatGroup>, actor: Ptr, setting: u32) -> bool {
    let radius = super::process_tasks::component_setting_float(e, setting);
    let found = typed_call!(
        super::FAMILY, 0x0098_9880,
        super::combat_groups::combatgroup_query_get_world_location(e, group.cast(), actor, radius); inline
    );
    found.is_null()
}

fn stationary_search(e: &mut Engine, group: Ptr<CombatGroup>) -> bool {
    if e.get(group, CombatGroup::iSearchCount) != 1 {
        return false;
    }
    let slot = group.byte_add(CombatGroup::spPathingLOSGridMap.off);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) == 0 {
        return false;
    }
    let handler = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    let distance = typed_call!(
        super::FAMILY,
        0x004a_7bd0,
        super::records::virtual_actor_path_handler_get_distance_traveled(e, Ptr::new(handler))
    );
    f64::from(distance) == e.mem.f64(0x0101_2060)
}

// Typed from 00987220
/// Decide whether a target has gone stale. Detection and notice have separate
/// clocks, and an active attacker gets a second, longer notice interval.
pub fn should_drop(e: &mut Engine, group: Ptr<CombatGroup>, target: Ptr<CombatTarget>) -> bool {
    use super::process_tasks::component_setting_float as setting;
    let actor = e.get(target, CombatTarget::pActor);
    let detected = target.byte_add(CombatTarget::fLastDetectedTimeStamp.off);
    let noticed = target.byte_add(CombatTarget::fLastNoticedTimeStamp.off);
    if typed_call!(
        super::FAMILY,
        0x0098_a2e0,
        super::methods::combatgroup_address_of_i_non_fleeing_member_count(e, group.cast())
    ) {
        if age(e, detected) > setting(e, 0x011c_e290) {
            return true;
        }
        if age(e, detected) > setting(e, 0x011c_e750)
            && outside_radius(e, group, actor, 0x011c_e38c)
        {
            return true;
        }
    }
    if age(e, noticed) > setting(e, 0x011c_e744) {
        if e.get(target, CombatTarget::sAttackerCount) == 0 {
            return true;
        }
        if age(e, noticed) > setting(e, 0x011c_f368)
            && (stationary_search(e, group) || outside_radius(e, group, actor, 0x011c_f3fc))
        {
            return true;
        }
    }
    let searches = e.get(group, CombatGroup::iSearchCount);
    if searches != 0 {
        let last = u32::from(e.get(target, CombatTarget::sLastSearchNoticed));
        if searches > last.wrapping_add(super::combat_coordination::int_setting(e, 0x011c_ef50)) {
            return true;
        }
        let started = group.byte_add(CombatGroup::fSearchStartedTimeStamp.off);
        let attacked = target.byte_add(CombatTarget::fLastAttackedMemberTimeStamp.off);
        if age(e, started) < setting(e, 0x011c_f0a4)
            && age(e, attacked) >= setting(e, 0x011c_f0a4)
            && super::combat_procedures::component_time_stamp(e, detected)
                == -e.mem.f32(0x0108_d540)
            && age(e, noticed) > setting(e, 0x011c_f3b4)
        {
            return true;
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bd0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind(e, actor)
    ) || (e.vcall(actor.addr(), 0x22c, &args![0u32]).bool()
        && !e.vcall(actor.addr(), 0x2e8, &[]).bool())
}

fn target_record(e: &mut Engine, targets: Ptr, index: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0096_a2b0,
        super::playercharacter_p4::fn_0096a2b0(e, targets, index)
    )
}

fn accepts_targets(e: &mut Engine, group: Ptr, targets: Ptr) -> bool {
    let mut i = 0;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets)) {
        let record = target_record(e, targets, i);
        let actor = Ptr::new(e.mem.u32(record.addr()));
        let allowed = typed_call!(
            super::FAMILY, 0x0098_66d0,
            super::combat_groups::combat_group_can_add_target(e, group, actor); inline
        );
        if !allowed {
            return false;
        }
        i += 1;
    }
    true
}

fn report_rejection(e: &mut Engine, actor: Ptr, message: u32) {
    let name = e.vcall(actor.addr(), 0x130, &[]).u32();
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
    e.call(0x005b_5e40, &args![message, id, name]);
}

fn move_clusters(e: &mut Engine, group: Ptr, source: Ptr) {
    let mut i = 0u32;
    loop {
        let count = typed_call!(
            super::FAMILY,
            0x0098_77c0,
            super::combat_roster::cluster_count(e, source.cast())
        );
        // The loop compares the full index against the sign-extended low byte.
        let limit = u32::from_ne_bytes(
            i32::from(i8::from_ne_bytes([count.to_le_bytes()[0]])).to_ne_bytes(),
        );
        if i >= limit {
            break;
        }
        let byte = i.to_le_bytes()[0];
        let cluster = typed_call!(
            super::FAMILY, 0x0098_de60,
            super::combat_roster::cluster_at(e, crate::word_as(source), crate::word_as(byte)); words source, byte
        );
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), cluster);
            let dest = group.byte_add(CombatGroup::CLUSTER_ARRAY);
            typed_call!(
                super::FAMILY,
                0x007c_b2e0,
                super::components::hitdata_update_array_reserve_slot(e, dest, slot)
            );
        });
        i += 1;
    }
    typed_call!(
        super::FAMILY,
        0x0098_77e0,
        super::combat_roster::release_clusters(e, source.cast())
    );
}

// Typed from 00987530
/// Validate both target lists before moving anything. A rejected actor is
/// logged, but does not prevent the remaining actors from joining.
pub fn merge(e: &mut Engine, group: Ptr, source: Ptr) -> bool {
    let targets = Ptr::new(typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, source.addr())
    ));
    if !accepts_targets(e, group, targets)
        || !accepts_targets(e, source, group.byte_add(CombatGroup::TARGET_ARRAY))
    {
        return false;
    }
    move_clusters(e, group, source);
    let members = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, source)
    );
    let mut i = 0;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, members)) {
        let record = typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(e, Ptr::new(members), i)
        );
        let actor = Ptr::new(e.mem.u32(record));
        let accepted = typed_call!(super::FAMILY, 0x0098_67d0, add_member(e, group, actor); inline);
        if accepted {
            e.vcall(actor.addr(), 0x3fc, &args![group]);
            let dest = typed_call!(
                super::FAMILY,
                0x0098_65f0,
                super::operations::combat_member_query(e, group, actor)
            );
            if !dest.is_null() {
                typed_call!(
                    super::FAMILY,
                    0x0098_5980,
                    super::lifecycle::combatgroup_initialize_f_damage_per_second(
                        e,
                        dest,
                        Ptr::new(record)
                    )
                );
            }
        } else {
            report_rejection(e, actor, 0x0108_d6a0);
        }
        i += 1;
    }
    let mut i = 0;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets)) {
        let record = target_record(e, targets, i);
        let actor = Ptr::new(e.mem.u32(record.addr()));
        if typed_call!(
            super::FAMILY,
            0x0098_6410,
            super::combat_roster::add_target(e, group.cast(), actor)
        ) {
            let dest = typed_call!(
                super::FAMILY,
                0x0098_65d0,
                super::operations::combat_target_query(e, group, actor)
            );
            if !dest.is_null() {
                typed_call!(
                    super::FAMILY,
                    0x0098_5520,
                    super::combat_roster::merge_target(e, dest.cast(), record.cast())
                );
            }
        } else {
            report_rejection(e, actor, 0x0108_d664);
        }
        i += 1;
    }
    let state = typed_call!(
        super::FAMILY,
        0x0098_7800,
        super::records::get_combat_group_c_combat_music_state(e, source)
    );
    if state != -1 {
        e.mem.set_u8(
            group.addr() + CombatGroup::cCombatMusicState.off,
            state.to_ne_bytes()[0],
        );
    }
    true
}

fn target_count(e: &mut Engine, group: Ptr) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, group)
    )
}

fn target_actor(e: &mut Engine, group: Ptr, index: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0096_8630,
        super::playercharacter_p4::fn_00968630(e, group, index)
    )
}

fn squared_offset(e: &mut Engine, from: Ptr, to: Ptr, out: Ptr) -> f32 {
    subtract(e, from, to, out);
    typed_call!(
        crate::pathing::FAMILY,
        0x004a_7290,
        crate::pathing::point::length_squared(e, out.cast())
    )
}

// Typed from 009892a0
/// Place avoid nodes around targets inside the sphere about the route midpoint.
/// The excluded actor never receives a position query.
pub fn avoid_route(
    e: &mut Engine,
    group: Ptr,
    actor: Ptr,
    end: Ptr,
    radius: f32,
    mut array: Ptr,
    exclude: Ptr,
) -> Ptr {
    use super::combat_roster::{add_avoid_node, avoid_array_or_new, copy_point};
    use super::process_tasks::component_setting_float as setting;
    use crate::native::to_float;
    e.with_stack(0x40, |e, frame| {
        let middle = frame.byte_add(12);
        let point = frame.byte_add(0x24);
        let start = e.vcall(actor.addr(), 0x1f4, &[]).u32();
        let two = e.mem.f32(0x0101_62c0);
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(e, Ptr::new(start), frame.cast(), end.cast())
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(e, sum, middle.cast(), two)
        );
        let half_squared = squared_offset(e, end, middle, frame.byte_add(0x18));
        let radius = f64::from(radius);
        let extent = to_float(radius * radius + f64::from(half_squared));
        let a = f64::from(setting(e, 0x011c_f380));
        let b = f64::from(setting(e, 0x011c_f380));
        let limit = to_float(a * b * f64::from(extent));
        for index in 0..target_count(e, group) {
            let other = target_actor(e, group, index);
            if other == exclude.addr() {
                continue;
            }
            let position = e.vcall(other, 0x1f4, &[]).u32();
            copy_point(e, point, position);
            if squared_offset(e, middle, point, frame.byte_add(0x30)) < limit {
                array = avoid_array_or_new(e, array);
                let cost = setting(e, 0x011c_fcf8);
                let radius = setting(e, 0x011c_e648);
                add_avoid_node(e, array, point, radius, cost);
            }
        }
        array
    })
}

fn world_location(e: &mut Engine, actor: Ptr, out: Ptr) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5650,
        crate::cell_refs::operations::tes_object_refr_get_world_location(e, actor, out)
    );
}

// Typed from 009895a0
/// Gather nearby targets using their world spaces. Create the array only on
/// the first match and preserve a supplied array when none qualify.
pub fn avoid_nearby(e: &mut Engine, group: Ptr, actor: Ptr, mut array: Ptr) -> Ptr {
    use super::combat_roster::{add_avoid_node, avoid_array_or_new};
    use super::process_tasks::component_setting_float as setting;
    let count = target_count(e, group);
    let a = f64::from(setting(e, 0x011c_ea50));
    let b = f64::from(setting(e, 0x011c_ea50));
    let limit = crate::native::to_float(a * b);
    e.with_stack(0x20, |e, origin| {
        let location = origin.byte_add(0x10);
        world_location(e, actor, origin);
        for index in 0..count {
            let other = target_actor(e, group, index);
            world_location(e, Ptr::new(other), location);
            let distance = e.call(0x0052_7a40, &args![origin, location]).f32();
            if distance < limit {
                array = avoid_array_or_new(e, array);
                let cost = setting(e, 0x011c_eb2c);
                let radius = setting(e, 0x011c_e900);
                let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
                add_avoid_node(e, array, Ptr::new(point), radius, cost);
            }
        }
    });
    array
}

struct Side {
    count: u32,
    positions: u32,
    centre: Ptr,
    temporary: Ptr,
}

impl Side {
    fn gather(&self, e: &mut Engine, mut actor_at: impl FnMut(&mut Engine, u32) -> u32) {
        for i in 0..self.count {
            let actor = actor_at(e, i);
            let position = e.vcall(actor, 0x1f4, &[]).u32();
            let slot = Ptr::new(self.positions + 12 * i);
            super::combat_roster::copy_point(e, slot, position);
            typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(e, self.centre.cast(), slot.cast())
            );
        }
    }

    fn fraction_behind(&self, e: &mut Engine, plane: Ptr, reference: Ptr) -> f64 {
        let mut behind = 0u32;
        for i in 0..self.count {
            subtract(e, Ptr::new(self.positions + 12 * i), plane, self.temporary);
            let dot = typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, self.temporary, reference)
            );
            if f64::from(dot) < e.mem.f64(0x0101_2060) {
                behind += 1;
            }
        }
        f64::from(crate::native::to_float(
            f64::from(behind) / f64::from(self.count),
        ))
    }
}

fn subtract(e: &mut Engine, a: Ptr, b: Ptr, out: Ptr) {
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(e, a.cast(), out.cast(), b.cast())
    );
}

fn add(e: &mut Engine, a: Ptr, b: Ptr, out: Ptr) {
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(e, a.cast(), out.cast(), b.cast())
    );
}

// Typed from 009899a0
/// Split the two position sets with the game's plane between their centres.
/// Keep the aligned position tables and temporaries at their guest stack offsets
/// because position queries and vector calls observe those addresses.
pub fn intersect(e: &mut Engine, group: Ptr) -> bool {
    use engine_core::units::crt::glue::alloca16_esp;
    let members = typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, group)
    );
    let targets = target_count(e, group);
    if members == 0 || targets == 0 || (members == 1 && targets == 1) {
        return false;
    }
    let count = members.wrapping_add(targets);
    let bytes = 0x124u32.wrapping_add(count.wrapping_mul(12));
    e.with_stack(bytes, |e, block| {
        let top = block.addr().wrapping_add(bytes);
        let local = |off: u32| Ptr::<()>::new(top - off);
        let left = Side {
            count: members,
            positions: alloca16_esp(top - 0x104, 12 * members),
            centre: local(0x4c),
            temporary: local(0xa0),
        };
        let right = Side {
            count: targets,
            positions: alloca16_esp(left.positions, 12 * targets),
            centre: local(0x74),
            temporary: local(0xb0),
        };
        for centre in [left.centre, right.centre] {
            super::combat_roster::copy_point(e, centre, 0x011f_426c);
        }
        left.gather(e, |e, index| {
            typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(e, group, index)
            )
        });
        right.gather(e, |e, index| target_actor(e, group, index));
        let combined = local(0x80);
        add(e, left.centre, right.centre, combined);
        for (sum, n) in [
            (left.centre, members),
            (right.centre, targets),
            (combined, count),
        ] {
            let divisor = crate::native::to_float(f64::from(n));
            typed_call!(
                crate::animation::FAMILY,
                0x0049_41c0,
                crate::animation::anim_object::vector_scale_inverse(e, sum, divisor)
            );
        }
        let direction = local(0x24);
        let offset = local(0x5c);
        subtract(e, right.centre, left.centre, direction);
        subtract(e, combined, left.centre, offset);
        let along = typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, offset, direction)
        );
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0045_79e0,
            crate::pathing::point::root_of(e, along)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, direction.cast())
        );
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(e, direction.cast(), local(0xc0).cast(), distance)
        );
        let plane = local(0x30);
        let reference = local(0x14);
        add(e, left.centre, scaled.cast(), plane);
        subtract(e, left.centre, plane, reference);
        let a = left.fraction_behind(e, plane, reference);
        let b = right.fraction_behind(e, plane, reference);
        let low = e.mem.f64(0x0102_6998);
        let high = e.mem.f64(0x0105_1680);
        (a > low && b > low) || (a < high && b < high)
    })
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0098_99a0, intersect(Ptr) -> bool),
        entry!(0x0098_92a0, avoid_route(Ptr, Ptr, Ptr, f32, Ptr, Ptr) -> Ptr),
        entry!(0x0098_95a0, avoid_nearby(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0098_7530, merge(Ptr, Ptr) -> bool),
        entry!(
            0x0098_7220,
            should_drop(Ptr<CombatGroup>, Ptr<CombatTarget>) -> bool
        ),
        entry!(0x0098_67d0, add_member(Ptr, Ptr) -> bool),
        entry!(0x0098_5d10, construct(Ptr, u32) -> Ptr),
        entry!(0x0098_6150, update(Ptr<CombatGroup>)),
        entry!(0x0098_5f90, destroy(Ptr)),
    ]
}
