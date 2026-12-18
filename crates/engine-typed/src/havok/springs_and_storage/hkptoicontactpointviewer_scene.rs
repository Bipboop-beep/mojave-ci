use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::ragdoll::inverse_length;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARROW_HEAD_MINUS: u32 = 0x010c_69c0;

const ARROW_HEAD_PLUS: u32 = 0x010c_69c4;

const ARROW_HEAD_START: u32 = 0x0101_9de0;

const ARROW_MINIMUM: u32 = 0x0104_da4c;

const LABEL_DISPLAY_ARROW: u32 = 0x010d_1f18;

const ONES_VECTOR: u32 = 0x010e_c7f0;

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

type Vec4 = [f32; 4];

const PROFILE_END: u32 = 0x010c_41f8;

// Typed from 00d68310
pub fn hkp_toi_contact_point_viewer_init(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    let mut index = 0i32;
    let mut world = e.mem.u32(object + 0x1c);
    while world != 0 && index < e.mem.u32(world + 0x70) as i32 {
        let items = e.mem.u32(world + 0x6c);
        let item = e
            .mem
            .u32(items.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(object + 0x18, 4, &args![item]);
        world = e.mem.u32(object + 0x1c);
        index = index.wrapping_add(1);
    }
}

// Typed from 00d68350
pub fn the_destructor_removes_each_item_and_runs_the_base_destructor(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, 0x010d_1f0c);
    e.mem.set_u32(object + 8, 0x010d_1eec);
    e.mem.set_u32(object + 0x20, 0x010d_1edc);
    e.mem.set_u32(object + 0x28, 0x010d_1ebc);
    let mut index = 0i32;
    if e.mem.u32(object + 0x24) != 0 {
        loop {
            let world = e.mem.u32(object + 0x24);
            if index >= e.mem.u32(world + 0x70) as i32 {
                break;
            }
            let items = e.mem.u32(world + 0x6c);
            let item = e
                .mem
                .u32(items.wrapping_add((index as u32).wrapping_mul(4)));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d6_82a0,
                crate::havok::methods::hkptoicontactpointviewer_query_step_2(
                    e,
                    crate::word_as(object + 0x20),
                    crate::word_as(item)
                )
            );
            index = index.wrapping_add(1);
            if e.mem.u32(object + 0x24) == 0 {
                break;
            }
        }
    }
    e.mem.set_u32(object + 0x28, 0x0104_dd7c);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::methods::hkpworldviewerbase_destruct(e, this)
    );
}

// Typed from 00d683b0
pub fn hk_toi_contact_point_viewer_display_arrow(
    e: &mut Engine,
    handler: Ptr,
    direction: Ptr,
    start: Ptr,
    color: u32,
    id: u32,
    tag: u32,
) {
    let handler = handler.addr();
    let start = start.addr();
    let direction = direction.addr();
    let vector = load_vec(e, direction);
    let length_squared = sum3(mul(vector, vector));
    let minimum = e.mem.f32(ARROW_MINIMUM);
    let draws = minimum < length_squared;
    if !draws {
        return;
    }
    profile_record(e, LABEL_DISPLAY_ARROW);
    let origin = load_vec(e, start);
    let end = add_lanes(origin, vector);
    // The two largest components: `larger` is the slot of the larger one of x and y; the third
    // is the z slot, unless z is smaller than both, when it is the smaller one of x and y.
    let (smallest_of_xy, larger, smaller) = if vector[0].abs() > vector[1].abs() {
        (vector[1].abs(), 0usize, 1usize)
    } else {
        (vector[0].abs(), 1usize, 0usize)
    };
    let other = if smallest_of_xy > vector[2].abs() {
        smaller
    } else {
        2
    };
    let mut perpendicular = [0.0f32; 4];
    perpendicular[larger] = x87_quiet(vector[other]);
    perpendicular[other] = -x87_quiet(vector[larger]);
    let inverse = inverse_length(e, sum3(mul(perpendicular, perpendicular)));
    let length = sum3(mul(vector, vector)).sqrt();
    let head_start = e.mem.f32(ARROW_HEAD_START);
    let head_plus = e.mem.f32(ARROW_HEAD_PLUS);
    let head_minus = e.mem.f32(ARROW_HEAD_MINUS);
    let side = mul(mul([inverse; 4], perpendicular), [length; 4]);
    let ones = load_vec(e, ONES_VECTOR);
    let head_base = add_lanes(
        mul(sub(ones, [head_start; 4]), origin),
        mul([head_start; 4], end),
    );
    let first_barb = add_lanes(mul([head_plus; 4], side), head_base);
    let second_barb = add_lanes(mul([head_minus; 4], side), head_base);
    e.with_stack(0x30, |e, block| {
        let block = block.addr();
        store_vec(e, block, end);
        store_vec(e, block + 0x10, first_barb);
        store_vec(e, block + 0x20, second_barb);
        e.vcall(handler, 0x24, &args![start, block, color, id, tag]);
        e.vcall(handler, 0x24, &args![block, block + 0x10, color, id, tag]);
        e.vcall(handler, 0x24, &args![block, block + 0x20, color, id, tag]);
    });
    profile_record(e, PROFILE_END);
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
