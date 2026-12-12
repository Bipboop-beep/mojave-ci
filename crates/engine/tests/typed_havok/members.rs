use engine_core::{Engine, Ret};
pub(super) fn reference_calls(e: &mut Engine) {
    const LOCK: u32 = 0x00c9_0490;
    const UNLOCK: u32 = 0x00c9_04e0;
    const INCREMENT: u32 = 0x00c9_0510;
    const DECREMENT: u32 = 0x00c9_05b0;
    for address in [LOCK, UNLOCK, INCREMENT, DECREMENT] {
        e.register(address, |_, _| Ret::default());
    }
}

pub(super) fn copy_members(e: &mut Engine) {
    const NI_OBJECT_COPY_MEMBERS: u32 = 0x00a5_d450;
    e.register(NI_OBJECT_COPY_MEMBERS, |_, _| Ret::default());
}

pub(super) fn clone_receiver(e: &mut Engine, source: u32) -> u32 {
    const SET_CINFO: u32 = 0xb0;
    const POST_INIT: u32 = 0xa4;
    const CALL: u32 = 0x00ff_ab00;
    let table = e.mem.alloc(SET_CINFO + 4);
    let clone = e.mem.alloc(0x40);
    e.mem.set_u32(clone, table);
    let source_table = e.mem.u32(source);
    for (vt, slot) in [(table, SET_CINFO), (source_table, POST_INIT)] {
        e.mem.set_u32(vt + slot, CALL + slot);
        e.register(CALL + slot, |_, _| Ret::default());
    }
    clone
}
