use engine_core::prelude::*;
const MEMORY_MANAGER: u32 = 0x011f_6238;

const BASE_COPY_MEMBERS: u32 = 0x00a6_cfe0;

fn create_controller(e: &mut Engine) -> u32 {
    let controller = aligned_allocate(e, 0x70);
    e.call(BASE_CONSTRUCT, &args![controller]);
    e.mem.set_u32(controller, CONTROLLER_VTABLE);
    for lane in 0..4 {
        let word = e.mem.u32(DEFAULT_VECTOR + 4 * lane);
        e.mem.set_u32(controller + 0x40 + 4 * lane, word);
    }
    e.mem.set_u32(controller + 0x50, 0);
    controller
}

const BASE_CONSTRUCT: u32 = 0x00a6_d220;

const CONTROLLER_VTABLE: u32 = 0x010c_8a2c;

const DEFAULT_VECTOR: u32 = 0x0126_7e30;

fn aligned_allocate(e: &mut Engine, size: u32) -> u32 {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let distance = 0x10 - (block.to_le_bytes()[0] & 0xf);
    let aligned = block.wrapping_add(u32::from(distance));
    e.mem.set_u8(aligned.wrapping_sub(1), distance);
    aligned
}

const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

// Typed from 00cb96c0
pub fn bhk_force_controller_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    let clone = create_controller(e);
    e.call(BASE_COPY_MEMBERS, &args![this, clone, context]);
    for lane in 0..4 {
        let word = e.mem.u32(this.addr() + 0x40 + 4 * lane);
        e.mem.set_u32(clone + 0x40 + 4 * lane, word);
    }
    let time = x87_quiet_bits(e.mem.u32(this.addr() + 0x50));
    e.mem.set_u32(clone + 0x50, time);
    clone
}
