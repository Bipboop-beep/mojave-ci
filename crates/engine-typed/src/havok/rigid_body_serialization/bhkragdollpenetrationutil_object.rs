use super::BhkRagdollPenetrationUtil;
use super::ConstrainedSystem;
use engine_core::prelude::*;
const BUDGET_SECONDS: u32 = 0x0126_82b4;

const GET_TIMER: u32 = 0x00aa_4d80;

const MILLISECONDS: u32 = 0x0101_7b70;

const RESET_DETECTION: u32 = 0x00d1_fa20;

const TICK_SCALE: u32 = 0x011a_c39c;

fn system_at(
    e: &Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
    index: u32,
) -> Ptr<ConstrainedSystem> {
    let data = e
        .get(this, BhkRagdollPenetrationUtil::pActiveSystems)
        .addr();
    Ptr::new(e.mem.u32(data + 4 * index))
}

// Typed from 00ca0cd0
pub fn restarting_detection_marks_every_system_and_resets_the_timer(
    e: &mut Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
) {
    let mut index = 0;
    while index < e.get(this, BhkRagdollPenetrationUtil::iActiveSystemsSize) {
        let system = system_at(e, this, index);
        e.set(system, ConstrainedSystem::bPenetrating, true);
        let system = system_at(e, this, index);
        let detector = e.get(system, ConstrainedSystem::pDetectionUtil);
        e.call(RESET_DETECTION, &args![detector]);
        index += 1;
    }
    let budget = e.global::<f32>(BUDGET_SECONDS);
    let milliseconds = e.global::<f64>(MILLISECONDS);
    let budget = crate::native::to_float(f64::from(x87_quiet(budget)) * milliseconds);
    let now = e.call(GET_TIMER, &args![]).u64();
    e.set(this, BhkRagdollPenetrationUtil::timerStart, now);
    let scale = e.global::<f32>(TICK_SCALE);
    let ticks = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62f6,
        crate::crt::math::ftol2_x87(e, f64::from(scale) * f64::from(budget))
    );
    e.set(this, BhkRagdollPenetrationUtil::timerLimit, ticks);
}

// Typed from 00ca0e60
pub fn copying_an_array_resizes_the_target_and_copies_the_words(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
) {
    let source = this.addr();
    let target = target.addr();
    let count = e.mem.u32(source + 8);
    if count == 0 {
        let buffer = e.mem.u32(target + 4);
        if buffer != 0 {
            e.vcall(target, 8, &args![buffer]);
            e.mem.set_u32(target + 4, 0);
            e.mem.set_u32(target + 0xc, 0);
            e.mem.set_u32(target + 8, 0);
        }
    } else {
        let capacity = e.mem.u32(target + 0xc);
        if count > capacity {
            if capacity == 0 {
                let data = e.vcall(target, 4, &args![count]).u32();
                e.mem.set_u32(target + 4, data);
            } else {
                let size = e.mem.u32(target + 8);
                engine_core::typed_call!(
                    crate::scene_node::FAMILY,
                    0x00cb_9ce0,
                    crate::scene_node::lists::grow(
                        e,
                        crate::word_as(target),
                        crate::word_as(count),
                        crate::word_as(size)
                    )
                );
            }
            e.mem.set_u32(target + 0xc, count);
            e.mem.set_u32(target + 8, count);
        } else if count >= e.mem.u32(target + 8) {
            e.mem.set_u32(target + 8, count);
        } else {
            e.mem.set_u32(target + 8, count);
            if count <= capacity >> 2 {
                engine_core::typed_call!(
                    crate::scene_node::FAMILY,
                    0x00cb_9ce0,
                    crate::scene_node::lists::grow(
                        e,
                        crate::word_as(target),
                        crate::word_as(count),
                        crate::word_as(count)
                    )
                );
                e.mem.set_u32(target + 0xc, count);
            }
        }
    }
    let mut index = 0;
    while index < e.mem.u32(source + 8) {
        let item = e.mem.u32(e.mem.u32(source + 4) + 4 * index);
        let destination = e.mem.u32(target + 4);
        e.mem.set_u32(destination + 4 * index, item);
        index += 1;
    }
}
