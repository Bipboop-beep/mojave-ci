use engine_core::prelude::*;
use crate::havok::counted_block_helpers::support_97_kind_4_with_the_flag_byte_makes_a_kind_6_record_and_queues_a_job_link::start_record;

// Typed from 00d96870
pub fn write_simulation_job(e: &mut Engine, ecx: u32, edx: u32, edi: u32) -> u32 {
    let record = start_record(e, edi, 4, 1, 0x30, edx);
    if record != 0 {
        let word = e.mem.u32(ecx.wrapping_add(0x68));
        let second = e.mem.u32(ecx.wrapping_add(0x4c));
        e.mem.set_u32(record + 0x24, second);
        let flag = e.mem.u8(ecx.wrapping_add(0x58));
        e.mem.set_u32(record + 0x20, word);
        e.mem.set_u8(record + 0x28, flag);
    }
    let value = e.mem.u32(ecx.wrapping_add(0x6c));
    e.mem.set_u32(ecx, value);
    e.mem.set_u32(edi, 0);
    e.mem.set_u8(edi.wrapping_add(0x12), 1);
    value
}
