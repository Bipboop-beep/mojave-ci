use engine_core::prelude::*;

const COMMAND_0: u8 = 0xc2;

const COMMAND_1: u8 = 0xc3;

const PROCESS_REGISTRY: u32 = 0x0126_9cd0;

// Typed from 00d60c10
pub fn hk_server_process_handler_consume_command(e: &mut Engine, this: u32, command: u8) {
    let slot = match command {
        COMMAND_0 => 0x14,
        COMMAND_1 => 0x18,
        _ => return,
    };
    let archive = e.mem.u32(this + 8);
    // The exe's frame (`SUB ESP,0x8`, one push) taken with the argument: the word read at +0x8
    // (00d60c2e / 00d60c68); the `isOk` byte at +0x7 for `0xc2` (00d60c72) and in the command's
    // own argument slot (+0x10, past the return address at +0xc) for `0xc3` (00d60c38).
    e.with_stack(0x14, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x10, u32::from(command));
        let value = frame + 8;
        let flag = if slot == 0x14 {
            frame + 7
        } else {
            frame + 0x10
        };
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(archive),crate::word_as(value),crate::word_as(4u32),crate::word_as(1u32)));
        let archive = e.mem.u32(this + 8);
        let ok_at = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_90e0, crate::havok::methods::hk_i_archive_is_ok(e, crate::word_as(archive), crate::word_as(flag)); registers archive, flag).u32();
        if e.mem.u8(ok_at) != 0 {
            let target = this.wrapping_sub(4);
            let read = e.mem.u32(value);
            e.vcall(target, slot, &args![read]);
        }
    });
}

// Typed from 00d60d80
pub fn registers_every_known_process_name_with_its_index(e: &mut Engine, this: u32) -> u32 {
    let registry = e.mem.u32(PROCESS_REGISTRY);
    let list = registry + 0xc;
    let target = this + 8;
    let mut index: u32 = 0;
    if e.mem.i32(list + 4) > 0 {
        let mut offset: u32 = 0;
        loop {
            let data = e.mem.u32(list);
            let name = e.mem.u32(data.wrapping_add(offset)) & 0xffff_fffe;
            e.vcall(target, 4, &args![name, index]);
            index += 1;
            offset = offset.wrapping_add(0xc);
            if (index as i32) >= e.mem.i32(list + 4) {
                break;
            }
        }
    }
    0
}
