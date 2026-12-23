use engine_core::prelude::*;
// Typed from 00e22470
pub fn supporting_vertex(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0] + 4);
    e.vcall(receiver, 8, &words[1..])
}
