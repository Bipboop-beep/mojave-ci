use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn build_cast_collectors(
    e: &mut Engine,
    frame: u32,
    input: u32,
    cast_collector: u32,
    start_collector: u32,
) -> u32 {
    let far = far_distance_bits(e);
    e.mem.set_u32(frame + 0xc, far);
    let copy = e.mem.bytes(input, 0x70);
    e.mem.write(frame + 0x68, &copy);
    for lane in 0..4u32 {
        let word = e.mem.u32(input + 0x50 + 4 * lane);
        e.mem.set_u32(frame + 0x18 + 4 * lane, word);
    }
    e.mem.set_u32(frame + 0x28, cast_collector);
    for lane in 0..4u32 {
        let word = e.mem.u32(input + 0x50 + 4 * lane);
        let mask = e.mem.u32(SIGN_MASK + 4 * lane);
        e.mem.set_u32(frame + 0xb8 + 4 * lane, word ^ mask);
    }
    e.mem.set_u32(frame + 8, CAST_COLLECTOR_VTABLE);
    if start_collector == 0 {
        return 0;
    }
    e.mem.set_u32(frame + 0x38, CAST_COLLECTOR_VTABLE);
    e.mem.set_u32(frame + 0x3c, far);
    for lane in 0..4u32 {
        let word = e.mem.u32(input + 0x50 + 4 * lane);
        e.mem.set_u32(frame + 0x48 + 4 * lane, word);
    }
    e.mem.set_u32(frame + 0x58, start_collector);
    frame + 0x38
}

const CAST_COLLECTOR_VTABLE: u32 = 0x010c_e80c;

const SIGN_MASK: u32 = 0x010c_44d0;

fn far_distance_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(FAR_DISTANCE))
}

const FAR_DISTANCE: u32 = 0x0104_da48;

// Typed from 00d349b0
pub fn cast_stubs_build_the_negated_copy_and_the_collectors_1(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    e.with_stack(0xd8, |e, frame| {
        let frame = frame.addr();
        let start = build_cast_collectors(e, frame, input.addr(), cast_collector, start_collector);
        typed_call!(FAMILY,0x00d3_3ca0, crate::havok::convex_list::hkpconvexlistagent_link::convex_cast_forwards_only_when_the_collector_flag_is_set(e, second, first, Ptr::<()>::new(frame + 0x68), frame + 8, start));
    });
}

// Typed from 00d34b40
pub fn hkp_symmetric_agent_convex_list_linear_cast(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    e.with_stack(0xd8, |e, frame| {
        let frame = frame.addr();
        let start = build_cast_collectors(e, frame, input.addr(), cast_collector, start_collector);
        typed_call!(
            FAMILY,
            0x00d3_3da0,
            crate::havok::operations::hkp_convex_list_agent_linear_cast(
                e,
                this.addr(),
                second,
                first,
                Ptr::<()>::new(frame + 0x68),
                frame + 8,
                start
            )
        );
    });
}
