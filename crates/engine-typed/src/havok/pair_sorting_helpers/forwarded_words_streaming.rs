use engine_core::prelude::*;
// Typed from 00d27200
pub fn forward_inner_arguments(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0] + 24);
    e.vcall(receiver, 16, &words[1..])
}
