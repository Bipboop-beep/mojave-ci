//! Differential tests for batch `unplaced-a-004` (98 functions across
//! `engine_typed::forms::unplaced_a_004` and `engine_typed::scene::unplaced_a_004`).

#[path = "typed_forms/chunks.rs"]
mod chunks;
#[path = "typed_unplaced_a_004/forms.rs"]
mod forms;
#[path = "typed_unplaced_a_004/scene.rs"]
mod scene;

#[path = "speedtree/trig_fixture.rs"]
mod trig_fixture;

use engine_core::Engine;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const FILL: u32 = 0x6b6b_6b6b;

fn patterned(e: &mut Engine, size: u32) -> u32 {
    let aligned = (size.max(4) + 3) & !3;
    let ptr = e.mem.alloc(aligned);
    for off in (0..aligned).step_by(4) {
        e.mem.set_u32(ptr + off, FILL);
    }
    ptr
}

fn map_page(e: &mut Engine, addr: u32) {
    e.map(addr & !0xfff, 0x1000);
}
