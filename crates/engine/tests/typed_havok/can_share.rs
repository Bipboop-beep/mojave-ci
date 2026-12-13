//! What bhkShape's CanShare (`00c84ec0`) reads: the other object's three floats at +0x10..+0x18
//! against the defaults at `011a9490`..`011a9498` (`00c84ec4`..`00c84ef8`).
use engine_core::Engine;

const DEFAULTS: u32 = 0x011a_9490;
const PAGE: u32 = 0x1000;
const FIRST: u32 = 0x10;
const LANES: u32 = 3;
const LANE: u32 = 4;
const DEFAULT: [f32; LANES as usize] = [1.0, 0.5, 0.25];

/// The defaults mapped, and an object whose three floats equal them when `same`, or differ in
/// the first.
pub(super) fn other(e: &mut Engine, same: bool) -> u32 {
    if !e.mem.is_mapped(DEFAULTS) {
        e.map(DEFAULTS & !(PAGE - 1), PAGE);
    }
    let other = e.mem.alloc(FIRST + LANE * LANES);
    for (lane, value) in (0..).zip(DEFAULT) {
        e.mem.set_f32(DEFAULTS + LANE * lane, value);
        e.mem.set_f32(other + FIRST + LANE * lane, value);
    }
    if !same {
        e.mem.set_f32(other + FIRST, -DEFAULT[0]);
    }
    other
}
