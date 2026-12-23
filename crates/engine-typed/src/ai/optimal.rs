//! Build the optimal-location request or find a reachable location before submitting a plain request.
use super::{actor_pathing, combat_behavior, methods, operations, FAMILY};
use crate::{cell_refs, pathing};
use engine_core::{
    args, entry, typed_call,
    x87::{x87_load32, x87_mul, x87_quiet_bits, x87_store32},
    AbiFn, Engine, Ptr,
};

fn range(e: &Engine, p: Ptr, offset: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(p.addr() + offset)))
}
fn half_minimum(e: &Engine, p: Ptr) -> f32 {
    f32::from_bits(x87_store32(x87_mul(
        x87_load32(e.mem.u32(p.addr() + 0x14)),
        e.mem.f64(0x0101_1588),
    )))
}
fn copy_location(e: &mut Engine, from: u32, to: Ptr) {
    for off in [0, 4, 8, 12] {
        let word = e.mem.u32(from + off);
        e.mem.set_u32(to.addr() + off, word);
    }
}
fn find_location(e: &mut Engine, p: Ptr, location: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0097_ee20,
        methods::bgs_world_location_initialize(e, location)
    );
    let controller = Ptr::new(e.mem.u32(p.addr() + 4));
    let state = typed_call!(
        cell_refs::FAMILY,
        0x0058_6150,
        cell_refs::records::get_tes_world_space_p_music_type(e, controller)
    );
    let absolute = range(e, p, 0x1c);
    let half = half_minimum(e, p);
    let max = range(e, p, 0x18);
    let min = range(e, p, 0x14);
    if !e
        .call(
            0x0099_e840,
            &args![state, min, max, half, absolute, location, 1u32],
        )
        .bool()
    {
        return false;
    }
    let point = location.addr();
    typed_call!(
        FAMILY,
        0x009a_02a0,
        combat_behavior::combat_state_check_movement(e, state, point, 1u8, 0u8)
    )
}
fn set_ranges(e: &mut Engine, p: Ptr, request: Ptr) {
    let min = range(e, p, 0x14);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7610,
        crate::forms::unplaced_a_004::set_float_b0(e, crate::word_as(request), crate::word_as(min))
    );
    let max = range(e, p, 0x18);
    typed_call!(
        pathing::FAMILY,
        0x006e_5ee0,
        pathing::requests::opt_set_max(e, request, max)
    );
    let half = half_minimum(e, p);
    typed_call!(
        pathing::FAMILY,
        0x006e_4ef0,
        pathing::covered_move::set_height_4ef0(e, request.cast(), half)
    );
    let absolute = range(e, p, 0x1c);
    typed_call!(
        pathing::FAMILY,
        0x006e_4320,
        pathing::cover_request::set_max_cover_distance(e, request.cast(), absolute)
    );
}

// Typed from 009d5000
pub fn create(e: &mut Engine, p: Ptr, far: bool) -> bool {
    let since = super::combat_procedures::component_time_stamp_age(e, p.byte_add(0x60));
    if f64::from(since) < e.mem.f64(0x0102_0998) {
        return false;
    }
    e.mem.set_u8(p.addr() + 0x33, 1);
    e.with_stack(0x1f0, |e, base| {
        let optimal = e.mem.u8(0x011a_5b70) != 0;
        let actor = Ptr::new(typed_call!(
            FAMILY,
            0x0099_6de0,
            operations::combat_procedure_get_attacker(e, p)
        ));
        let target = Ptr::new(typed_call!(
            FAMILY,
            0x0099_6e00,
            operations::combat_procedure_get_target(e, p)
        ));
        let location = base.byte_add(0xf4);
        let request = if optimal {
            let r = base.byte_add(0x11c);
            typed_call!(
                pathing::FAMILY,
                0x006e_5d10,
                pathing::requests::opt_new(e, r.cast())
            );
            r
        } else {
            if !find_location(e, p, location) {
                return false;
            }
            let r = base.byte_add(0x3c);
            typed_call!(
                pathing::FAMILY,
                0x006e_2420,
                pathing::requests::request_construct(e, r)
            );
            r
        };
        let radius = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_e57c)));
        let world = typed_call!(
            cell_refs::FAMILY,
            0x0057_5d70,
            cell_refs::reference_streams::tes_object_refr_get_world_space(e, actor)
        );
        let cell = e.mem.u32(actor.addr() + 0x40);
        let point = if optimal {
            e.vcall(target.addr(), 0x1f4, &[]).u32()
        } else {
            typed_call!(FAMILY, 0x0097_b940, methods::combatactions_get(e, location)).addr()
        };
        typed_call!(
            FAMILY,
            0x008b_3880,
            actor_pathing::build_request(
                e,
                actor,
                request.addr(),
                point,
                cell,
                world,
                radius,
                0u32
            )
        );
        if optimal {
            set_ranges(e, p, request);
        }
        let accepted = typed_call!(
            FAMILY,
            0x008b_3630,
            actor_pathing::set_pathfinding_goal(e, actor, request.addr())
        );
        if accepted {
            if !optimal {
                let point = location.addr();
                copy_location(e, point, p.byte_add(0x40));
            }
            let out = base.byte_add(if optimal { 0x28 } else { 0x14 });
            let pos = typed_call!(
                cell_refs::FAMILY,
                0x0057_5650,
                cell_refs::operations::tes_object_refr_get_world_location(e, target, out)
            );
            copy_location(e, pos.addr(), p.byte_add(0x50));
            let mode = if far { 3u32 } else { 1 };
            typed_call!(
                FAMILY,
                0x0099_6e20,
                operations::combat_procedure_set_move_mode(e, p, mode)
            );
            if optimal {
                e.mem.set_u8(p.addr() + 0x33, 0);
            }
        }
        if optimal {
            typed_call!(
                pathing::FAMILY,
                0x006d_ad70,
                pathing::pathfind_solvers_a::request_base_destruct(e, request)
            );
        } else {
            typed_call!(
                pathing::FAMILY,
                0x006e_2620,
                pathing::requests::request_dtor(e, request)
            );
        }
        accepted
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_5000,create(Ptr,bool)->bool)]
}
