use super::HkDebugDisplay;
use engine_core::prelude::*;
type Vec4 = [f32; 4];

const SLOT_DISPLAY_LINE: u32 = 0x24;

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

// Typed from 00c98820
pub fn the_offset_line_draws_from_the_start_to_the_sum_without_the_lock(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    start: u32,
    offset: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x40, |e, block| {
        let sum_at = (block.addr() + 0xf) & !0xf;
        let sum = zip_with(load_vec(e, start), load_vec(e, offset), |a, b| a + b);
        store_vec(e, sum_at, sum);
        let mut index = 0i32;
        while e.get(this, HkDebugDisplay::handlerCount) > index {
            let handlers = e.get(this, HkDebugDisplay::handlers).addr();
            let handler = e
                .mem
                .u32(handlers.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(
                handler,
                SLOT_DISPLAY_LINE,
                &args![start, sum_at, colour, id_a, id_b],
            );
            index = index.wrapping_add(1);
        }
    });
}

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
