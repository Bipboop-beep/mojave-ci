use super::HkDebugDisplay;
use engine_core::prelude::*;

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

// Typed from 00c98b60
pub fn the_axes_cross_runs_a_line_through_the_centre_along_each_axis(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    centre: u32,
    size: f32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x80, |e, block| {
        let frame = (block.addr() + 0xf) & !0xf;
        let (axis_at, minus_at, plus_at) = (frame + 0x10, frame + 0x30, frame + 0x40);
        for lane in 0..3u32 {
            store_vec(e, axis_at, [0.0; 4]);
            e.mem.set_f32(axis_at + 4 * lane, x87_quiet(size));
            let a = load_vec(e, centre);
            let axis = load_vec(e, axis_at);
            store_vec(e, plus_at, zip_with(a, axis, |x, y| x + y));
            store_vec(e, minus_at, zip_with(a, axis, |x, y| x - y));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_86c0,
                crate::havok::display_streams::hk_debug_display_display_line(
                    e,
                    crate::word_as(this),
                    crate::word_as(plus_at),
                    crate::word_as(minus_at),
                    crate::word_as(colour),
                    crate::word_as(id_a),
                    crate::word_as(id_b)
                )
            );
        }
    });
}

// Typed from 00c99590
pub fn removing_the_last_handler_just_lowers_the_count(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    handler: u32,
) {
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let count = e.get(this, HkDebugDisplay::handlerCount);
    if count > 0 {
        let handlers = e.get(this, HkDebugDisplay::handlers).addr();
        let mut index = 0i32;
        loop {
            if e.mem
                .u32(handlers.wrapping_add((index as u32).wrapping_mul(4)))
                == handler
            {
                let new_count = e.get(this, HkDebugDisplay::handlerCount).wrapping_sub(1);
                e.set(this, HkDebugDisplay::handlerCount, new_count);
                if new_count != index {
                    let handlers = e.get(this, HkDebugDisplay::handlers).addr();
                    let last = e
                        .mem
                        .u32(handlers.wrapping_add((new_count as u32).wrapping_mul(4)));
                    e.mem
                        .set_u32(handlers.wrapping_add((index as u32).wrapping_mul(4)), last);
                }
                break;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    let lock = e.get(this, HkDebugDisplay::lock).addr();
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
}

type Vec4 = [f32; 4];

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
