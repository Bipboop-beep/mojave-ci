//! BSShader: menu unpack.
use super::FAMILY;
use engine_core::prelude::*;

const RECTANGLE_COUNT_011AE5E2: u32 = 0x011a_e5e2;

const REBUILD_FLAG_011AE5D4: u32 = 0x011a_e5d4;

const RECTANGLES_011AE5DC: u32 = 0x011a_e5dc;

const DEFAULT_PARAMETER_01202410: u32 = 0x0120_2410;

const HOLDER_011F91AC: u32 = 0x011f_91ac;

const RENDERER_011F4748: u32 = 0x011f_4748;

const OFFSET_X_012007D0: u32 = 0x0120_07d0;

const OFFSET_Y_012007D4: u32 = 0x0120_07d4;

const ASPECT_01021790: u32 = 0x0102_1790;

const WIDTH_0106E960: u32 = 0x0106_e960;

const HEIGHT_0106E7F8: u32 = 0x0106_e7f8;

const TWO_01011590: u32 = 0x0101_1590;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const GEOMETRY_NAME_010B9D04: u32 = 0x010b_9d04;

const NULL_NAME_0109B220: u32 = 0x0109_b220;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MAKE_FIXED_STRING: u32 = 0x00a5_b690;
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

fn load_unsigned(e: &Engine, value: u32) -> f64 {
    let loaded = f64::from(value.cast_signed());
    if (value.cast_signed()) < 0 {
        x87_add(loaded, x87_m32(e.mem.u32(TWO_TO_32_01099378)))
    } else {
        loaded
    }
}

fn target_size(e: &mut Engine, source: u32, offset: u32) -> u32 {
    let target = e.vcall(source, 0xc8, &args![]).u32();
    if target == 0 {
        return 0;
    }
    let size = e.vcall(target, 0xb0, &args![0u32]).u32();
    if size == 0 {
        return 0;
    }
    e.mem.u32(size + offset)
}

fn new_screen_elements(e: &mut Engine) -> u32 {
    let elements = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    if elements == 0 {
        return 0;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x70)
    );
    let data = if block != 0 {
        typed_call!(crate::nimain::FAMILY, 0x00a8_81e0, crate::nimain::screen_elements_data::construct(e, crate::word_as(block), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(4u32), crate::word_as(1u32), crate::word_as(2u32), crate::word_as(1u32)); words block, 0u32, 0u32, 1u32, 1u32, 1u32, 4u32, 1u32, 2u32, 1u32).addr()
    } else {
        0
    };
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7810,
        crate::nimain::screen_elements::construct(
            e,
            crate::word_as(elements),
            crate::word_as(data)
        )
    )
    .addr()
}

fn build_rectangle(e: &mut Engine, elements: u32, source: u32, index: u32) {
    let width = target_size(e, source, 8);
    let height = target_size(e, source, 0xc);
    let ratio = x87_store32(x87_div(load_unsigned(e, width), load_unsigned(e, height)));
    let data = e.mem.u32(elements + 0xb8);
    let aspect = x87_store32(x87_div(x87_load32(ratio), e.mem.f64(ASPECT_01021790)));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7ae0,
        crate::nimain::screen_elements_data::insert(e, crate::word_as(data), 4, 0, 0)
    );
    let fw = x87_mul(x87_load32(aspect), e.mem.f64(WIDTH_0106E960));
    let rectangles = e.mem.u32(RECTANGLES_011AE5DC);
    let record = e.mem.u32(rectangles.wrapping_add(index.wrapping_mul(4)));
    let field = |e: &Engine, offset: u32| e.mem.u32(record.wrapping_add(offset));
    let screen_height: f64 = e.mem.f64(HEIGHT_0106E7F8);
    let a = x87_store32(x87_div(x87_load32(field(e, 0x10)), fw));
    let b = x87_store32(x87_div(x87_load32(field(e, 0x14)), screen_height));
    let c = x87_store32(x87_div(x87_load32(field(e, 8)), fw));
    let d = x87_store32(x87_div(x87_load32(field(e, 0xc)), screen_height));
    let u0 = x87_store32(x87_div(x87_load32(field(e, 0)), fw));
    let v0 = x87_store32(x87_div(x87_m32(field(e, 4)), screen_height));
    let two: f64 = e.mem.f64(TWO_01011590);
    let x = x87_sub(x87_mul(x87_load32(a), two), 1.0);
    let x = x87_store32(x87_add(x, x87_load32(e.mem.u32(OFFSET_X_012007D0))));
    let y = x87_sub(1.0, x87_mul(x87_load32(b), two));
    let y = x87_store32(x87_sub(y, x87_load32(e.mem.u32(OFFSET_Y_012007D4))));
    let c_loaded = x87_load32(c);
    let w = x87_store32(x87_mul(c_loaded, two));
    let d_loaded = x87_load32(d);
    let h = x87_store32(x87_mul(two, -d_loaded));
    let u1 = x87_store32(x87_add(c_loaded, x87_m32(u0)));
    let v1 = x87_store32(x87_add(d_loaded, x87_m32(v0)));
    let q = x87_quiet_bits;
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8020,
        crate::nimain::screen_elements_data::set_rectangle(
            e,
            crate::word_as(data),
            crate::word_as(index),
            crate::word_as(q(x)),
            crate::word_as(q(y)),
            crate::word_as(q(w)),
            crate::word_as(q(h))
        )
    );
    let data = e.mem.u32(elements + 0xb8);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7900,
        crate::nimain::screen_elements_data::update_bound(e, crate::word_as(data))
    );
    let data = e.mem.u32(elements + 0xb8);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8130,
        crate::nimain::screen_elements_data::set_textures(
            e,
            crate::word_as(data),
            crate::word_as(index),
            0,
            crate::word_as(q(u0)),
            crate::word_as(q(v0)),
            crate::word_as(q(u1)),
            crate::word_as(q(v1))
        )
    );
    let data = e.mem.u32(elements + 0xb8);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_7050,
        crate::nimain::geometry_data::set_consistency(e, crate::word_as(data), 0)
    );
    e.with_stack(4, |e, handle| {
        let name = e
            .call(MAKE_FIXED_STRING, &args![GEOMETRY_NAME_010B9D04])
            .u32();
        e.mem.set_u32(handle.addr(), name);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(
                e,
                crate::word_as(elements),
                crate::word_as(handle)
            )
        );
        let name = e.mem.u32(handle.addr());
        if name != e.mem.u32(NULL_NAME_0109B220) {
            e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
    });
}
// Typed from 00bb7530
pub fn render(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    source: u32,
    parameter: u32,
    _unused_4: u32,
) {
    let base = this.addr();
    if e.mem.u16(RECTANGLE_COUNT_011AE5E2) == 0 {
        return;
    }
    let parameter = if parameter != 0 {
        parameter
    } else {
        DEFAULT_PARAMETER_01202410
    };
    if e.mem.u8(REBUILD_FLAG_011AE5D4) != 0 {
        let texture_holder = e.mem.u32(e.mem.u32(base + 0x2c));
        let held = typed_call!(
            crate::scene::FAMILY,
            0x00ba_3770,
            crate::scene::frame::rendered_texture_of(e, crate::word_as(texture_holder))
        );
        if held != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![held + 4]);
        }
        let slot = e.mem.u32(HOLDER_011F91AC).wrapping_add(0x200);
        let old = e.mem.u32(slot);
        if old != 0 {
            release(e, old);
            e.mem.set_u32(slot, 0);
        }
        let elements = new_screen_elements(e);
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(RECTANGLE_COUNT_011AE5E2)) {
            build_rectangle(e, elements, source, index);
            index += 1;
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(elements))
        );
        e.with_stack(0xc, |e, update| {
            e.mem.set_u32(update.addr(), x87_store32(0.0));
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(elements), crate::word_as(update))
            );
        });
        e.mem
            .set_u32(elements.wrapping_add(0xc0), base.wrapping_sub(0x6c));
        let slot = e.mem.u32(HOLDER_011F91AC).wrapping_add(0x200);
        let old = e.mem.u32(slot);
        if old != elements {
            if old != 0 {
                release(e, old);
            }
            e.mem.set_u32(slot, elements);
            e.call(INTERLOCKED_INCREMENT, &args![elements.wrapping_add(4)]);
        }
        if held != 0 {
            release(e, held);
        }
    }
    let elements = e.mem.u32(e.mem.u32(HOLDER_011F91AC).wrapping_add(0x200));
    let shader = base.wrapping_sub(0x6c);
    e.vcall(shader, 0x50, &args![elements]);
    e.vcall(shader, 0x148, &args![parameter]);
    typed_call!(
        FAMILY,
        0x00c0_3c80,
        crate::shader::image_space::set_vs_constants(e, crate::word_as(shader))
    );
    let renderer = e.mem.u32(RENDERER_011F4748);
    let mode = e.mem.u32(renderer + 0x200);
    if (mode == 1 || mode == 2) && e.mem.u8(renderer + 0x208) == 1 {
        e.with_stack(0x10, |e, floats| {
            for (i, value) in [0.0f64, 1.0, 1.0, 0.0].into_iter().enumerate() {
                e.mem.set_u32(
                    floats.addr() + 4 * u32::try_from(i).unwrap(),
                    x87_store32(value),
                );
            }
            e.vcall(renderer, 0x190, &args![floats]);
        });
    }
    let renderer = e.mem.u32(RENDERER_011F4748);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7790,
        crate::nimain::screen_elements::draw(e, crate::word_as(elements), crate::word_as(renderer))
    );
    e.mem.set_u8(REBUILD_FLAG_011AE5D4, 0);
}
