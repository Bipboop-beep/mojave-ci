//! Movement procedure path requests and avoidance.
use super::{combat_groups, combat_roster, combat_threat_map, group, operations, FAMILY};
use crate::{cell_refs, forms, pathing, scene};
use engine_core::x87::x87_step;
use engine_core::{entry, typed::leaf, typed_call, AbiFn, Engine, Ptr};

// Typed from 009d7bd0
pub fn movement_flag(e: &mut Engine, state: u32, bit: u32) -> bool {
    e.mem.u32(state + 0x90) & 1u32.wrapping_shl(bit) != 0
}
fn set_avoidance(e: &mut Engine, out: Ptr, nodes: Ptr) {
    typed_call!(
        pathing::FAMILY,
        0x006d_adb0,
        pathing::pathfind_cover_objects::avoid_node_array_assign(e, out, nodes.addr())
    );
}
fn extend_avoidance(
    e: &mut Engine,
    p: Ptr,
    out: Ptr,
    controller: Ptr,
    actor: Ptr,
    enemy: Option<Ptr>,
) {
    let array = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out.addr()));
    let destination = typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, p.addr() + 0x14)
    );
    let source = typed_call!(
        forms::FAMILY,
        0x004f_b070,
        forms::bgs_explosion::word_at_80(e, controller)
    );
    let nodes = match enemy {
        Some(target) => typed_call!(
            FAMILY,
            0x0098_92a0,
            group::avoid_route(
                e,
                Ptr::new(source),
                actor,
                Ptr::new(destination),
                0.0f32,
                Ptr::new(array),
                target
            )
        ),
        None => typed_call!(
            FAMILY,
            0x0098_9490,
            combat_roster::avoid_group_bounds(
                e,
                Ptr::new(source),
                actor.addr(),
                destination,
                0u32,
                Ptr::new(array)
            )
        ),
    };
    set_avoidance(e, out, nodes);
}

// Typed from 009d82e0
pub fn build_avoidance(e: &mut Engine, p: Ptr, out: Ptr) {
    let actor = Ptr::new(typed_call!(
        FAMILY,
        0x0099_6de0,
        operations::combat_procedure_get_attacker(e, p)
    ));
    let controller = Ptr::new(e.mem.u32(p.byte_add(4).addr()));
    let state = typed_call!(
        cell_refs::FAMILY,
        0x0058_6150,
        cell_refs::records::get_tes_world_space_p_music_type(e, controller)
    );
    let timeout = e.mem.f32(0x0101_2054);
    let position = e.vcall(actor.addr(), 0x1f4, &[]).u32();
    let manager = Ptr::new(e.mem.u32(0x011f_1958));
    let map = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, manager)
    );
    let nodes = typed_call!(
        FAMILY,
        0x009a_57a0,
        combat_threat_map::avoid_nodes(e, Ptr::new(map), Ptr::new(position), actor, timeout)
    );
    set_avoidance(e, out, nodes);
    let now = typed_call!(
        cell_refs::FAMILY,
        0x0043_5dd0,
        cell_refs::fields::extradataobjects_read_hit_clock(e)
    );
    typed_call!(
        FAMILY,
        0x009d_8410,
        combat_groups::combatproceduremove_update_time_stamp_set(e, state.addr(), now); inline
    );
    let kind = p.byte_add(0x3c).addr();
    let target = match e.mem.i32(kind) {
        0 | 1 => Ptr::new(typed_call!(
            FAMILY,
            0x0099_6e00,
            operations::combat_procedure_get_target(e, p)
        )),
        4 => {
            extend_avoidance(e, p, out, controller, actor, None);
            Ptr::NULL
        }
        _ => Ptr::NULL,
    };
    let flag = 0x011a_5653u32.wrapping_add(e.mem.u32(kind).wrapping_mul(8));
    if e.mem.u8(flag) != 0 {
        extend_avoidance(e, p, out, controller, actor, Some(target));
    }
}

use super::{actor_pathing, combat_utilities, process_tasks};
use crate::{crt, interface};

// As in actor_mover, read the avoid-array pointer (00559450), the
// space at +12 (0084e3a0) and the position address (006815c0) in place.
struct MovePlan {
    p: Ptr,
    actor: Ptr,
    state: Ptr,
    controller: Ptr,
    avoid: Ptr,
    frame: Ptr,
}
impl MovePlan {
    fn goal(&self, e: &mut Engine) -> (u32, f32) {
        let point = self.frame.byte_add(0x278);
        combat_utilities::copy_point(e, 0x011f_426c, point.addr());
        let kind = self.p.byte_add(0x3c).addr();
        let mut mode = 3;
        let mut radius = 0.;
        match e.mem.i32(kind) {
            0 => {
                if typed_call!(
                    FAMILY,
                    0x0098_1940,
                    operations::combat_plan_contains_action(e, self.controller, 0x18u32)
                ) {
                    mode = 4;
                }
            }
            3 => {
                let pos = e.vcall(self.actor.addr(), 0x1f4, &[]).u32();
                combat_utilities::copy_point(e, pos, point.addr());
                radius = e.mem.f32(0x0103_a1c4);
            }
            _ => {}
        }
        let record = typed_call!(
            interface::FAMILY,
            0x0070_58c0,
            interface::interface_cpp::fn_007058c0(e, self.state.addr())
        );
        if record != 0
            && e.mem.u8(record) == 1
            && !typed_call!(
                forms::FAMILY,
                0x0046_1580,
                forms::methods::tesdatahandler_get_offset(e, self.state, 0x100u32)
            )
            && e.mem.i32(kind) != 8
        {
            let space = e.mem.u32(record + 20);
            if space
                == typed_call!(
                    cell_refs::FAMILY,
                    0x0057_5ca0,
                    cell_refs::components::tes_object_refr_get_space(e, self.actor)
                )
            {
                let location = record + 8;
                combat_utilities::copy_point(e, location, point.addr());
                radius = typed_call!(
                    FAMILY,
                    0x009a_0b00,
                    operations::combat_state_get_location_target_distance(e, self.state)
                );
                let pos = e.vcall(self.actor.addr(), 0x1f4, &[]).u32();
                let delta = self.frame.byte_add(0x80);
                typed_call!(
                    pathing::FAMILY,
                    0x0043_9ef0,
                    pathing::point::subtract(e, point.cast(), delta.cast(), Ptr::new(pos))
                );
                let squared = typed_call!(
                    pathing::FAMILY,
                    0x004a_7290,
                    pathing::point::length_squared(e, delta.cast())
                );
                if (x87_step(f64::from(radius)) * f64::from(radius)).value() < f64::from(squared) {
                    radius = 0.;
                }
            }
        }
        (mode, radius)
    }

    fn avoid_target(&self, e: &mut Engine, target: Ptr) {
        if e.mem.u32(self.avoid.addr()) == 0 {
            let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x18u32));
            let nodes = if block == 0 {
                Ptr::NULL
            } else {
                typed_call!(
                    pathing::FAMILY,
                    0x006e_3850,
                    pathing::requests::avoid_array_derived_new(e, Ptr::new(block))
                )
            };
            set_avoidance(e, self.avoid, nodes);
        }
        let a = process_tasks::component_setting_float(e, 0x011c_f120);
        let b = process_tasks::component_setting_float(e, 0x011c_f4e0);
        let pos = e.vcall(target.addr(), 0x1f4, &[]).u32();
        let node = typed_call!(
            pathing::FAMILY,
            0x0069_15d0,
            pathing::navmesh::avoid_node_base_new(
                e,
                self.frame.byte_add(0x20).cast(),
                Ptr::new(pos),
                b,
                a
            )
        );
        let array = e.mem.u32(self.avoid.addr());
        typed_call!(
            FAMILY,
            0x0090_5450,
            process_tasks::bs_simple_array_pathing_avoid_node_add(e, Ptr::new(array), node.cast())
        );
    }

    fn face_target(&self, e: &mut Engine, target: Ptr) {
        let face = self.frame.byte_add(0x74);
        let path = self.frame.byte_add(0x4c);
        let limit = e.mem.f32(0x0101_2054);
        let dest = self.p.byte_add(0x14).addr();
        let position = dest;
        typed_call!(
            FAMILY,
            0x009a_68b0,
            combat_utilities::facing::compute_face_target_location(
                e,
                face,
                self.actor,
                target,
                Ptr::new(position),
                limit
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_ce10,
            crate::pathing::location::new_at_reference(
                e,
                crate::word_as(path),
                crate::word_as(face),
                crate::word_as(self.actor)
            )
        );
        let radius = typed_call!(FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, self.actor));
        if typed_call!(
            crate::pathing::FAMILY,
            0x006d_ed70,
            crate::pathing::location::is_valid_location(
                e,
                crate::word_as(path),
                crate::word_as(radius)
            )
        ) {
            let position = dest;
            if typed_call!(
                FAMILY,
                0x009a_7940,
                combat_utilities::los::calculate_los(
                    e,
                    self.actor,
                    target,
                    face,
                    Ptr::new(position),
                    0u32,
                    u32::MAX
                )
            ) {
                typed_call!(
                    FAMILY,
                    0x0098_ddd0,
                    super::combat_behavior::combatgroup_initialize(e, self.p.byte_add(0x24), face)
                );
                self.avoid_target(e, target);
            }
        }
        typed_call!(
            forms::FAMILY,
            0x004f_f7e0,
            forms::fields::write_save_game_vtable(e, path)
        );
    }

    fn choose_request(&self, e: &mut Engine, plain: Ptr, covered: Ptr) -> Ptr {
        let kind = e.mem.u32(self.p.byte_add(0x3c).addr());
        let flag = 0x011a_5652u32.wrapping_add(kind.wrapping_mul(8));
        if e.mem.u8(0x011a_5bfc) != 0
            && e.mem.u8(flag) != 0
            && typed_call!(
                FAMILY,
                0x009d_7bd0,
                movement_flag(e, self.state.addr(), 1u32); inline
            )
            && typed_call!(
                FAMILY,
                0x0093_1850,
                super::mobile_object::current_process_type(e, self.actor)
            ) == 0
        {
            typed_call!(
                FAMILY,
                0x0099_d310,
                super::combat_procedures::combat_state_build_covered_move_request(
                    e,
                    self.state,
                    covered.addr()
                )
            );
            typed_call!(
                interface::FAMILY,
                0x0070_5b10,
                interface::interface_cpp_p2::fn_00705b10(e, covered.addr(), kind)
            );
            covered
        } else {
            plain
        }
    }

    fn submit(
        &self,
        e: &mut Engine,
        request: Ptr,
        radius: f32,
        goal_radius: f32,
        mode: u32,
    ) -> bool {
        let negative = radius < 0.;
        let radius = if negative { -radius } else { radius };
        let array = e.mem.u32(self.avoid.addr());
        let current = self.p.byte_add(0x24).addr();
        let space = e.mem.u32(current + 12);
        let location = current;
        typed_call!(
            FAMILY,
            0x008b_38d0,
            actor_pathing::build_request_ov2(
                e,
                self.actor,
                request.addr(),
                location,
                space,
                radius,
                array
            )
        );
        typed_call!(
            pathing::FAMILY,
            0x006e_2980,
            pathing::requests::set_center(
                e,
                request,
                self.frame.byte_add(0x278).addr(),
                goal_radius
            )
        );
        if negative {
            typed_call!(
                FAMILY,
                0x008e_7c50,
                super::fields::pathing_request_write_u8_at_9c(e, request, 0u8)
            );
        }
        let accepted = typed_call!(
            FAMILY,
            0x008b_3630,
            actor_pathing::set_pathfinding_goal(e, self.actor, request.addr())
        );
        if accepted {
            e.mem.set_u32(self.p.byte_add(0x60).addr(), u32::MAX);
            let queued = typed_call!(
                FAMILY,
                0x008b_3820,
                actor_pathing::current_pathing_request(e, self.actor)
            );
            typed_call!(
                scene::FAMILY,
                0x0066_b0d0,
                scene::helpers::pointer_assign(e, self.p.byte_add(0x58), Ptr::new(queued))
            );
            typed_call!(
                FAMILY,
                0x0099_6e20,
                operations::combat_procedure_set_move_mode(e, self.p, mode)
            );
        } else {
            typed_call!(
                FAMILY,
                0x009c_aac0,
                super::lifecycle::combatprocedureactivateobject_initialize_field_c(
                    e,
                    self.p,
                    0x0109_1c80u32
                )
            );
        }
        accepted
    }

    fn run(&self, e: &mut Engine) -> bool {
        let (mode, goal_radius) = self.goal(e);
        let state = self.p.byte_add(0x10).addr();
        let radius = if e.mem.u32(state) == 1 {
            e.mem.f32(self.p.byte_add(0x34).addr())
        } else {
            0.
        };
        let target = Ptr::new(e.mem.u32(self.p.byte_add(0x38).addr()));
        if e.mem.i32(self.p.byte_add(0x3c).addr()) == 1
            && e.mem.u32(state) == 1
            && !target.is_null()
        {
            self.face_target(e, target);
        }
        // Both local request objects are live through submission, including the unused one.
        let plain = self.frame.byte_add(0x8c);
        let covered = self.frame.byte_add(0x15c);
        typed_call!(
            pathing::FAMILY,
            0x006e_2420,
            pathing::requests::request_construct(e, plain)
        );
        typed_call!(
            pathing::FAMILY,
            0x006e_4a50,
            pathing::covered_move::covered_move_new(e, covered.cast())
        );
        let request = self.choose_request(e, plain, covered);
        let result = self.submit(e, request, radius, goal_radius, mode);
        typed_call!(
            pathing::FAMILY,
            0x006e_4bf0,
            pathing::covered_move::covered_move_dtor(e, covered.cast())
        );
        typed_call!(
            pathing::FAMILY,
            0x006e_2620,
            pathing::requests::request_dtor(e, plain)
        );
        result
    }
}

// Typed from 009d7d00
pub fn request_path(e: &mut Engine, p: Ptr, avoid: Ptr) -> bool {
    e.with_stack(0x290, |e, frame| {
        let actor = Ptr::new(typed_call!(
            FAMILY,
            0x0099_6de0,
            operations::combat_procedure_get_attacker(e, p)
        ));
        typed_call!(
            FAMILY,
            0x0099_6e00,
            operations::combat_procedure_get_target(e, p)
        );
        let controller = Ptr::new(e.mem.u32(p.byte_add(4).addr()));
        let state = typed_call!(
            cell_refs::FAMILY,
            0x0058_6150,
            cell_refs::records::get_tes_world_space_p_music_type(e, controller)
        );
        MovePlan {
            p,
            actor,
            controller,
            state,
            avoid,
            frame,
        }
        .run(e)
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009d_7bd0,movement_flag(u32,u32)->bool),
        entry!(0x009d_7d00,request_path(Ptr,Ptr)->bool),
        entry!(0x009d_82e0, build_avoidance(Ptr, Ptr)),
        entry!(0x009d_8520, display_move(Ptr, u32, u32, u32)),
    ]
}

fn coordinates(e: &Engine, at: u32) -> [f64; 3] {
    [0, 4, 8].map(|off| f64::from(e.mem.f32(at + off)))
}

// Typed from 009d8520
pub fn display_move(e: &mut Engine, p: Ptr, printer: u32, x: u32, y: u32) {
    use engine_core::args;
    let line = |e: &mut Engine, text: u32| {
        e.vcall(printer, 0x14, &args![x, y, text]);
    };
    let timer = |e: &mut Engine, text: u32, off: u32| {
        let at = p.byte_add(off);
        let duration = typed_call!(
            pathing::FAMILY,
            0x006b_9130,
            pathing::search::second_float(e, at.cast())
        );
        let elapsed = super::combat_procedures::component_time_stamp_age(e, at);
        e.vcall(
            printer,
            0x14,
            &args![x, y, text, f64::from(elapsed), duration],
        );
    };
    match e.mem.u32(p.addr() + 0x10) {
        0 => line(e, TEXT_INITIALIZING),
        1 => line(e, TEXT_MOVING),
        2 => {
            line(e, TEXT_MOVING_USING_COVER);
            timer(e, TEXT_CHECK_COVER_TIMER, 0x6c);
        }
        3 => {
            line(e, TEXT_HIDING_BEHIND_COVER);
            timer(e, TEXT_HIDING_TIMER, 0x40);
            timer(e, TEXT_CHECK_COVER_TIMER, 0x6c);
        }
        _ => {}
    }
    let dest = typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, p.addr() + 0x14)
    );
    let [dx, dy, dz] = coordinates(e, dest);
    let space = typed_call!(
        leaf::FAMILY,
        0x0084_e3a0,
        leaf::word_at_c(e, p.addr() + 0x14)
    );
    let different_space = space != 0 && {
        let controller = Ptr::new(e.mem.u32(p.addr() + 4));
        let actor = typed_call!(
            FAMILY,
            0x0097_ae90,
            super::fields::combatactions_read_u32_at_bc(e, controller)
        );
        space
            != typed_call!(
                cell_refs::FAMILY,
                0x0057_5ca0,
                cell_refs::components::tes_object_refr_get_space(e, Ptr::new(actor))
            )
    };
    if different_space {
        let name = e.vcall(space, 0x130, &[]).u32();
        e.vcall(
            printer,
            0x14,
            &args![x, y, TEXT_DESTINATION_WITH_SPACE, name, dx, dy, dz],
        );
    } else {
        e.vcall(printer, 0x14, &args![x, y, TEXT_DESTINATION, dx, dy, dz]);
    }
    let target = e.mem.u32(p.addr() + 0x38);
    if target != 0 {
        let pos = e.vcall(target, 0x1f4, &[]).u32();
        let [tx, ty, tz] = coordinates(e, pos);
        let name = if e.call(0x0047_4cb0, &args![target]).u32() != 0 {
            e.vcall(target, 0x130, &[]).u32()
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(target))
            )
        };
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
        e.vcall(
            printer,
            0x14,
            &args![x, y, TEXT_TARGET, name, id, tx, ty, tz],
        );
    }
    if typed_call!(
        FAMILY,
        0x0097_fa50,
        super::process_actions::combatcontroller_get_step(e, p.byte_add(0x74))
    ) {
        timer(e, TEXT_CHECK_DESTINATION_TIMER, 0x74);
    }
}
const TEXT_INITIALIZING: u32 = 0x0109_0b68;
const TEXT_MOVING: u32 = 0x0109_1d5c;
const TEXT_MOVING_USING_COVER: u32 = 0x0109_1d48;
const TEXT_CHECK_COVER_TIMER: u32 = 0x0109_1d28;
const TEXT_HIDING_BEHIND_COVER: u32 = 0x0109_1d14;
const TEXT_HIDING_TIMER: u32 = 0x0109_1b30;
const TEXT_DESTINATION_WITH_SPACE: u32 = 0x0109_1cf0;
const TEXT_DESTINATION: u32 = 0x0109_1ccc;
const TEXT_TARGET: u32 = 0x0109_090c;
const TEXT_CHECK_DESTINATION_TIMER: u32 = 0x0109_1ca4;
