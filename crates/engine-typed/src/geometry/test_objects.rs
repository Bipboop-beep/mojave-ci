//! Debug meshes, coordinate markers and particle emitter setup.
use super::FAMILY;
use engine_core::prelude::*;

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const COLOR_CONSTRUCT: u32 = 0x004a_7800;
const BOX_TRIANGLES: u32 = 0x010c_2c38;
const SHAPE_SLOT_E8: u32 = 0xe8;

fn corner(e: &mut Engine, out: u32, offset: [u32; 3], base: u32, z: [u32; 3]) {
    let mut sum = [0u32; 3];
    for i in 0..3u32 {
        let index = i as usize;
        let base_word = e.mem.u32(base.wrapping_add(4 * i));
        sum[index] = x87_store32(x87_add(x87_load32(offset[index]), x87_m32(base_word)));
    }
    let mut vertex = [0u32; 3];
    for i in 0..3 {
        vertex[i] = x87_store32(x87_add(x87_load32(z[i]), x87_m32(sum[i])));
    }
    for (i, word) in (0..).zip(&vertex) {
        e.mem.set_u32(out + 4 * i, *word);
    }
}

fn scaled(direction: [u32; 3], factor: u32) -> [u32; 3] {
    direction.map(|d| x87_store32(x87_mul(x87_load32(d), x87_m32(factor))))
}

#[allow(clippy::too_many_arguments)]
// Typed from 00c55d50
pub fn oriented_box(
    e: &mut Engine,
    start: Ptr,
    end: Ptr,
    right: f32,
    left: f32,
    up: f32,
    down: f32,
    first_color: Ptr,
    second_color: Ptr,
) -> u32 {
    let vertices = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x60u32])
        .u32();

    let start = start.addr();
    let end = end.addr();

    e.with_stack(0x48, |e, locals| {
        let l = locals.addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(start),
                crate::word_as(l),
                crate::word_as(end)
            )
        );
        e.mem.set_u32(l + 0xc, x87_store32(0.0));
        e.mem.set_u32(l + 0x10, x87_store32(0.0));
        e.mem.set_u32(l + 0x14, x87_store32(1.0));
        typed_call!(
            crate::forms::FAMILY,
            0x004b_3800,
            crate::forms::impact_records::compute_cross_product(
                e,
                crate::word_as(l),
                crate::word_as(l + 0x18),
                crate::word_as(l + 0xc)
            )
        );
        e.mem.set_u32(l + 0x20, x87_store32(0.0));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(l + 0x18))
        );
        let direction = [
            e.mem.u32(l + 0x18),
            e.mem.u32(l + 0x1c),
            e.mem.u32(l + 0x20),
        ];
        let right_offset = scaled(direction, right.to_bits());
        let minus_left = x87_store32(-x87_load32(left.to_bits()));
        let left_offset = scaled(direction, minus_left);
        let upper = [0, 0, x87_quiet_bits(up.to_bits())];
        let lower = [0, 0, x87_store32(-x87_load32(down.to_bits()))];
        e.mem.set_u32(l + 0x24, lower[0]);
        e.mem.set_u32(l + 0x28, lower[1]);
        e.mem.set_u32(l + 0x2c, lower[2]);
        corner(e, vertices, left_offset, end, upper);
        corner(e, vertices + 0xc, right_offset, end, upper);
        corner(e, vertices + 0x18, left_offset, end, lower);
        corner(e, vertices + 0x24, right_offset, end, lower);
        corner(e, vertices + 0x30, left_offset, start, upper);
        corner(e, vertices + 0x3c, right_offset, start, upper);
        corner(e, vertices + 0x48, left_offset, start, lower);
        for i in 0..3u32 {
            let index = i as usize;
            let base_word = e.mem.u32(start.wrapping_add(4 * i));
            let sum = x87_add(x87_load32(right_offset[index]), x87_m32(base_word));
            e.mem.set_u32(l + 0x30 + 4 * i, x87_store32(sum));
        }
        let last = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(l + 0x30),
                crate::word_as(l + 0x3c),
                crate::word_as(l + 0x24)
            )
        )
        .addr();
        for i in 0..3u32 {
            let word = e.mem.u32(last.wrapping_add(4 * i));
            e.mem.set_u32(vertices + 0x54 + 4 * i, word);
        }
    });
    let mut colors = 0u32;
    let mut first_color = first_color.addr();
    let mut second_color = second_color.addr();
    if first_color != 0 || second_color != 0 {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x80u32])
            .u32();
        colors = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(block),
                    0x10,
                    crate::word_as(8u32),
                    crate::word_as(COLOR_CONSTRUCT)
                )
            );
            block
        } else {
            0
        };
        if first_color != 0 && second_color == 0 {
            second_color = first_color;
        } else if second_color != 0 && first_color == 0 {
            first_color = second_color;
        }
        for index in 0..4u32 {
            let to = (index << 4).wrapping_add(colors);
            for word in 0..4u32 {
                let value = e.mem.u32(second_color.wrapping_add(4 * word));
                e.mem.set_u32(to.wrapping_add(4 * word), value);
            }
        }
        for index in 4..8u32 {
            let to = (index << 4).wrapping_add(colors);
            for word in 0..4u32 {
                let value = e.mem.u32(first_color.wrapping_add(4 * word));
                e.mem.set_u32(to.wrapping_add(4 * word), value);
            }
        }
    }
    let triangles = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x48u32])
        .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(triangles),
            crate::word_as(BOX_TRIANGLES),
            0x48
        )
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let shape = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_4410,
            crate::nimain::tri_shape::construct_from_arrays(
                e,
                crate::word_as(block),
                8,
                crate::word_as(vertices),
                0,
                crate::word_as(colors),
                0,
                0,
                0,
                0xc,
                crate::word_as(triangles)
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(shape, SHAPE_SLOT_E8, &args![]);
    shape
}

const BOX_CORNERS: u32 = 0x0120_31f0;
const BOX_CORNERS_GUARD: u32 = 0x0120_3250;
const HALF: u32 = 0x0101_6248;
const MINUS_HALF: u32 = 0x0102_295c;
const BOX_CORNER_NEGATIVE: [bool; 24] = [
    false, false, false, false, false, true, false, true, false, false, true, true, true, false,
    false, true, false, true, true, true, false, true, true, true,
];

const NODE_ATTACH_CHILD: u32 = 0xdc;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const POINT_ZERO: u32 = 0x011f_426c;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const LOCAL_ROTATE: u32 = 0x34;
const LOCAL_TRANSLATE: u32 = 0x58;
const DEFAULT_COLOR: u32 = 0x0120_32f8;
const JACK_COLORS: [u32; 3] = [0x0120_32f8, 0x0120_3308, 0x0120_3318];
const COS: u32 = 0x00ec_9f30;
const SIN: u32 = 0x00ec_a060;
const FABS: u32 = 0x00ec_6cde;
const AXIS_011A946C: u32 = 0x011a_946c;
const AXIS_011A9478: u32 = 0x011a_9478;
const AXIS_011A9484: u32 = 0x011a_9484;
const PI: u32 = 0x010c_2c34;
const TWO: u32 = 0x0101_1590;
const TWO_PI: u32 = 0x0101_ff48;
const SIX: u32 = 0x0103_4208;
const EIGHT: u32 = 0x0102_40b0;
const ARROW_WIDTH: u32 = 0x0107_0c80;
const ARROW_BACK: u32 = 0x0101_6264;
const JACK_NAME: u32 = 0x010c_2cc4;
const ARROW_NAME: u32 = 0x010c_2ce4;
const CYLINDER_NAME: u32 = 0x010c_2cac;
const TORUS_NAME: u32 = 0x010c_2c98;
const DIR_ARROW_NAME: u32 = 0x010c_2cf8;
const SPHERE_NAME: u32 = 0x010c_2c80;
const MINUS_ONE: u32 = 0x0101_2054;
const FOUR: u32 = 0x0101_db80;
const ARROW_TRIANGLES: u32 = 0x010c_2d10;
const ZERO_DOUBLE: u32 = 0x0101_2060;

fn array_bytes(count: u32, element: u32) -> u32 {
    count.checked_mul(element).unwrap_or(u32::MAX)
}

fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32()
}

fn zero_colors(e: &mut Engine, block: u32, count: u32) {
    let mut left = count as i32;
    let mut at = block;
    loop {
        left = left.wrapping_sub(1);
        if left < 0 {
            break;
        }
        for k in 0..4u32 {
            e.mem.set_u32(at.wrapping_add(4 * k), 0);
        }
        at = at.wrapping_add(0x10);
    }
}

fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for k in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * k));
        e.mem.set_u32(to.wrapping_add(4 * k), word);
    }
}

fn crt_float(e: &mut Engine, function: u32, bits: u32) -> u32 {
    let x = x87_load32(bits);
    let result = match function {
        COS => typed_call!(crate::crt::FAMILY, 0x00ec_9f30, crate::crt::trig::cos(e, x)),
        SIN => typed_call!(crate::crt::FAMILY, 0x00ec_a060, crate::crt::trig::sin(e, x)),
        _ => typed_call!(
            crate::crt::FAMILY,
            0x00ec_6cde,
            crate::crt::math::fabs(e, x)
        ),
    };
    x87_quiet_bits(x87_store32(result))
}

fn mul32(a: u32, b: u32) -> u32 {
    x87_store32(x87_mul(x87_load32(a), x87_m32(b)))
}

fn add32(a: u32, b: u32) -> u32 {
    x87_store32(x87_add(x87_load32(a), x87_m32(b)))
}

fn sub32(a: u32, b: u32) -> u32 {
    x87_store32(x87_sub(x87_load32(a), x87_m32(b)))
}

fn negated32(a: u32) -> u32 {
    x87_store32(-x87_load32(a))
}

fn name_object(e: &mut Engine, object: u32, text: u32) {
    e.with_stack(4, |e, name| {
        let handle = if std::hint::black_box(text) != 0 {
            e.call(FIXED_STRING_CREATE, &args![text]).u32()
        } else {
            e.global::<u32>(FIXED_STRING_EMPTY)
        };
        e.mem.set_u32(name.addr(), handle);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(name))
        );
        let handle = e.mem.u32(name.addr());
        if handle != e.global::<u32>(FIXED_STRING_EMPTY) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    });
}

fn reset_transform(e: &mut Engine, object: u32) {
    copy_words(e, object.wrapping_add(LOCAL_TRANSLATE), POINT_ZERO, 3);
    copy_words(e, object.wrapping_add(LOCAL_ROTATE), IDENTITY_MATRIX, 9);
}

fn new_lines(e: &mut Engine, count: u32, vertices: u32, colors: u32, flags: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_46e0,
        crate::nimain::lines::construct(
            e,
            crate::word_as(block),
            crate::word_as(count),
            crate::word_as(vertices),
            crate::word_as(colors),
            0,
            0,
            0,
            crate::word_as(flags)
        )
    )
    .addr()
}

fn set_point(e: &mut Engine, at: u32, point: [u32; 3]) {
    for (k, word) in (0u32..).zip(point) {
        e.mem.set_u32(at.wrapping_add(4 * k), word);
    }
}

fn get_point(e: &Engine, at: u32) -> [u32; 3] {
    [
        e.mem.u32(at),
        e.mem.u32(at.wrapping_add(4)),
        e.mem.u32(at.wrapping_add(8)),
    ]
}

// Typed from 00c55920
pub fn box_shape(e: &mut Engine, half_extents: u32, color: u32) -> u32 {
    let guard = e.global::<u32>(BOX_CORNERS_GUARD);
    if guard & 1 == 0 {
        e.set_global::<u32>(BOX_CORNERS_GUARD, guard | 1);
        for (k, negative) in (0u32..).zip(BOX_CORNER_NEGATIVE) {
            let source = if negative { MINUS_HALF } else { HALF };
            let value = x87_quiet_bits(e.mem.u32(source));
            e.mem.set_u32(BOX_CORNERS + 4 * k, value);
        }
    }
    let vertices = allocate(e, 0x60);
    for index in 0..8u32 {
        for k in 0..3u32 {
            let corner = e.mem.u32(BOX_CORNERS + 0xc * index + 4 * k);
            let extent = e.mem.u32(half_extents.wrapping_add(4 * k));
            let value = x87_quiet_bits(mul32(corner, extent));
            e.mem
                .set_u32(vertices.wrapping_add(0xc * index + 4 * k), value);
        }
    }
    let colors = if color != 0 {
        let block = allocate(e, 0x80);
        if block != 0 {
            zero_colors(e, block, 8);
        }
        block
    } else {
        0
    };
    if colors != 0 {
        for index in 0..8u32 {
            copy_words(e, colors.wrapping_add(index << 4), color, 4);
        }
    }
    let triangles = allocate(e, 0x48);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(triangles),
            crate::word_as(BOX_TRIANGLES),
            0x48
        )
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let shape = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_4410,
            crate::nimain::tri_shape::construct_from_arrays(
                e,
                crate::word_as(block),
                8,
                crate::word_as(vertices),
                0,
                crate::word_as(colors),
                0,
                0,
                0,
                0xc,
                crate::word_as(triangles)
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(shape, SHAPE_SLOT_E8, &args![]);
    shape
}

// Typed from 00c55cd0
pub fn point_box(e: &mut Engine, point: u32, size: f32, color: u32) -> u32 {
    let size = size.to_bits();
    e.with_stack(0x18, |e, locals| {
        let start = locals.addr().wrapping_add(0xc);
        let end = locals.addr();
        copy_words(e, start, point, 3);
        let y = e.mem.u32(start.wrapping_add(4));
        e.mem.set_u32(start.wrapping_add(4), sub32(y, size));
        copy_words(e, end, point, 3);
        let y = e.mem.u32(end.wrapping_add(4));
        e.mem.set_u32(end.wrapping_add(4), add32(y, size));
        let width = f32::from_bits(x87_quiet_bits(size));
        typed_call!(
            FAMILY,
            0x00c5_5d50,
            oriented_box(
                e,
                Ptr::new(start),
                Ptr::new(end),
                width,
                width,
                width,
                width,
                Ptr::new(color),
                Ptr::new(color)
            )
        )
    })
}

fn absolute(e: &mut Engine, bits: u32) -> u32 {
    crt_float(e, FABS, bits)
}

// Typed from 00c5a800
pub fn perpendicular(e: &mut Engine, this: u32, out: u32) -> u32 {
    let x = x87_quiet_bits(e.mem.u32(this));
    let ax = absolute(e, x);
    let y = x87_quiet_bits(e.mem.u32(this.wrapping_add(4)));
    let ay = absolute(e, y);
    let axis = if x87_load32(ay) > x87_load32(ax) {
        let z = x87_quiet_bits(e.mem.u32(this.wrapping_add(8)));
        let az = absolute(e, z);
        let x = x87_quiet_bits(e.mem.u32(this));
        let ax = absolute(e, x);
        if x87_load32(ax) > x87_load32(az) {
            AXIS_011A9484
        } else {
            AXIS_011A946C
        }
    } else {
        let z = x87_quiet_bits(e.mem.u32(this.wrapping_add(8)));
        let az = absolute(e, z);
        let y = x87_quiet_bits(e.mem.u32(this.wrapping_add(4)));
        let ay = absolute(e, y);
        if x87_load32(ay) > x87_load32(az) {
            AXIS_011A9484
        } else {
            AXIS_011A9478
        }
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_d1a0,
        crate::cell_refs::world_terrain::ni_point3_unit_cross(
            e,
            crate::word_as(this),
            crate::word_as(out),
            crate::word_as(axis)
        )
    );
    out
}

// Typed from 00c58d30
pub fn capped_cylinder(
    e: &mut Engine,
    bottom_radius: f32,
    top_radius: f32,
    height: f32,
    segments: u16,
    rings: u16,
    color: u32,
) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xac)
    );
    let node = if block != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0)
        )
        .addr()
    } else {
        0
    };
    let quiet = |value: f32| f32::from_bits(x87_quiet_bits(value.to_bits()));
    let body = typed_call!(
        FAMILY,
        0x00c5_84a0,
        cylinder(
            e,
            quiet(bottom_radius),
            quiet(top_radius),
            quiet(height),
            segments,
            rings,
            color
        )
    );
    let lower = typed_call!(
        FAMILY,
        0x00c5_84a0,
        cylinder(e, quiet(bottom_radius), 0.0, 0.0, segments, 1, color)
    );
    let angle = x87_quiet_bits(x87_store32(x87_load32(e.mem.u32(PI))));
    let (sine, cosine) = x87_fsincos32(angle);
    let cosine = x87_quiet_bits(cosine);
    let sine = x87_quiet_bits(sine);
    let one = x87_store32(1.0);
    let rotation = [
        one,
        0,
        0,
        0,
        x87_quiet_bits(cosine),
        x87_quiet_bits(sine),
        0,
        negated32(sine),
        x87_quiet_bits(cosine),
    ];
    for (k, word) in (0u32..).zip(rotation) {
        e.mem
            .set_u32(lower.wrapping_add(LOCAL_ROTATE + 4 * k), word);
    }
    let upper = typed_call!(
        FAMILY,
        0x00c5_84a0,
        cylinder(e, quiet(bottom_radius), 0.0, 0.0, segments, 1, color)
    );
    let offset = [0, 0, x87_quiet_bits(height.to_bits())];
    set_point(e, upper.wrapping_add(LOCAL_TRANSLATE), offset);
    for child in [body, lower, upper] {
        e.vcall(node, NODE_ATTACH_CHILD, &args![child, 1u32]);
    }
    node
}

// Typed from 00c58f00
pub fn circle(e: &mut Engine, radius: f32, count: u16, color: u32) -> u32 {
    let count = u32::from(count);
    let vertices = allocate(e, array_bytes(count, 0xc));
    let flags = allocate(e, count);
    let colors = if color != 0 {
        let block = allocate(e, array_bytes(count, 0x10));
        if block != 0 {
            zero_colors(e, block, count);
        }
        block
    } else {
        0
    };
    let step = x87_store32(x87_div(e.mem.f64(TWO_PI), f64::from(count)));
    let radius = radius.to_bits();
    let mut index = 0u32;
    while index < count {
        if colors != 0 {
            copy_words(e, colors.wrapping_add(index << 4), color, 4);
        }
        e.mem.set_u8(flags.wrapping_add(index), 1);
        let angle = x87_store32(x87_mul(f64::from(index), x87_m32(step)));
        let cosine = crt_float(e, COS, angle);
        let angle = x87_store32(x87_mul(f64::from(index), x87_m32(step)));
        let sine = crt_float(e, SIN, angle);
        let point = [mul32(radius, sine), mul32(radius, cosine), 0];
        set_point(e, vertices.wrapping_add(index.wrapping_mul(0xc)), point);
        index += 1;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_46e0,
        crate::nimain::lines::construct(
            e,
            crate::word_as(block),
            crate::word_as(count),
            crate::word_as(vertices),
            crate::word_as(colors),
            0,
            1,
            0,
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00c59200
pub fn coordinate_axes(e: &mut Engine, size: f32) -> u32 {
    let vertices = allocate(e, 0x48);
    let size = x87_quiet_bits(size.to_bits());
    let points = [
        [0, 0, 0],
        [size, 0, 0],
        [0, 0, 0],
        [0, size, 0],
        [0, 0, 0],
        [0, 0, size],
    ];
    for (index, point) in (0u32..).zip(points) {
        set_point(e, vertices.wrapping_add(0xc * index), point);
    }
    let colors = allocate(e, 0x60);
    if colors != 0 {
        zero_colors(e, colors, 6);
    }
    for (index, axis) in (0u32..).zip(JACK_COLORS) {
        copy_words(e, colors.wrapping_add(0x20 * index), axis, 4);
        copy_words(e, colors.wrapping_add(0x20 * index + 0x10), axis, 4);
    }
    let flags = allocate(e, 6);
    for (k, flag) in (0u32..).zip([1u8, 0, 1, 0, 1, 0]) {
        e.mem.set_u8(flags.wrapping_add(k), flag);
    }
    let lines = new_lines(e, 6, vertices, colors, flags);
    reset_transform(e, lines);
    name_object(e, lines, JACK_NAME);
    lines
}

// Typed from 00c59660
pub fn arrow(e: &mut Engine, length: f32, color: u32) -> u32 {
    let length = length.to_bits();
    let tip = x87_store32(x87_div(x87_load32(length), e.mem.f64(SIX)));
    let vertices = allocate(e, 0x3c);
    let back = x87_store32(x87_sub(x87_m32(length), x87_load32(tip)));
    let points = [
        [0, 0, 0],
        [0, 0, x87_quiet_bits(length)],
        [x87_quiet_bits(tip), 0, back],
        [0, 0, x87_quiet_bits(length)],
        [negated32(tip), 0, back],
    ];
    for (index, point) in (0u32..).zip(points) {
        set_point(e, vertices.wrapping_add(0xc * index), point);
    }
    let color = if color == 0 { DEFAULT_COLOR } else { color };
    let colors = allocate(e, 0x60);
    if colors != 0 {
        zero_colors(e, colors, 6);
    }
    for index in 0..5u32 {
        copy_words(e, colors.wrapping_add(0x10 * index), color, 4);
    }
    let flags = allocate(e, 6);
    for (k, flag) in (0u32..).zip([1u8, 1, 0, 1, 0]) {
        e.mem.set_u8(flags.wrapping_add(k), flag);
    }
    let lines = new_lines(e, 5, vertices, colors, flags);
    reset_transform(e, lines);
    name_object(e, lines, ARROW_NAME);
    lines
}

fn strip_arrays(e: &mut Engine, total: u32, color: u32) -> (u32, u32, u32) {
    let vertices = allocate(e, array_bytes(total, 0xc));
    let normals = allocate(e, array_bytes(total, 0xc));
    let colors = if color != 0 {
        let block = allocate(e, array_bytes(total, 0x10));
        if block != 0 {
            zero_colors(e, block, total);
        }
        block
    } else {
        0
    };
    (vertices, normals, colors)
}

#[allow(clippy::too_many_arguments)]
fn new_strips(
    e: &mut Engine,
    count: u32,
    vertices: u32,
    normals: u32,
    colors: u32,
    texture: u32,
    texture_sets: u32,
    triangles: u32,
    strips: u32,
    lengths: u32,
    indices: u32,
) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_1c40,
        crate::nimain::tri_strips::construct_with_arrays(
            e,
            crate::word_as(block),
            crate::word_as(count),
            crate::word_as(vertices),
            crate::word_as(normals),
            crate::word_as(colors),
            crate::word_as(texture),
            crate::word_as(texture_sets),
            0,
            crate::word_as(triangles),
            crate::word_as(strips),
            crate::word_as(lengths),
            crate::word_as(indices)
        )
    )
    .addr()
}

// Typed from 00c57d70
pub fn torus(
    e: &mut Engine,
    tube_radius: f32,
    ring_radius: f32,
    rings: u16,
    sides: u16,
    color: u32,
) -> u32 {
    let tube = tube_radius.to_bits();
    let ring_r = ring_radius.to_bits();
    let full_turn = x87_mul(x87_load32(e.mem.u32(PI)), e.mem.f64(TWO));
    let ring_step = x87_store32(x87_div(full_turn, f64::from(rings)));
    let full_turn = x87_mul(x87_load32(e.mem.u32(PI)), e.mem.f64(TWO));
    let side_step = x87_store32(x87_div(full_turn, f64::from(sides)));
    let per_strip = sides.wrapping_mul(2).wrapping_add(2);
    let total = u32::from(rings).wrapping_mul(u32::from(per_strip));
    let (vertices, normals, colors) = strip_arrays(e, total, color);
    let lengths = allocate(e, array_bytes(u32::from(rings), 2));
    let indices = allocate(e, array_bytes(total, 2));
    let mut index = 0u16;
    let mut strip = 0u16;
    let mut angle = 0u32;
    let mut previous_cos = x87_store32(1.0);
    let mut previous_sin = 0u32;
    let mut ring = i32::from(rings) - 1;
    while ring >= 0 {
        let a = add32(angle, ring_step);
        let c = crt_float(e, COS, a);
        let s = crt_float(e, SIN, a);
        let mut b = 0u32;
        let mut side = i32::from(sides);
        while side >= 0 {
            b = add32(b, side_step);
            let cb = crt_float(e, COS, b);
            let sb = crt_float(e, SIN, b);
            let r = x87_store32(x87_add(
                x87_mul(x87_load32(tube), x87_m32(cb)),
                x87_m32(ring_r),
            ));
            for (cosine, sine) in [(c, s), (previous_cos, previous_sin)] {
                let at = u32::from(index);
                let point = [
                    mul32(r, cosine),
                    x87_store32(x87_mul(x87_load32(r), -x87_load32(sine))),
                    mul32(sb, tube),
                ];
                set_point(e, vertices.wrapping_add(at * 0xc), point);
                let normal = [
                    mul32(cb, cosine),
                    x87_store32(x87_mul(x87_load32(cb), -x87_load32(sine))),
                    x87_quiet_bits(sb),
                ];
                set_point(e, normals.wrapping_add(at * 0xc), normal);
                if color != 0 {
                    copy_words(e, colors.wrapping_add(at << 4), color, 4);
                }
                e.mem.set_u16(indices.wrapping_add(at * 2), index);
                index = index.wrapping_add(1);
            }
            side -= 1;
        }
        e.mem
            .set_u16(lengths.wrapping_add(u32::from(strip) * 2), per_strip);
        strip = strip.wrapping_add(1);
        angle = x87_quiet_bits(a);
        previous_cos = x87_quiet_bits(c);
        previous_sin = x87_quiet_bits(s);
        ring -= 1;
    }
    let triangles = (u32::from(rings) << 1).wrapping_mul(u32::from(sides));
    let strips = new_strips(
        e,
        u32::from(index),
        vertices,
        normals,
        colors,
        0,
        0,
        triangles,
        u32::from(rings),
        lengths,
        indices,
    );
    name_object(e, strips, TORUS_NAME);
    e.vcall(strips, SHAPE_SLOT_E8, &args![]);
    strips
}

// Typed from 00c584a0
pub fn cylinder(
    e: &mut Engine,
    bottom_radius: f32,
    top_radius: f32,
    height: f32,
    segments: u16,
    rings: u16,
    color: u32,
) -> u32 {
    let bottom = bottom_radius.to_bits();
    let top = top_radius.to_bits();
    let height = height.to_bits();
    let per_ring = segments.wrapping_mul(2).wrapping_add(2);
    let total = u32::from(rings).wrapping_mul(u32::from(per_ring));
    let vertices = allocate(e, array_bytes(total, 0xc));
    let normals = allocate(e, array_bytes(total, 0xc));
    let colors = if color != 0 {
        let block = allocate(e, array_bytes(total, 0x10));
        if block != 0 {
            zero_colors(e, block, total);
        }
        block
    } else {
        0
    };
    let texture = allocate(e, array_bytes(total, 8));
    let lengths = allocate(e, array_bytes(u32::from(rings), 2));
    let indices = allocate(e, array_bytes(total, 2));
    let segments_f = f64::from(segments);
    let rings_f = f64::from(rings);
    let full_turn = x87_mul(x87_load32(e.mem.u32(PI)), e.mem.f64(TWO));
    let angle_step = x87_store32(x87_div(full_turn, segments_f));
    let radius_step = x87_store32(x87_div(x87_sub(x87_load32(top), x87_m32(bottom)), rings_f));
    let height_step = x87_store32(x87_div(x87_m32(height), rings_f));
    let u_step = x87_store32(x87_div(1.0, segments_f));
    let v_step = x87_store32(x87_div(1.0, rings_f));
    let one = x87_store32(1.0);
    let mut v = one;
    let mut z = 0u32;
    let mut radius = x87_quiet_bits(bottom);
    let slope = x87_store32(x87_div(
        x87_sub(x87_load32(bottom), x87_m32(top)),
        x87_m32(height),
    ));
    let normal_scale = one;
    let mut index = 0u16;
    let mut ring = 0u32;
    while ring < u32::from(rings) {
        let mut u = 0u32;
        let mut segment = 0u32;
        while segment <= u32::from(segments) {
            let (sine, cosine) = if segment == u32::from(segments) {
                (0u32, one)
            } else {
                let angle = x87_store32(x87_mul(x87_load32(angle_step), f64::from(segment)));
                let sine = crt_float(e, SIN, angle);
                let angle = x87_store32(x87_mul(x87_load32(angle_step), f64::from(segment)));
                (sine, crt_float(e, COS, angle))
            };
            let normal = [
                mul32(normal_scale, sine),
                mul32(normal_scale, cosine),
                mul32(normal_scale, slope),
            ];
            let at = u32::from(index);
            set_point(
                e,
                vertices.wrapping_add(at * 0xc),
                [
                    mul32(radius, sine),
                    mul32(radius, cosine),
                    x87_quiet_bits(z),
                ],
            );
            set_point(e, normals.wrapping_add(at * 0xc), normal);
            if color != 0 {
                copy_words(e, colors.wrapping_add(at << 4), color, 4);
            }
            e.mem
                .set_u32(texture.wrapping_add(at * 8), x87_quiet_bits(u));
            e.mem
                .set_u32(texture.wrapping_add(at * 8 + 4), x87_quiet_bits(v));
            e.mem.set_u16(indices.wrapping_add(at * 2), index);
            index = index.wrapping_add(1);
            let at = u32::from(index);
            let outer = x87_add(x87_load32(radius_step), x87_m32(radius));
            let point = [
                x87_store32(x87_mul(outer, x87_m32(sine))),
                x87_store32(x87_mul(
                    x87_add(x87_load32(radius_step), x87_m32(radius)),
                    x87_m32(cosine),
                )),
                add32(height_step, z),
            ];
            set_point(e, vertices.wrapping_add(at * 0xc), point);
            set_point(e, normals.wrapping_add(at * 0xc), normal);
            if color != 0 {
                copy_words(e, colors.wrapping_add(at << 4), color, 4);
            }
            e.mem
                .set_u32(texture.wrapping_add(at * 8), x87_quiet_bits(u));
            let lower_v = x87_store32(x87_sub(x87_m32(v), x87_load32(v_step)));
            e.mem.set_u32(texture.wrapping_add(at * 8 + 4), lower_v);
            e.mem.set_u16(indices.wrapping_add(at * 2), index);
            index = index.wrapping_add(1);
            u = add32(u, u_step);
            segment += 1;
        }
        radius = add32(radius, radius_step);
        v = sub32(v, v_step);
        z = add32(z, height_step);
        e.mem.set_u16(lengths.wrapping_add(ring * 2), per_ring);
        ring += 1;
    }
    let triangles = (u32::from(rings) << 1).wrapping_mul(u32::from(segments));
    let strips = new_strips(
        e,
        u32::from(index),
        vertices,
        normals,
        colors,
        texture,
        1,
        triangles,
        u32::from(rings),
        lengths,
        indices,
    );
    name_object(e, strips, CYLINDER_NAME);
    e.vcall(strips, SHAPE_SLOT_E8, &args![]);
    strips
}

// Typed from 00c59a50
pub fn direction_arrow(e: &mut Engine, direction: u32, color: u32) -> u32 {
    let lines = e.with_stack(0x18, |e, locals| {
        let tip = locals.addr();
        let out = tip.wrapping_add(0xc);
        copy_words(e, tip, direction, 3);
        let mut length = x87_store32(f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(tip))
        )));
        let eight = e.mem.f64(EIGHT);

        if x87_load32(length) < eight {
            let factor = x87_store32(x87_div(eight, x87_load32(length)));
            let scaled = get_point(e, tip).map(|c| x87_quiet_bits(mul32(c, factor)));
            set_point(e, tip, scaled);
            length = x87_store32(f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(tip))
            )));
        }
        let vertices = allocate(e, 0x3c);
        set_point(e, vertices, [0, 0, 0]);
        let width = x87_store32(x87_mul(x87_load32(length), e.mem.f64(ARROW_WIDTH)));
        let across = typed_call!(FAMILY, 0x00c5_a800, perpendicular(e, tip, out));
        let side = get_point(e, across).map(|c| x87_quiet_bits(mul32(c, width)));
        let back_factor = e.mem.u32(ARROW_BACK);
        let back = get_point(e, tip).map(|c| x87_quiet_bits(mul32(c, back_factor)));
        let left = [0, 1, 2]
            .map(|k| x87_quiet_bits(x87_store32(x87_sub(x87_m32(back[k]), x87_load32(side[k])))));
        let right = [0, 1, 2].map(|k| x87_quiet_bits(add32(side[k], back[k])));
        let point = get_point(e, tip);
        set_point(e, vertices.wrapping_add(0xc), point);
        set_point(e, vertices.wrapping_add(0x18), right);
        set_point(e, vertices.wrapping_add(0x24), point);
        set_point(e, vertices.wrapping_add(0x30), left);
        let color = if color == 0 { DEFAULT_COLOR } else { color };
        let colors = allocate(e, 0x60);
        if colors != 0 {
            zero_colors(e, colors, 6);
        }
        copy_words(e, colors, color, 4);
        copy_words(e, colors.wrapping_add(0x10), color, 4);
        let green = [0, one_bits(), 0, one_bits()];
        for index in 2..5u32 {
            for (k, word) in (0u32..).zip(green) {
                e.mem
                    .set_u32(colors.wrapping_add(0x10 * index + 4 * k), word);
            }
        }
        let flags = allocate(e, 6);
        for (k, flag) in (0u32..).zip([1u8, 0, 1, 1, 0]) {
            e.mem.set_u8(flags.wrapping_add(k), flag);
        }
        new_lines(e, 5, vertices, colors, flags)
    });
    reset_transform(e, lines);
    name_object(e, lines, DIR_ARROW_NAME);
    lines
}

fn one_bits() -> u32 {
    x87_store32(1.0)
}

// Typed from 00c5a0f0
pub fn solid_arrow(
    e: &mut Engine,
    start: u32,
    end: u32,
    width: f32,
    height: f32,
    first_color: u32,
    second_color: u32,
) -> u32 {
    let width = width.to_bits();
    let height = height.to_bits();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xac)
    );
    let node = if block != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0)
        )
        .addr()
    } else {
        0
    };

    e.with_stack(0x3c, |e, locals| {
        let direction = locals.addr();
        let neck = direction.wrapping_add(0xc);
        let offset = direction.wrapping_add(0x18);
        let up = direction.wrapping_add(0x24);
        let side = direction.wrapping_add(0x30);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(end),
                crate::word_as(direction),
                crate::word_as(start)
            )
        );
        let length = x87_store32(f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(direction))
        )));
        let mut shaft = 0u32;
        let head = x87_store32(x87_mul(x87_load32(width), e.mem.f64(SIX)));

        if x87_load32(head) < x87_load32(length) {
            shaft = sub32(length, head);
        }
        let along = get_point(e, direction).map(|c| x87_quiet_bits(mul32(c, shaft)));
        set_point(e, offset, along);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(start),
                crate::word_as(neck),
                crate::word_as(offset)
            )
        );

        if x87_load32(shaft) > e.mem.f64(ZERO_DOUBLE) {
            let quiet = |bits: u32| f32::from_bits(x87_quiet_bits(bits));
            let shaft_box = typed_call!(
                FAMILY,
                0x00c5_5d50,
                oriented_box(
                    e,
                    Ptr::new(start),
                    Ptr::new(neck),
                    quiet(width),
                    quiet(width),
                    quiet(height),
                    0.0,
                    Ptr::new(first_color),
                    Ptr::new(second_color)
                )
            );
            e.vcall(node, NODE_ATTACH_CHILD, &args![shaft_box, 1u32]);
        }
        let vertices = allocate(e, 0x48);
        set_point(e, up, [0, 0, one_bits()]);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_3800,
            crate::forms::impact_records::compute_cross_product(
                e,
                crate::word_as(direction),
                crate::word_as(side),
                crate::word_as(up)
            )
        );
        let scale = x87_store32(x87_mul(x87_load32(width), e.mem.f64(FOUR)));
        let turned = get_point(e, side).map(|c| mul32(c, scale));
        set_point(e, side, turned);
        let lift = [0, 0, x87_quiet_bits(height)];
        let end_point = get_point(e, end);
        let neck_point = get_point(e, neck);
        let plus = [0, 1, 2].map(|k| x87_quiet_bits(add32(turned[k], neck_point[k])));
        let minus = [0, 1, 2].map(|k| {
            x87_quiet_bits(x87_store32(x87_sub(
                x87_m32(neck_point[k]),
                x87_load32(turned[k]),
            )))
        });
        let lifted = |base: [u32; 3]| [0, 1, 2].map(|k| x87_quiet_bits(add32(lift[k], base[k])));

        set_point(e, vertices, lifted(end_point));
        set_point(e, vertices.wrapping_add(0xc), lifted(plus));
        copy_words(e, vertices.wrapping_add(0x18), end, 3);
        set_point(e, vertices.wrapping_add(0x24), plus);
        set_point(e, vertices.wrapping_add(0x30), lifted(minus));
        set_point(e, vertices.wrapping_add(0x3c), minus);
        let mut second_color = second_color;
        if first_color != 0 && second_color == 0 {
            second_color = first_color;
        }
        let colors = if second_color != 0 {
            let block = allocate(e, 0x60);
            if block != 0 {
                zero_colors(e, block, 6);
            }
            block
        } else {
            0
        };
        if colors != 0 {
            for index in 0..6u32 {
                copy_words(e, colors.wrapping_add(index << 4), second_color, 4);
            }
        }
        let triangles = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, 0x30)
        )
        .addr();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(triangles),
                crate::word_as(ARROW_TRIANGLES),
                0x30
            )
        );
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xc4)
        );
        let shape = if block != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_4410,
                crate::nimain::tri_shape::construct_from_arrays(
                    e,
                    crate::word_as(block),
                    6,
                    crate::word_as(vertices),
                    0,
                    crate::word_as(colors),
                    0,
                    0,
                    0,
                    8,
                    crate::word_as(triangles)
                )
            )
            .addr()
        } else {
            0
        };
        e.vcall(shape, SHAPE_SLOT_E8, &args![]);
        e.vcall(node, NODE_ATTACH_CHILD, &args![shape, 1u32]);
    });
    node
}

fn sphere_direction(e: &mut Engine, theta: u32, phi: u32, one: u32) -> [u32; 3] {
    let sine_theta = crt_float(e, SIN, theta);
    let minus_sine = -x87_load32(sine_theta);
    let sine_phi = x87_store32(typed_call!(
        crate::crt::FAMILY,
        0x00ec_a060,
        crate::crt::trig::sin(e, x87_load32(phi))
    ));
    let x = x87_store32(x87_mul(x87_load32(sine_phi), minus_sine));
    let cosine_theta = x87_load32(crt_float(e, COS, theta));
    let sine_phi = x87_store32(typed_call!(
        crate::crt::FAMILY,
        0x00ec_a060,
        crate::crt::trig::sin(e, x87_load32(phi))
    ));
    let y = x87_store32(x87_mul(x87_load32(sine_phi), cosine_theta));
    let one = x87_load32(one);
    let cosine_phi = x87_store32(typed_call!(
        crate::crt::FAMILY,
        0x00ec_9f30,
        crate::crt::trig::cos(e, x87_load32(phi))
    ));
    let z = x87_store32(x87_mul(x87_load32(cosine_phi), one));
    [x, y, z]
}

struct SphereArrays {
    vertices: u32,
    normals: u32,
    colors: u32,
    texture: u32,
}

impl SphereArrays {
    #[allow(clippy::too_many_arguments)]
    fn put(
        &self,
        e: &mut Engine,
        index: u16,
        direction: [u32; 3],
        radius: u32,
        one: u32,
        color: u32,
        uv: [u32; 2],
    ) {
        let at = u32::from(index);
        let point = direction.map(|d| mul32(radius, d));
        set_point(e, self.vertices.wrapping_add(at * 0xc), point);
        let normal = direction.map(|d| mul32(one, d));
        set_point(e, self.normals.wrapping_add(at * 0xc), normal);
        if color != 0 {
            copy_words(e, self.colors.wrapping_add(at << 4), color, 4);
        }
        e.mem.set_u32(self.texture.wrapping_add(at * 8), uv[0]);
        e.mem.set_u32(self.texture.wrapping_add(at * 8 + 4), uv[1]);
    }

    fn pole(&self, e: &mut Engine, index: u16, z: u32, normal_z: u32, color: u32, uv: [u32; 2]) {
        let at = u32::from(index);
        set_point(e, self.vertices.wrapping_add(at * 0xc), [0, 0, z]);
        set_point(e, self.normals.wrapping_add(at * 0xc), [0, 0, normal_z]);
        if color != 0 {
            copy_words(e, self.colors.wrapping_add(at << 4), color, 4);
        }
        e.mem.set_u32(self.texture.wrapping_add(at * 8), uv[0]);
        e.mem.set_u32(self.texture.wrapping_add(at * 8 + 4), uv[1]);
    }
}

fn sphere_arrays(e: &mut Engine, count: u32, color: u32) -> SphereArrays {
    let (vertices, normals, colors) = strip_arrays(e, count, color);
    let texture = allocate(e, array_bytes(count, 8));
    SphereArrays {
        vertices,
        normals,
        colors,
        texture,
    }
}

fn push_triangle(e: &mut Engine, triangles: u32, count: &mut u16, corners: [u16; 3]) {
    for corner in corners {
        e.mem
            .set_u16(triangles.wrapping_add(u32::from(*count) * 2), corner);
        *count = count.wrapping_add(1);
    }
}

fn azimuth(k: u32, segments: u16, step: u32) -> u32 {
    if k == u32::from(segments) {
        0
    } else {
        x87_store32(x87_mul(f64::from(k), x87_m32(step)))
    }
}

// Typed from 00c56680
pub fn sphere(e: &mut Engine, radius: f32, segments: u16, rings: u16, color: u32) -> u32 {
    let radius = radius.to_bits();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xac)
    );
    let node = if block != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0)
        )
        .addr()
    } else {
        0
    };
    name_object(e, node, SPHERE_NAME);
    let one = one_bits();
    let pi = e.mem.u32(PI);
    let phi_step = x87_store32(x87_div(x87_m32(pi), f64::from(rings)));
    let full_turn = x87_mul(x87_load32(pi), e.mem.f64(TWO));
    let theta_step = x87_store32(x87_div(full_turn, f64::from(segments)));
    let u_step = x87_store32(x87_div(1.0, f64::from(segments)));
    let v_step = x87_store32(x87_div(1.0, f64::from(rings)));
    let cap = u32::from(segments).wrapping_mul(2).wrapping_add(2);
    let caps = sphere_arrays(e, cap, color);
    let triangles = allocate(e, array_bytes(u32::from(segments).wrapping_mul(6), 2));
    let half = x87_quiet_bits(e.mem.u32(HALF));
    let mut index = 0u16;
    let mut count = 0u16;
    let mut first = index;
    caps.pole(e, index, mul32(radius, one), one, color, [half, 0]);
    index = index.wrapping_add(1);
    let mut u = 0u32;
    let v = x87_quiet_bits(v_step);
    let mut i = 0u32;
    while i < u32::from(segments) {
        let theta = x87_store32(x87_mul(f64::from(i), x87_m32(theta_step)));
        let direction = sphere_direction(e, theta, phi_step, one);
        caps.put(
            e,
            index,
            direction,
            radius,
            one,
            color,
            [x87_quiet_bits(u), v],
        );
        index = index.wrapping_add(1);
        u = add32(u, u_step);
        if i > 0 {
            push_triangle(
                e,
                triangles,
                &mut count,
                [first, index.wrapping_sub(2), index.wrapping_sub(1)],
            );
        }
        i += 1;
    }
    push_triangle(
        e,
        triangles,
        &mut count,
        [first, index.wrapping_sub(1), first.wrapping_add(1)],
    );
    first = index;
    let bottom = x87_store32(x87_mul(x87_load32(one), -x87_load32(radius)));
    let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    caps.pole(e, index, bottom, minus_one, color, [half, one]);
    index = index.wrapping_add(1);
    let lower_phi = sub32(pi, phi_step);
    let mut u = one;
    let v = x87_store32(x87_sub(1.0, x87_load32(v_step)));
    let mut k = u32::from(segments);
    while k > 0 {
        let theta = azimuth(k, segments, theta_step);
        let direction = sphere_direction(e, theta, lower_phi, one);
        caps.put(
            e,
            index,
            direction,
            radius,
            one,
            color,
            [x87_quiet_bits(u), x87_quiet_bits(v)],
        );
        index = index.wrapping_add(1);
        u = sub32(u, u_step);
        if k != u32::from(segments) {
            push_triangle(
                e,
                triangles,
                &mut count,
                [first, index.wrapping_sub(2), index.wrapping_sub(1)],
            );
        }
        k -= 1;
    }
    push_triangle(
        e,
        triangles,
        &mut count,
        [first, index.wrapping_sub(1), first.wrapping_add(1)],
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let shape = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_4410,
            crate::nimain::tri_shape::construct_from_arrays(
                e,
                crate::word_as(block),
                crate::word_as(u32::from(index)),
                crate::word_as(caps.vertices),
                crate::word_as(caps.normals),
                crate::word_as(caps.colors),
                crate::word_as(caps.texture),
                1,
                0,
                crate::word_as(u32::from(count) / 3),
                crate::word_as(triangles)
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(shape, SHAPE_SLOT_E8, &args![]);
    e.vcall(node, NODE_ATTACH_CHILD, &args![shape, 1u32]);
    let mut v = 0u32;
    let bands = rings.wrapping_sub(2);
    let per_strip = segments.wrapping_mul(2).wrapping_add(2);
    let total = u32::from(bands).wrapping_mul(u32::from(per_strip));
    let band_arrays = sphere_arrays(e, total, color);
    let lengths = allocate(e, array_bytes(u32::from(bands), 2));
    let indices = allocate(e, array_bytes(total, 2));
    let mut index = 0u16;
    let mut band = 0u32;
    while band < u32::from(bands) {
        let phi = x87_store32(x87_mul(f64::from(band.wrapping_add(1)), x87_m32(phi_step)));
        let mut u = 0u32;
        let mut segment = 0u32;
        while segment <= u32::from(segments) {
            let theta = azimuth(segment, segments, theta_step);
            let direction = sphere_direction(e, theta, phi, one);
            band_arrays.put(
                e,
                index,
                direction,
                radius,
                one,
                color,
                [x87_quiet_bits(u), x87_quiet_bits(v)],
            );
            e.mem
                .set_u16(indices.wrapping_add(u32::from(index) * 2), index);
            index = index.wrapping_add(1);
            let next_phi = add32(phi_step, phi);
            let direction = sphere_direction(e, theta, next_phi, one);
            band_arrays.put(
                e,
                index,
                direction,
                radius,
                one,
                color,
                [x87_quiet_bits(u), add32(v_step, v)],
            );
            e.mem
                .set_u16(indices.wrapping_add(u32::from(index) * 2), index);
            index = index.wrapping_add(1);
            u = add32(u, u_step);
            segment += 1;
        }
        v = add32(v, v_step);
        e.mem.set_u16(lengths.wrapping_add(band * 2), per_strip);
        band += 1;
    }
    let strip_triangles = u32::from(bands).wrapping_mul(u32::from(segments) << 1);
    let strips = new_strips(
        e,
        u32::from(index),
        band_arrays.vertices,
        band_arrays.normals,
        band_arrays.colors,
        band_arrays.texture,
        1,
        strip_triangles,
        u32::from(bands),
        lengths,
        indices,
    );
    e.vcall(strips, SHAPE_SLOT_E8, &args![]);
    e.vcall(node, NODE_ATTACH_CHILD, &args![strips, 1u32]);
    node
}

const ZERO_POINT: u32 = 0x011f_426c;
const QUAD_NORMAL: u32 = 0x011a_9484;
const SLOT_AFTER_CONSTRUCTION: u32 = 0xe8;

// Typed from 00c55360
pub fn square(e: &mut Engine, half: f32, center: Ptr, color: Ptr) -> u32 {
    let center = if center.is_null() {
        ZERO_POINT
    } else {
        center.addr()
    };
    let center_x = e.mem.u32(center);
    let center_y = e.mem.u32(center + 4);
    let vertices = allocate(e, 0x30);
    let normals = allocate(e, 0x30);
    let colors = if color.is_null() {
        0
    } else {
        let block = allocate(e, 0x40);
        if block != 0 {
            for k in 0..0x10u32 {
                e.mem.set_f32(block + 4 * k, 0.0);
            }
        }
        block
    };
    let coordinates = allocate(e, 0x20);
    let indices = allocate(e, 0xc);
    let h = x87_load32(half.to_bits());
    let minus = |coordinate: u32| x87_store32(x87_sub(x87_m32(coordinate), h));
    let plus = |coordinate: u32| x87_store32(x87_add(h, x87_m32(coordinate)));
    let corners = [
        (minus(center_x), plus(center_y), 0.0f32, 0.0f32),
        (plus(center_x), plus(center_y), 1.0, 0.0),
        (minus(center_x), minus(center_y), 0.0, 1.0),
        (plus(center_x), minus(center_y), 1.0, 1.0),
    ];
    for (i, (x, y, u, v)) in (0..).zip(&corners) {
        let vertex = vertices + 0xc * i;
        e.mem.set_u32(vertex, *x);
        e.mem.set_u32(vertex + 4, *y);
        e.mem.set_f32(vertex + 8, 0.0);
        for k in 0..3u32 {
            let word = e.mem.u32(QUAD_NORMAL + 4 * k);
            e.mem.set_u32(normals + 0xc * i + 4 * k, word);
        }
        if !color.is_null() {
            for k in 0..4u32 {
                let word = e.mem.u32(color.addr() + 4 * k);
                e.mem.set_u32(colors + 0x10 * i + 4 * k, word);
            }
        }
        e.mem.set_f32(coordinates + 8 * i, *u);
        e.mem.set_f32(coordinates + 8 * i + 4, *v);
    }
    for (k, index) in (0..).zip(&[0u16, 1, 2, 2, 1, 3]) {
        e.mem.set_u16(indices + 2 * k, *index);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let shape = if block == 0 {
        0
    } else {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_4410,
            crate::nimain::tri_shape::construct_from_arrays(
                e,
                crate::word_as(block),
                4,
                crate::word_as(vertices),
                crate::word_as(normals),
                crate::word_as(colors),
                crate::word_as(coordinates),
                0,
                0,
                2,
                crate::word_as(indices)
            )
        )
        .addr()
    };
    e.vcall(shape, SLOT_AFTER_CONSTRUCTION, &args![]);
    shape
}

const MULTI_TARGET_EMITTER_VTABLE: u32 = 0x010c_2d54;
// Typed from 00c5c3c0
pub fn emitter(e: &mut Engine, this: Ptr, base_argument: u32, word: u32, count: u16) -> Ptr {
    typed_call!(
        crate::particles::FAMILY,
        0x00c1_c280,
        crate::particles::emitter_ctlr_ops::construct_named(
            e,
            crate::word_as(this),
            crate::word_as(base_argument)
        )
    );
    e.mem.set_u32(this.addr(), MULTI_TARGET_EMITTER_VTABLE);
    e.mem.set_u32(this.addr() + 0x5c, word);
    e.mem.set_u16(this.addr() + 0x60, count);
    this
}
