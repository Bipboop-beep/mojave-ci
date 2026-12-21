use engine_core::prelude::*;
// Typed from 00ddca00
pub fn forward_handler_arguments(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0].wrapping_sub(8));
    e.vcall(receiver, 28, &words[1..])
}

// Typed from 00ddcab0
pub fn forward_with_process_id(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0].wrapping_sub(8));
    let mut args = words[1..].to_vec();
    args[2] = e.global::<u32>(0x0126_9cdc);
    e.vcall(receiver, 52, &args)
}

// Typed from 00ddcad0
pub fn forward_handler_slot_sixteen(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0].wrapping_sub(8));
    e.vcall(receiver, 64, &words[1..])
}

// Typed from 00ddcae0
pub fn forward_handler_slot_seventeen(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0].wrapping_sub(8));
    e.vcall(receiver, 68, &words[1..])
}
