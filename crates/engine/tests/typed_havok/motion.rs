use engine_core::Engine;
pub(crate) fn set_position(e: &mut Engine, proxy: u32, vector: u32) {
    const SHAPE_PHANTOM: u32 = 0x30;
    const MOTION_STATE: u32 = 0x18;
    const TRANSLATION: u32 = 0x30;
    // Through the position that 00c9e990 stores at +0xe0.
    const PHANTOM_SIZE: u32 = 0xf0;
    let phantom = e.mem.alloc(PHANTOM_SIZE);
    e.mem.set_u32(proxy + SHAPE_PHANTOM, phantom);
    e.mem
        .set_u32(phantom + MOTION_STATE, vector.wrapping_sub(TRANSLATION));
    const SET_SHAPE: u32 = 0xc;
    let table = e.mem.alloc(SET_SHAPE + 4);
    e.mem.set_u32(phantom, table);
    e.mem.set_u32(table + SET_SHAPE, table);
    e.register(table, |_, _| Default::default());
}
