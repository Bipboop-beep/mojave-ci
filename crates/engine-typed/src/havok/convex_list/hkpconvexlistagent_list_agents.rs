use crate::havok::sdk::monitor_record;
use crate::havok::sdk::monitor_start_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
const LABEL_END: u32 = 0x0107_6f38;

const LABEL_GSK_STEP: u32 = 0x010c_eca0;

const LABEL_PROCESS: u32 = 0x010c_eb84;

const LABEL_PROCESS_DETAIL: u32 = 0x010c_eb7c;

const LABEL_STREAM: u32 = 0x010c_eb70;

const PREDICTIVE_FRAME_VTABLE: u32 = 0x010c_eb44;

fn gsk_mode(e: &Engine, this: u32) -> bool {
    e.mem.u8(this + 0x84) != 0
}

// Typed from 00d33f40
pub fn hkp_convex_list_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    info: Ptr,
    result: Ptr,
) {
    let (this, a, b, info, result) = (
        this.addr(),
        body_a.addr(),
        body_b.addr(),
        info.addr(),
        result.addr(),
    );
    monitor_start_record(e, LABEL_PROCESS, LABEL_PROCESS_DETAIL);
    // The exe's frame is 0x1194 bytes; `f` is its lowest address.
    e.with_stack(0x1200, |e, frame| {
        let f = frame.addr();
        let transform_a = e.mem.u32(a + 8);
        let transform_b = e.mem.u32(b + 8);
        let collidable_b = e.mem.u32(b);
        let scale_bits = x87_quiet_bits(e.mem.u32(info + 0x58));
        let scale = x87_load32(scale_bits);
        let scaled_a_bits = x87_store32(x87_mul(
            x87_load32(e.mem.u32(transform_a + 0x5c)),
            scale,
        ));
        let scaled_b_bits = x87_store32(x87_mul(
            scale,
            x87_m32(e.mem.u32(transform_b + 0x5c)),
        ));
        let scaled_a = f32::from_bits(scaled_a_bits);
        let scaled_b = f32::from_bits(scaled_b_bits);
        let mut relative = [0.0f32; 4];
        for (lane, slot) in relative.iter_mut().take(3).enumerate() {
            let offset = 4 * u32::try_from(lane).expect("index fits in a game word");
            let toward_b =
                e.mem.f32(transform_b + 0x50 + offset) - e.mem.f32(transform_b + 0x40 + offset);
            let toward_a =
                e.mem.f32(transform_a + 0x40 + offset) - e.mem.f32(transform_a + 0x50 + offset);
            *slot = toward_b * scaled_b + toward_a * scaled_a;
        }
        let damping_a = x87_mul(
            x87_mul(
                x87_load32(e.mem.u32(transform_a + 0x9c)),
                x87_m32(scaled_a_bits),
            ),
            x87_m32(e.mem.u32(transform_a + 0xa0)),
        );
        let damping_b = x87_mul(
            x87_mul(
                x87_load32(e.mem.u32(transform_b + 0x9c)),
                x87_m32(scaled_b_bits),
            ),
            x87_m32(e.mem.u32(transform_b + 0xa0)),
        );
        relative[3] = f32::from_bits(x87_store32(x87_add(damping_a, damping_b)));
        typed_call!(FAMILY,0x00d3_3670, crate::havok::constraint_context::initialize_2(e, Ptr::new(f + 0x114), Ptr::new(result)));

        let mut step = if gsk_mode(e, this) {
            ProcessStep::Distance
        } else {
            ProcessStep::Head
        };
        loop {
            match step {
                ProcessStep::Head => {
                    monitor_record(e, LABEL_STREAM);
                    let countdown = e.mem.u16(this + 0x86);
                    e.mem.set_u16(this + 0x86, countdown.wrapping_sub(1));
                    if (countdown as i16) >= 0 {
                        step = ProcessStep::Machine;
                        continue;
                    }
                    e.mem.set_u16(this + 0x86, 0x19);
                    let transform_a = e.mem.u32(a + 8);
                    let transform_b = e.mem.u32(b + 8);
                    typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(f + 0xd4), Ptr::new(transform_a), Ptr::new(transform_b)));
                    let collidable_a = e.mem.u32(a);
                    e.mem.set_u32(f + 0x24, collidable_a);
                    e.mem.set_u32(f + 0x1c, f + 0xd4);
                    let collidable_now = e.mem.u32(b);
                    e.mem.set_u32(f + 0x28, collidable_now);
                    let reach = x87_quiet_bits(e.mem.u32(info + 8));
                    e.mem.set_u32(f + 0x2c, reach);
                    e.mem.set_u32(f + 0x20, transform_a);
                    let found = typed_call!(FAMILY,0x00da_bca0, crate::havok::gsk::closest_point(e, Ptr::new(f + 0x1c), Ptr::new(this + 0xc), Ptr::new(this + 0x20), Ptr::new(f + 0xc4)));
                    if found == 0 {
                        let distance = x87_quiet(e.mem.f32(this + 0x2c));
                        e.mem.set_f32(this + 0x3c, -distance);
                        step = ProcessStep::Machine;
                        continue;
                    }
                    let key = e.mem.u32(result + 4);
                    typed_call!(FAMILY,0x00d3_3850, crate::havok::lifecycle::hkpconvexlistagent_update_machine_clear_and_destroy(e, Ptr::new(this), key));
                    let owner = e.mem.u32(this + 8);
                    typed_call!(FAMILY,0x00d3_3600, crate::havok::constraint_context::update_copy_bytes(e, Ptr::new(f + 0x114), a, b, Ptr::new(result), Ptr::new(owner)));
                    step = ProcessStep::Distance;
                }
                ProcessStep::Distance => {
                    let reach = e.mem.f32(info + 8);
                    let distance_bits = e.mem.u32(this + 0x2c);
                    let distance = f32::from_bits(distance_bits);
                    if reach < distance {
                        let normal = [0u32, 1, 2, 3].map(|lane| e.mem.f32(this + 0x20 + 4 * lane));
                        let product = [0usize, 1, 2].map(|lane| normal[lane] * relative[lane]);
                        let projection = (product[2] + relative[3]) + (product[1] + product[0]);
                        let remaining = f32::from_bits(x87_store32(x87_sub(
                            x87_load32(distance_bits),
                            x87_m32(projection.to_bits()),
                        )));
                        e.mem.set_f32(this + 0x2c, remaining);
                        if e.mem.f32(info + 8) < e.mem.f32(this + 0x2c) {
                            if e.mem.u8(this + 0x32) != 0 {
                                let owner = e.mem.u32(this + 8);
                                let key = e.mem.u32(result + 4);
                                engine_core::typed_call!(crate::havok::FAMILY, 0x00da_d640, crate::havok::gsk_contacts::hkpgskmanifoldutil_manifold::hkgsk_manifold_cleanup(e,crate::word_as(Ptr::<()>::new(this + 0x30)),crate::word_as(Ptr::<()>::new(owner)),crate::word_as(key)));
                            }
                            step = ProcessStep::End;
                            continue;
                        }
                    }
                    step = ProcessStep::Gsk;
                }
                ProcessStep::Gsk => {
                    monitor_record(e, LABEL_GSK_STEP);
                    let saved_owner = e.mem.u32(this + 8);
                    e.mem.set_u16(f + 0x22, 1);
                    e.mem.set_u32(f + 0x28, saved_owner);
                    e.mem.set_u32(f + 0x24, 2);
                    e.mem.set_u32(f + 0x1c, PREDICTIVE_FRAME_VTABLE);
                    e.mem.set_u8(f + 0x2c, 0);
                    e.mem.set_u32(this + 8, f + 0x1c);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_2020, crate::havok::path_and_plane_constraints::hkppredgskfagent_predictive_contacts::pred_gskf_agent_process_collision(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(Ptr::<()>::new(a)),crate::word_as(Ptr::<()>::new(b)),crate::word_as(Ptr::<()>::new(info)),crate::word_as(Ptr::<()>::new(result))));
                    let restored = e.mem.u32(f + 0x28);
                    let predicted = e.mem.u8(f + 0x2c);
                    e.mem.set_u32(this + 8, restored);
                    if predicted == 0 {
                        if e.mem.u8(this + 0x32) == 0 || e.mem.u8(this + 0x85) != 0 {
                            step = ProcessStep::End;
                            continue;
                        }
                        let mut root_b = b;
                        while e.mem.u32(root_b + 0xc) != 0 {
                            root_b = e.mem.u32(root_b + 0xc);
                        }
                        let value_b = x87_quiet(e.mem.f32(root_b + 0x4c));
                        let mut root_a = a;
                        while e.mem.u32(root_a + 0xc) != 0 {
                            root_a = e.mem.u32(root_a + 0xc);
                        }
                        let value_a = x87_quiet(e.mem.f32(root_a + 0x4c));
                        let smaller = if value_b > value_a { value_a } else { value_b };
                        let twice = f32::from_bits(x87_store32(x87_add(
                            x87_load32(smaller.to_bits()),
                            x87_load32(smaller.to_bits()),
                        )));
                        let distance = e.mem.f32(this + 0x2c);
                        if (-twice).partial_cmp(&distance) != Some(Ordering::Greater) {
                            step = ProcessStep::End;
                            continue;
                        }
                    }
                    typed_call!(FAMILY,0x00d3_3600, crate::havok::constraint_context::update_copy_bytes(e, Ptr::new(f + 0x114), a, b, Ptr::new(result), Ptr::new(restored)));
                    let key = e.mem.u32(result + 4);
                    typed_call!(FAMILY,0x00d3_3ef0, crate::havok::convex_list::hkpconvexlistagent_agent::re_entering_multi_contact_mode_resets_the_machine(e, Ptr::new(this), key));
                    step = ProcessStep::Head;
                }
                ProcessStep::Machine => {
                    let squares = [0usize, 1, 2].map(|lane| relative[lane] * relative[lane]);
                    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
                    let travelled = x87_quiet(e.mem.f32(this + 0x3c));
                    e.mem.set_u32(f + 0x4c, 0);
                    let reduced = f32::from_bits(x87_store32(x87_sub(
                        x87_load32(travelled.to_bits()),
                        x87_m32(length.to_bits()),
                    )));
                    e.mem.set_f32(this + 0x3c, reduced);
                    let owner = e.mem.u32(this + 8);
                    e.mem.set_u32(f + 0x54, owner);
                    e.mem.set_u32(f + 0x44, a);
                    e.mem.set_u32(f + 0x48, b);
                    e.mem.set_u32(f + 0x50, info);
                    for (lane, value) in relative.iter().enumerate() {
                        e.mem.set_f32(f + 0xb4 + 4 * u32::try_from(lane).expect("index fits in a game word"), *value);
                    }
                    let transform_a = e.mem.u32(a + 8);
                    let transform_b = e.mem.u32(b + 8);
                    typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(f + 0x64), Ptr::new(transform_a), Ptr::new(transform_b)));
                    let count = e.mem.i32(collidable_b + 0x48);
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    let indices = e.mem.u32(router);
                    let reserved =
                        ((count as u32).wrapping_mul(4).wrapping_add(0x83)) & 0xffff_ff80;
                    e.mem.set_u32(router, reserved.wrapping_add(indices));
                    for index in 0..count.max(0) {
                        e.mem
                            .set_u32(indices.wrapping_add(4 * index as u32), index as u32);
                    }
                    e.mem.set_u32(
                        indices.wrapping_add((count as u32).wrapping_mul(4)),
                        0xffff_ffff,
                    );
                    typed_call!(FAMILY,0x00da_4aa0, crate::havok::packfile_agents::hkpagent1nmachineprocess_agent_tracks::hk_agent1n_machine_process(e, Ptr::new(this + 0x30), Ptr::new(f + 0x44), Ptr::new(collidable_b + 0x14), Ptr::new(indices), Ptr::new(result)));
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    e.mem.set_u32(router, indices);
                    step = ProcessStep::End;
                }
                ProcessStep::End => break,
            }
        }
    });
    e.mem.set_u8(this + 0x85, 1);
    monitor_record(e, LABEL_END);
}

#[derive(Clone, Copy)]
enum ProcessStep {
    /// The countdown and the GSK closest-point query (`00d3403f`).
    Head,
    /// The distance test (`00d34124`).
    Distance,
    /// The predictive GSK step (`00d34180`).
    Gsk,
    /// The 1-n machine pass (`00d342df`).
    Machine,
    /// The closing flag and timer record (`00d343a4`).
    End,
}
