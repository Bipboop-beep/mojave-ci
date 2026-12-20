//! Radial image construction and annular hit testing.
use engine_core::prelude::*;

const RADIAL_TILE_VTABLE: u32 = 0x0109_5750;

// Typed from 00a21660
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_b5d0,
        crate::interface::lifecycle::tile_image_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), RADIAL_TILE_VTABLE);
    this
}

// Typed from 00a21690
pub fn destroy(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.set_u32(this.addr(), RADIAL_TILE_VTABLE);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_b6c0,
        crate::interface::methods::tile_image_destruct(
            e,
            crate::word_as(this)
        );
        registers this
    )
    .u32()
}

const STRING_FORMAT: u32 = 0x0040_6f60;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ANGLE_LEFT_FLOAT: u32 = 0x0107_1e28;
const ANGLE_RIGHT_FLOAT: u32 = 0x0107_1e2c;
const HALF_TURN_DOUBLE: u32 = 0x0107_1e60;
const FULL_TURN_DOUBLE: u32 = 0x0109_57a0;
const MAGNITUDE_FORMAT: u32 = 0x0109_5778;
const MENUS_ROOT_WIDTH_VALUE: u32 = 0xfb1;

fn tile_float(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    x87_store32(
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(this),
                crate::word_as(id)
            );
            registers this, id
        )
        .st0,
    )
}

// Typed from 00a216b0
pub fn contains(e: &mut Engine, this: Ptr, x: f32, y: f32) -> bool {
    let centre_x = tile_float(e, this, 0x1004);
    let centre_y = tile_float(e, this, 0x1005);
    let angle_min = tile_float(e, this, 0x1006);
    let angle_max = tile_float(e, this, 0x1007);
    let distance_min = tile_float(e, this, 0x1008);
    let distance_max = tile_float(e, this, 0x1009);
    let zero = e.global::<f64>(ZERO_DOUBLE);
    let mut scale = x87_store32(
        typed_call!(
            crate::interface::FAMILY,
            0x0070_6e40,
            crate::interface::interface_cpp_p2::interface_get_real_screen_width(
                e
            );
            registers
        )
        .st0,
    );
    if x87_load32(scale) == zero {
        scale = 1.0f32.to_bits();
    }
    let root = typed_call!(
        crate::interface::FAMILY,
        0x0070_6cd0,
        crate::interface::interface_cpp_p2::interface_get_menus_root(e)
    );
    if root != 0 {
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0f30,
            crate::dispatch::tile::get_value(
                e,
                crate::word_as(root),
                crate::word_as(MENUS_ROOT_WIDTH_VALUE)
            )
        )
        .addr();
        if value != 0 {
            let width = x87_load32(e.mem.u32(value.wrapping_add(8)));
            scale = x87_store32(x87_div(width, x87_m32(scale)));
        } else {
            scale = 1.0f32.to_bits();
        }
    } else {
        scale = 1.0f32.to_bits();
    }
    let mut x = x87_store32(x87_mul(x87_load32(x.to_bits()), x87_m32(scale)));
    let mut y = x87_store32(x87_mul(x87_load32(y.to_bits()), x87_m32(scale)));
    x = x87_store32(x87_sub(x87_load32(x), x87_m32(centre_x)));
    y = x87_store32(x87_sub(x87_load32(y), x87_m32(centre_y)));
    let mut angle;
    if x87_load32(y) == zero {
        let fx = x87_load32(x);
        angle = if fx > zero {
            x87_quiet_bits(e.global::<u32>(ANGLE_RIGHT_FLOAT))
        } else {
            x87_quiet_bits(e.global::<u32>(ANGLE_LEFT_FLOAT))
        };
    } else {
        let ratio = x87_store32(x87_div(-x87_load32(x), x87_load32(y)));
        let r = typed_call!(crate::crt::FAMILY, 0x00ec_9010, crate::crt::math_a::atan(e, x87_load32(ratio)); registers x87_load32(ratio)).st0;
        angle = x87_quiet_bits(x87_store32(r));
    }
    if x87_load32(y) > zero {
        let turn = f64::from_bits(e.global::<u64>(HALF_TURN_DOUBLE));
        angle = x87_store32(x87_add(x87_load32(angle), turn));
    }
    if x87_load32(x) < zero && x87_load32(y) < zero {
        let turn = f64::from_bits(e.global::<u64>(FULL_TURN_DOUBLE));
        angle = x87_store32(x87_add(x87_load32(angle), turn));
    }
    if x87_load32(angle).partial_cmp(&x87_load32(angle_min)) == Some(std::cmp::Ordering::Less)
        || x87_load32(angle).is_nan()
        || x87_load32(angle_min).is_nan()
    {
        return false;
    }
    if x87_load32(angle_max).partial_cmp(&x87_load32(angle)) == Some(std::cmp::Ordering::Less)
        || x87_load32(angle_max).is_nan()
        || x87_load32(angle).is_nan()
    {
        return false;
    }
    let yy = x87_mul(x87_load32(y), x87_m32(y));
    let xx = x87_mul(x87_load32(x), x87_m32(x));
    let squared = x87_store32(x87_add(yy, xx));
    let r = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6054,
        crate::crt::math::sqrt(
            e,
            x87_load32(squared)
        );
        registers x87_load32(squared)
    )
    .st0;
    let magnitude = x87_quiet_bits(x87_store32(r));
    e.with_stack(8, |e, text| {
        e.mem.set_u32(text.addr(), 0);
        e.mem.set_u16(text.addr().wrapping_add(4), 0);
        e.mem.set_u16(text.addr().wrapping_add(6), 0);
        e.call(
            STRING_FORMAT,
            &args![
                text,
                MAGNITUDE_FORMAT,
                x87_load32(x),
                x87_load32(y),
                x87_load32(magnitude)
            ],
        );
        let message = e.mem.u32(text.addr());
        e.call(PRINT_MESSAGE, &args![message]);
        let inside = x87_load32(magnitude) >= x87_load32(distance_min)
            && x87_load32(distance_max) >= x87_load32(magnitude);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(e, crate::word_as(text), Ptr::new(0), 0)
        );
        inside
    })
}
