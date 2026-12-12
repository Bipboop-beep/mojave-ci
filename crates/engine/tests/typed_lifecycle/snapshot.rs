use super::WORD;
use engine_core::Engine;

pub(super) fn witness(e: &mut Engine, regions: &[(u32, u32)]) {
    for &(p, bytes) in regions {
        let snapshot = e.mem.alloc(bytes);
        for offset in (0..bytes).step_by(WORD as usize) {
            e.mem.set_u32(snapshot + offset, e.mem.u32(p + offset));
        }
    }
}
