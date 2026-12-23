use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::collision_builders::hkpbvagent_agent::profile_start_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_GSK: u32 = 0x010c_eca0;

const LABEL_GSK_AGENT: u32 = 0x010d_525c;

const LABEL_TIM: u32 = 0x010c_eb7c;

const LABEL_END: u32 = 0x0107_6f38;

// Typed from 00dacd50
pub fn hkp_gskf_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    let me = this.addr();
    profile_start_record(e, LABEL_GSK_AGENT, LABEL_TIM);
    let mut run_query = true;
    if e.mem.f32(me + 0x18) != e.mem.f32(input + 0x50)
        && e.mem.f32(input + 8) < e.mem.f32(me + 0x2c)
    {
        let motion_a = e.mem.u32(body_a + 8);
        let motion_b = e.mem.u32(body_b + 8);
        let step = x87_load32(e.mem.u32(input + 0x58));
        let weight_a_bits = x87_store32(x87_mul(step, x87_load32(e.mem.u32(motion_a + 0x5c))));
        let weight_b_bits = x87_store32(x87_mul(step, x87_m32(e.mem.u32(motion_b + 0x5c))));
        let weight_a = f32::from_bits(weight_a_bits);
        let weight_b = f32::from_bits(weight_b_bits);
        let mut moved = [0.0f32; 3];
        for (lane, value) in moved.iter_mut().enumerate() {
            let offset = 4 * u32::try_from(lane).expect("index fits in a game word");
            let a = (e.mem.f32(motion_a + 0x40 + offset) - e.mem.f32(motion_a + 0x50 + offset))
                * weight_a;
            let b = (e.mem.f32(motion_b + 0x50 + offset) - e.mem.f32(motion_b + 0x40 + offset))
                * weight_b;
            *value = a + b;
        }
        let angular_a = x87_mul(
            x87_mul(
                x87_load32(e.mem.u32(motion_a + 0x9c)),
                x87_m32(weight_a_bits),
            ),
            x87_m32(e.mem.u32(motion_a + 0xa0)),
        );
        let angular_b = x87_mul(
            x87_mul(
                x87_load32(e.mem.u32(motion_b + 0x9c)),
                x87_m32(weight_b_bits),
            ),
            x87_m32(e.mem.u32(motion_b + 0xa0)),
        );
        let angular = f32::from_bits(x87_store32(x87_add(angular_a, angular_b)));
        let along: [f32; 3] = std::array::from_fn(|lane| {
            e.mem
                .f32(me + 0x20 + 4 * u32::try_from(lane).expect("index fits in a game word"))
                * moved[lane]
        });
        let closed = (along[2] + angular) + (along[1] + along[0]);
        let remaining = f32::from_bits(x87_store32(x87_sub(
            x87_load32(e.mem.u32(me + 0x2c)),
            x87_m32(closed.to_bits()),
        )));
        e.mem.set_f32(me + 0x2c, remaining);
        if e.mem.f32(input + 8) < e.mem.f32(me + 0x2c) {
            run_query = false;
        }
    }
    if run_query {
        profile_record(e, LABEL_GSK);
        let time = x87_quiet_bits(e.mem.u32(input + 0x54));
        e.mem.set_u32(me + 0x18, time);
        typed_call!(
            FAMILY,
            0x00da_ccd0,
            crate::havok::data_containers::hkp_gskf_agent_process_collision_no_tim(
                e, this, body_a, body_b, input, output
            )
        );
    }
    profile_record(e, LABEL_END);
}

// Typed from 00dae340
pub fn hkp_gskf_agent_remove_point(e: &mut Engine, manifold: Ptr, index: u32) {
    let m = manifold.addr();
    let count = u32::from(e.mem.u8(m + 2));
    let last = count.wrapping_sub(1);
    e.mem.set_u8(m + 2, last.to_le_bytes()[0]);
    let tail = m.wrapping_add(last.wrapping_mul(8)).wrapping_add(4);
    let first_word = e.mem.u32(tail);
    let slot = m.wrapping_add(index.wrapping_mul(8));
    e.mem.set_u32(slot.wrapping_add(4), first_word);
    let second_word = e.mem.u32(tail.wrapping_add(4));
    e.mem.set_u32(slot.wrapping_add(8), second_word);
    let following = (i32::from(e.mem.u8(m + 1)) + i32::from(e.mem.u8(m)) - 1) >> 1;
    let source = m.wrapping_add(count.wrapping_mul(8)).wrapping_add(4);
    for word in 0..(following + 1).max(0) as u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(tail.wrapping_add(4 * word), value);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_e220, crate::havok::gsk_contacts::hkpgskmanifoldutil_contact_features::hkgsk_manifold_remove_point(e,crate::word_as(manifold)));
}
