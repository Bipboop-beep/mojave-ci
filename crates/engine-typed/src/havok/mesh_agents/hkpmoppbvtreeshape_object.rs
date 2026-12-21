use super::HkpMoppBvTreeShape;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn clamped_box(e: &Engine, this: Ptr<HkpMoppBvTreeShape>, aabb: Ptr) -> (Vec4, Vec4) {
    let info = load_vec(e, this.addr() + 0x20);
    let step = f32::from_bits(x87_store32(x87_div(
        e.mem.f64(QUERY_RANGE),
        x87_load32(e.mem.u32(this.addr() + 0x2c)),
    )));
    let min = load_vec(e, aabb.addr());
    let max = load_vec(e, aabb.addr() + 0x10);
    let lo = std::array::from_fn(|i| if info[i] > min[i] { info[i] } else { min[i] });
    let hi = std::array::from_fn(|i| {
        let high = step + info[i];
        if high < max[i] {
            high
        } else {
            max[i]
        }
    });
    (lo, hi)
}

pub(in crate::havok) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}

const QUERY_RANGE: u32 = 0x0109_1c00;

type Vec4 = [f32; 4];

const LABEL_END: u32 = 0x010c_41f8;

const LABEL_MOPP: u32 = 0x010d_0de4;

fn build_code_blob(e: &mut Engine, this: Ptr<HkpMoppBvTreeShape>, blob: u32) {
    let info = e.mem.bytes(this.addr() + 0x20, 16);
    e.mem.write(blob + 0x10, &info);
    let data = e.get(this, HkpMoppBvTreeShape::m_moppData);
    let size = e.get(this, HkpMoppBvTreeShape::m_moppDataSize);
    e.mem.set_u32(blob + 0x20, data);
    e.mem.set_u32(blob + 0x24, size);
    e.mem.set_u32(blob + 0x28, size);
    e.mem.set_u8(blob + 0x2c, 2);
}

fn child_container(child: Ptr) -> u32 {
    if child.addr() == 0 {
        0
    } else {
        child.addr().wrapping_add(0x10)
    }
}

const LABEL_BUNDLE_MOPP: u32 = 0x010d_0df0;

const RAY_LANE_MASKS: u32 = 0x010c_92e0;

// Typed from 00d54380
pub fn query_aabb(e: &mut Engine, this: Ptr<HkpMoppBvTreeShape>, aabb: Ptr, output: u32) {
    let (lo, hi) = clamped_box(e, this, aabb);
    let code = e.get(this, HkpMoppBvTreeShape::m_code);
    e.with_stack(0x60, |e, block| {
        let block = block.addr();
        store_vec(e, block, lo);
        store_vec(e, block + 0x10, hi);
        let machine = block + 0x20;
        typed_call!(
            FAMILY,
            0x00dd_1da0,
            crate::havok::mopp::obb_query_aabb(
                e,
                Ptr::new(machine),
                code,
                Ptr::new(block),
                Ptr::new(output)
            )
        );
    });
}

// Typed from 00d54520
pub fn cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpMoppBvTreeShape>,
    result: Ptr,
    input: u32,
    output: Ptr,
) -> Ptr {
    profile_record(e, LABEL_MOPP);
    let depth = e.mem.u32(output.addr() + 0x40);
    e.mem.set_u32(output.addr() + 0x40, depth.wrapping_add(1));
    let child = e.get(this, HkpMoppBvTreeShape::m_childShape);
    e.with_stack(0xc0, |e, frame| {
        let frame = frame.addr();
        let blob = frame + 0x10;
        build_code_blob(e, this, blob);
        let machine = frame + 0x50;
        e.mem.set_u32(frame + 0x90, 0);
        e.mem.set_u32(frame + 0x94, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_2df0, crate::havok::mopp_compilation::hkpmopplongrayvirtualmachine_sdk::long_ray_query_fills_the_machine_and_reports_the_hit(e,crate::word_as(Ptr::<()>::new(machine)),crate::word_as(result),crate::word_as(child_container(child)),crate::word_as(Ptr::<()>::new(blob)),crate::word_as(Ptr::<()>::new(input)),crate::word_as(output.addr())); registers Ptr::<()>::new(machine),
                result,
                child_container(child),
                Ptr::<()>::new(blob),
                Ptr::<()>::new(input),
                output.addr())
        .ptr::<()>();
    });
    let depth = e.mem.u32(output.addr() + 0x40).wrapping_sub(1);
    e.mem.set_u32(output.addr() + 0x40, depth);
    if e.mem.u8(result.addr()) != 0 {
        e.mem
            .set_u32(output.addr() + 0x20 + depth.wrapping_mul(4), 0);
    }
    profile_record(e, LABEL_END);
    result
}

// Typed from 00d54610
pub fn cast_ray_bundle_impl(
    e: &mut Engine,
    this: Ptr<HkpMoppBvTreeShape>,
    result: Ptr,
    input: u32,
    output: Ptr,
    extra: u32,
) -> Ptr {
    profile_record(e, LABEL_BUNDLE_MOPP);
    for lane in 0..4 {
        let depth_field = output.addr() + 0x40 + 0x50 * lane;
        let depth = e.mem.u32(depth_field);
        e.mem.set_u32(depth_field, depth.wrapping_add(1));
    }
    let child = e.get(this, HkpMoppBvTreeShape::m_childShape);
    e.with_stack(0x130, |e, frame| {
        let frame = frame.addr();
        let blob = frame + 0x10;
        build_code_blob(e, this, blob);
        let machine = frame + 0x50;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dd_4870,
            crate::havok::mopp_compilation::hkpmoppraybundlevirtualmachine_sweep::query_ray_bundle(
                e,
                crate::word_as(machine),
                crate::word_as(result),
                crate::word_as(child_container(child)),
                crate::word_as(blob),
                crate::word_as(input),
                crate::word_as(output),
                crate::word_as(extra)
            )
        );
    });
    for lane in 0..4 {
        let depth_field = output.addr() + 0x40 + 0x50 * lane;
        let depth = e.mem.u32(depth_field).wrapping_sub(1);
        e.mem.set_u32(depth_field, depth);
        let signs = (0..4).fold(0u32, |mask, i| {
            mask | ((e.mem.u32(result.addr() + 4 * i) >> 31) << i)
        });
        if e.mem.u32(RAY_LANE_MASKS + 4 * lane) & signs != 0 {
            let slot = depth_field
                .wrapping_add(depth.wrapping_mul(4))
                .wrapping_sub(0x20);
            e.mem.set_u32(slot, 0);
        }
    }
    profile_record(e, LABEL_END);
    result
}
