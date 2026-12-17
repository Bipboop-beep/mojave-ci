use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const CLOSEST_POINT_VTABLE: u32 = 0x010c_476c;

const LABEL_CHECK_HULL: u32 = 0x010c_ec34;

const LABEL_CHILDREN: u32 = 0x010c_ec28;

const LABEL_END: u32 = 0x0107_6f38;

const LABEL_STATIC_LIST: u32 = 0x010c_ec40;

const PENETRATION_FLAG_VTABLE: u32 = 0x010c_ebd0;

fn far_distance_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(FAR_DISTANCE))
}

fn monitor_record(e: &mut Engine, label: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}

fn monitor_start_record(e: &mut Engine, first: u32, second: u32) {
    let stream = monitor_stream(e);
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}

const FAR_DISTANCE: u32 = 0x0104_da48;

fn monitor_stream(e: &mut Engine) -> u32 {
    let index: u32 = e.global(MONITOR_SLOT);
    e.call(TLS_GET_VALUE, &args![index]).u32()
}

fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

const MONITOR_SLOT: u32 = 0x0126_835c;

const TLS_GET_VALUE: u32 = 0x00fd_f044;

type AgentRegistration = ([u32; 4], u8, u32, u32);

// Typed from 00d339d0
pub fn hkp_convex_list_agent_static_get_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    let (a, b, c, collector) = (body_a.addr(), body_b.addr(), input.addr(), collector.addr());
    monitor_start_record(e, LABEL_STATIC_LIST, LABEL_CHECK_HULL);
    // The exe's frame: the flag collector at +0xC, the closest-point collector at +0x44 and the
    // record at +0x14.
    e.with_stack(0xd0, |e, frame| {
        let frame = frame.addr();
        let flagged = frame + 0xc;
        e.mem.set_u32(flagged, PENETRATION_FLAG_VTABLE);
        e.mem.set_u8(flagged + 4, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_c2b0, crate::havok::gsk_contacts::hkpgskbaseagent_link::hkp_gsk_base_agent_static_get_penetrations(e,crate::word_as(Ptr::<()>::new(a)),crate::word_as(Ptr::<()>::new(b)),crate::word_as(c),crate::word_as(Ptr::<()>::new(flagged))));
        if e.mem.u8(flagged + 4) != 0 {
            monitor_record(e, LABEL_CHILDREN);
            typed_call!(
                FAMILY,
                0x00d3_47d0,
                crate::havok::collision_agents::hkpconvexlistagent_install_table_and_call_2(
                    e, body_a, body_b, input, collector
                )
            );
            return;
        }
        let closest = frame + 0x44;
        let far = far_distance_bits(e);
        e.mem.set_u32(closest + 0x2c, far);
        e.mem.set_u32(closest + 4, far);
        e.mem.set_u32(closest, CLOSEST_POINT_VTABLE);
        e.mem.set_u32(closest + 0x30, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_c450, crate::havok::gsk_contacts::hkpgskbaseagent_link::hkp_gsk_base_agent_static_get_closest_points(e,crate::word_as(Ptr::<()>::new(a)),crate::word_as(Ptr::<()>::new(b)),crate::word_as(Ptr::<()>::new(c)),crate::word_as(Ptr::<()>::new(closest))));
        if e.mem.u32(closest + 0x30) == 0 {
            return;
        }
        let collidable = e.mem.u32(b);
        let limit = e.mem.f32(collidable + 0x18);
        let distance = e.mem.f32(closest + 0x2c);
        if limit < distance {
            let record = frame + 0x14;
            let first = e.mem.bytes(closest + 0x10, 0x10);
            e.mem.write(record, &first);
            let second = e.mem.bytes(closest + 0x20, 0x10);
            e.mem.write(record + 0x10, &second);
            e.mem.set_u32(record + 0x20, a);
            e.mem.set_u32(record + 0x24, b);
            e.vcall(collector, 4, &args![record]);
        } else {
            monitor_record(e, LABEL_CHILDREN);
            typed_call!(
                FAMILY,
                0x00d3_47d0,
                crate::havok::collision_agents::hkpconvexlistagent_install_table_and_call_2(
                    e, body_a, body_b, input, collector
                )
            );
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00d33b90
pub fn hkp_convex_list_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    monitor_start_record(e, LABEL_STATIC_LIST, LABEL_CHECK_HULL);
    e.with_stack(0xc, |e, frame| {
        let flagged = frame.addr();
        e.mem.set_u32(flagged, PENETRATION_FLAG_VTABLE);
        e.mem.set_u8(flagged + 4, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_c2b0, crate::havok::gsk_contacts::hkpgskbaseagent_link::hkp_gsk_base_agent_static_get_penetrations(e,crate::word_as(Ptr::<()>::new(body_a.addr())),crate::word_as(Ptr::<()>::new(body_b.addr())),crate::word_as(input.addr()),crate::word_as(Ptr::<()>::new(flagged))));
        if e.mem.u8(flagged + 4) != 0 {
            monitor_record(e, LABEL_CHILDREN);
            typed_call!(
                FAMILY,
                0x00d3_4790,
                crate::havok::collision_agents::hkpconvexlistagent_install_table_and_call(
                    e,
                    body_a,
                    body_b,
                    input,
                    collector.addr()
                )
            );
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00d33ef0
pub fn re_entering_multi_contact_mode_resets_the_machine(e: &mut Engine, this: Ptr, word: u32) {
    let this = this.addr();
    let machine = this.wrapping_add(0x30);
    let owner = e.mem.u32(this + 8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_d640,
        crate::havok::gsk_contacts::hkpgskmanifoldutil_manifold::hkgsk_manifold_cleanup(
            e,
            crate::word_as(machine),
            crate::word_as(owner),
            crate::word_as(word)
        )
    );
    e.mem.set_u8(this + 0x84, 0);
    if machine != 0 {
        e.mem.set_u32(machine, 0);
        e.mem.set_u32(machine + 4, 0);
        e.mem.set_u32(machine + 8, 0x8000_0000);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_4430,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::makes_a_track_with_one_end_sector(
            e,
            crate::word_as(machine)
        )
    );
    e.mem.set_u32(this + 0x3c, 0);
    e.mem.set_u16(this + 0x86, 0x19);
}

// Typed from 00d346b0
pub fn registration_hands_the_three_tables_to_the_registry(e: &mut Engine, registry: Ptr) {
    let registrations: [AgentRegistration; 3] = [
        (
            [0x00d3_3dd0, 0x00d3_4930, 0x00d3_4970, 0x00d3_49b0],
            1,
            0x16,
            0x12,
        ),
        (
            [0x00d3_43f0, 0x00d3_3b90, 0x00d3_39d0, 0x00d3_3ca0],
            0,
            0x12,
            0x16,
        ),
        (
            [0x00d3_4510, 0x00d3_3b90, 0x00d3_39d0, 0x00d3_3ca0],
            0,
            0x16,
            0x16,
        ),
    ];
    // The exe's 0x14-byte frame holds the table at +0.
    e.with_stack(0x14, |e, frame| {
        let table = frame.addr();
        for (functions, flag, word_1, word_2) in registrations {
            for (slot, function) in functions.iter().enumerate() {
                e.mem.set_u32(
                    table + 4 * u32::try_from(slot).expect("index fits in a game word"),
                    *function,
                );
            }
            e.mem.set_u8(table + 0x10, flag);
            e.mem.set_u8(table + 0x11, 1);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_bbe0,
                crate::havok::collision_manifolds::register_collision_agents(
                    e,
                    crate::word_as(registry.addr()),
                    crate::word_as(table),
                    crate::word_as(word_1),
                    crate::word_as(word_2)
                )
            );
        }
    });
}
