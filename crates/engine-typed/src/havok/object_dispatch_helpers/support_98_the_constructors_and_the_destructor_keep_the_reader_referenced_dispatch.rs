use engine_core::prelude::*;
const SLOT_READ: u32 = 0x10;

const SLOT_REWIND_TO_MARK: u32 = 0x20;

const SLOT_SET_MARK: u32 = 0x1c;

const SLOT_SKIP: u32 = 0x14;

fn is_white_space(byte: u8) -> bool {
    byte == b' ' || byte == b'\t' || byte == b'\r' || byte == b'\n'
}

// Typed from 00dcc1b0
pub fn leading_white_space_is_skipped_up_to_the_first_other_byte(e: &mut Engine, reader: u32) {
    e.with_stack(0x40, |e, buffer| {
        let buffer = buffer.addr();
        e.vcall(reader, SLOT_SET_MARK, &args![0x40u32]);
        let mut count = e.vcall(reader, SLOT_READ, &args![buffer, 0x40u32]).i32();
        if count == 0 {
            return;
        }
        loop {
            if count > 0 {
                let mut index = 0;
                while index < count {
                    if !is_white_space(e.mem.u8(buffer + index as u32)) {
                        e.vcall(reader, SLOT_REWIND_TO_MARK, &args![]);
                        e.vcall(reader, SLOT_SKIP, &args![index as u32]);
                        return;
                    }
                    index += 1;
                }
            }
            e.vcall(reader, SLOT_SET_MARK, &args![0x40u32]);
            count = e.vcall(reader, SLOT_READ, &args![buffer, 0x40u32]).i32();
            if count == 0 {
                return;
            }
        }
    });
}
