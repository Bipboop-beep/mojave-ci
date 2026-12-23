use crate::havok::vehicle_meshes::component_add_word as add_word;
use engine_core::prelude::*;
use engine_core::x87::x87_step;

const WEIGHT: f64 = 0.6600000262260437;

fn axis_weight(top: f32, extent: f32) -> f32 {
    let difference = sub_f32(top, extent);
    let ratio = crate::native::to_float(f64::from(difference) / f64::from(top));
    let square = (x87_step(f64::from(ratio)) * f64::from(ratio)).value();
    let cube = (x87_step(f64::from(ratio)) * square).value();
    let scaled = (x87_step(SIXTEEN) * cube).single();
    (x87_step(FALLOFF) * f64::from(scaled)).single()
}

pub(in crate::havok) fn mul_f32(a: f32, factor: f64) -> f32 {
    (x87_step(f64::from(a)) * factor).single()
}

pub(in crate::havok) fn sub_f32(a: f32, b: f32) -> f32 {
    crate::native::to_float(f64::from(a) - f64::from(b))
}

const FALLOFF: f64 = 0.05000000074505806;

const SIXTEEN: f64 = 16.0;

const SIX: f64 = 6.0;

const THREE_QUARTERS: f64 = 0.75;

// Typed from 00e09670
pub fn inserting_keeps_the_queue_in_descending_key_order(e: &mut Engine, this: Ptr, node: Ptr) {
    let me = this.addr();
    let node = node.addr();
    let key = e.mem.f32(node + 0xc);
    let items = e.mem.u32(me + 8);
    let mut index = (e.mem.u32(me) as i32).wrapping_sub(1);
    while index >= 0 {
        let at = items.wrapping_add((index as u32).wrapping_mul(4));
        let entry = e.mem.u32(at);
        if entry == 0 || e.mem.f32(entry + 0xc).partial_cmp(&key) != Some(std::cmp::Ordering::Less)
        {
            break;
        }
        e.mem.set_u32(at.wrapping_add(4), entry);
        index -= 1;
    }
    let at = items.wrapping_add((index.wrapping_add(1) as u32).wrapping_mul(4));
    e.mem.set_u32(at, node);
    add_word(e, me, 1);
}

// Typed from 00e097a0
pub fn taking_off_removes_the_nodes_below_the_key_from_the_end(
    e: &mut Engine,
    this: Ptr,
    key: f32,
) {
    let me = this.addr();
    let items = e.mem.u32(me + 8);
    let mut index = (e.mem.u32(me) as i32).wrapping_sub(1);
    while index >= 0 {
        let at = items.wrapping_add((index as u32).wrapping_mul(4));
        let entry = e.mem.u32(at);
        if entry == 0 || e.mem.f32(entry + 0xc).partial_cmp(&key) != Some(std::cmp::Ordering::Less)
        {
            break;
        }
        e.mem.set_u32(me + 0xc, entry);
        e.mem.set_u32(at, 0);
        add_word(e, me, 0xffff_ffff);
        index -= 1;
    }
}

// Typed from 00e098b0
pub fn properties_give_the_ranges_of_the_keys_and_of_each_property(
    e: &mut Engine,
    this: Ptr,
    items: Ptr,
    output: Ptr,
) {
    let me = this.addr();
    let items = items.addr();
    let output = output.addr();
    let first = e.mem.u32(items);
    let count = e.mem.u32(items + 4);
    e.mem.set_u32(output + 0x2c, 0);
    e.mem.set_u32(output + 0x30, 0xffff_ffff);
    e.mem.set_u32(output + 0x34, 0);
    let start = e.mem.u32(first);
    let (mut low, mut high) = (start, start);
    e.with_stack(0x100, |e, buffer| {
        let buffer = buffer.addr();
        let mut primitive = first;
        for _ in 0..(count as i32).max(0) {
            let value = e.mem.u32(primitive);
            high = high.max(value);
            low = low.min(value);
            let mediator = e.mem.u32(me + 0x28);
            let properties = e.vcall(mediator, 0x24, &args![primitive, buffer]).u32() as i32;
            if properties > e.mem.u32(output + 0x2c) as i32 {
                e.mem.set_u32(output + 0x2c, properties as u32);
            }
            for index in 0..properties.max(0) as u32 {
                let value = e.mem.u32(buffer + 4 * index);
                let minimum = output + 0x30 + 4 * index;
                if value < e.mem.u32(minimum) {
                    e.mem.set_u32(minimum, value);
                }
                let maximum = output + 0x34 + 4 * index;
                if value > e.mem.u32(maximum) {
                    e.mem.set_u32(maximum, value);
                }
            }
            primitive = primitive.wrapping_add(0x14);
        }
    });
    e.mem.set_u32(output + 0x24, low);
    e.mem.set_u32(output + 0x28, high);
    e.mem.set_u32(output + 8, count);
}

// Typed from 00e09970
pub fn without_a_node_the_axes_are_in_order_and_the_values_zero(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    axes: Ptr,
    values: Ptr,
) {
    let me = this.addr();
    let node = node.addr();
    let axes = axes.addr();
    let values = values.addr();
    if node == 0 {
        for i in 0..3 {
            e.mem.set_u32(axes + 4 * i, i);
            e.mem.set_f32(values + 4 * i, 0.0);
        }
        return;
    }
    let reference = e.mem.u32(me + 0x34);
    let tag = e.mem.u32(node + 0x60);
    let mut extents = [0.0f32; 3];
    for (axis, extent) in extents.iter_mut().enumerate() {
        let at = node + 0xc + 8 * u32::try_from(axis).expect("index fits in a game word");
        let mut width = sub_f32(e.mem.f32(at + 4), e.mem.f32(at));
        if tag
            == reference
                .wrapping_add(0x20 * u32::try_from(axis).expect("index fits in a game word"))
        {
            width = mul_f32(width, WEIGHT);
        }
        *extent = width;
    }
    let mut top = 0.0f32;
    let mut widest = 0usize;
    if extents[0] > 0.0 {
        top = extents[0];
    }
    if top < extents[1] {
        widest = 1;
        top = extents[1];
    }
    if extents[2] > top {
        widest = 2;
        top = extents[2];
    }
    let first = (widest + 1) % 3;
    let second = (widest + 2) % 3;
    e.mem.set_u32(
        axes,
        u32::try_from(widest).expect("index fits in a game word"),
    );
    e.mem.set_f32(values, 0.0);
    let (near, far) = if extents[second] > extents[first] {
        (second, first)
    } else {
        (first, second)
    };
    e.mem.set_u32(
        axes + 4,
        u32::try_from(near).expect("index fits in a game word"),
    );
    e.mem.set_f32(values + 4, axis_weight(top, extents[near]));
    e.mem.set_u32(
        axes + 8,
        u32::try_from(far).expect("index fits in a game word"),
    );
    e.mem.set_f32(values + 8, axis_weight(top, extents[far]));
}

// Typed from 00e0a6c0
pub fn the_size_cost_is_the_fourth_power_of_the_scaled_distance(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
) -> f32 {
    let settings = this.addr();
    let s = state.addr();
    let distance = e.mem.u32(s + 0x14).wrapping_sub(e.mem.u32(s + 0x34)) as i32;
    let magnitude = crate::native::to_float(f64::from(distance).abs());
    let scaled = mul_f32(magnitude, f64::from(e.mem.f32(s + 0x1c)));
    let value = if (e.mem.u32(s) as i32) >= (e.mem.u32(s + 4) as i32) {
        crate::native::to_float(f64::from(scaled) * f64::from(scaled))
    } else {
        let shifted = (x87_step(f64::from(scaled)) - THREE_QUARTERS).single();
        let steep = mul_f32(shifted, SIX);
        if steep < 0.0 {
            return 0.0;
        }
        steep
    };
    let square = (x87_step(f64::from(value)) * f64::from(value)).value();
    let cube = (x87_step(square) * f64::from(value)).value();
    let fourth = (x87_step(f64::from(value)) * cube).single();
    mul_f32(fourth, f64::from(e.mem.f32(settings + 0x10)))
}
