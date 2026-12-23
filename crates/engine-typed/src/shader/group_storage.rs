//! BSShader: group storage.
use engine_core::prelude::*;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const REF_OBJECT_VTABLE: u32 = 0x0101_dce4;

const REF_OBJECT_COUNT: u32 = 0x011f_4400;

const TEXTURE_EFFECT_DATA_VTABLE: u32 = 0x010a_e0c8;
fn clear_pointer(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0 {
        if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
        {
            e.vcall(object, 4, &args![]);
        }
        e.mem.set_u32(slot, 0);
    }
}
// Typed from 00b668b0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, REF_OBJECT_VTABLE);
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, TEXTURE_EFFECT_DATA_VTABLE);
    e.mem.set_u32(base.wrapping_add(8), 0);

    let zero = x87_store32(0.0);
    for offset in (0xcu32..=0x48).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), zero);
    }
    e.mem.set_u32(base.wrapping_add(0x6c), 0);
    clear_pointer(e, base.wrapping_add(8));
    for offset in (0xcu32..=0x48).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), zero);
    }
    e.mem.set_u32(base.wrapping_add(0x5c), 2);
    e.mem.set_u32(base.wrapping_add(0x4c), zero);
    e.mem.set_u32(base.wrapping_add(0x60), 1);
    e.mem.set_u32(base.wrapping_add(0x50), zero);
    e.mem.set_u32(base.wrapping_add(0x64), 1);
    e.mem.set_u32(base.wrapping_add(0x54), zero);
    e.mem.set_u32(base.wrapping_add(0x68), 3);
    e.mem.set_u32(base.wrapping_add(0x58), zero);
    clear_pointer(e, base.wrapping_add(0x6c));
    e.mem.set_u32(base.wrapping_add(0x70), 0);
    this
}
