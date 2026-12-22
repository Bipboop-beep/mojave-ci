use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
const ISALNUM: u32 = 0x00ec_89e9;
const TEXT_LINE_TOO_LONG: u32 = 0x0103_7620;

/// Reads a word of a structure the exe addresses as `base + offset`.
fn word_at(e: &Engine, base: u32, offset: u32) -> u32 {
    e.mem.u32(base.wrapping_add(offset))
}

// Typed from 005af3f0
/// `ScriptCompiler::GetNextLine`: the next line of a script without its comment and outer blanks. Gives the bytes it
/// read.
pub fn script_compiler_get_next_line(e: &mut Engine, data: Ptr, line: Ptr) -> u32 {
    let base = data.addr();
    let line = line.addr();
    // Seam 005AF3F0 (words: the compile data, the line): answered, xNVSE's own line reader ran in
    // place of this one (its `PatchGameCommandParser`), the answer the bytes it read.
    if let Some(read) = e.site(0x005a_f3f0, &[base, line]) {
        return read;
    }
    let start = word_at(e, base, 0).wrapping_add(word_at(e, base, 4));
    let mut read = 0u32;
    let mut skipping = true;
    loop {
        let mut c = e.mem.u8(start.wrapping_add(read));
        read = read.wrapping_add(1);
        let at_end = if c == 0 {
            true
        } else if c == 0xd || c == 0x3b {
            if c == 0x3b {
                while c != 0 && c != 0xa {
                    c = e.mem.u8(start.wrapping_add(read));
                    read = read.wrapping_add(1);
                }
            }
            if c != 0 && e.mem.i8(start.wrapping_add(read)) == 0xa {
                read = read.wrapping_add(1);
            }
            true
        } else {
            false
        };
        if at_end {
            if !skipping {
                loop {
                    let size = word_at(e, line, 0x204);
                    if size == 0 {
                        break;
                    }
                    let last = e.mem.i8(line.wrapping_add(size).wrapping_add(3));
                    if last != 0x20 && last != 0x9 {
                        break;
                    }
                    let size = size.wrapping_sub(1);
                    e.mem.set_u32(line.wrapping_add(0x204), size);
                    e.mem.set_u8(line.wrapping_add(size).wrapping_add(4), 0);
                }
                let size = word_at(e, line, 0x204);
                if size != 0 {
                    e.mem.set_u8(line.wrapping_add(size).wrapping_add(4), 0);
                    return read;
                }
            } else if c == 0 {
                return 0;
            }
            let number = e.mem.u32(line).wrapping_add(1);
            e.mem.set_u32(line, number);
            e.mem.set_u32(line.wrapping_add(0x204), 0);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(line.wrapping_add(4)),
                    crate::word_as(0u32),
                    crate::word_as(0x200u32)
                )
            );
            continue;
        }
        if word_at(e, line, 0x204).wrapping_add(1) >= 0x200 {
            e.call(0x005a_ea90, &args![data, TEXT_LINE_TOO_LONG, 0x200u32]);
            e.mem.set_u32(line.wrapping_add(0x418), 0x10);
            return 0;
        }
        if e.call(ISALNUM, &args![u32::from(c)]).u32() != 0 || c == 0x22 {
            skipping = false;
        }
        if !skipping {
            let size = word_at(e, line, 0x204);
            e.mem.set_u8(line.wrapping_add(size).wrapping_add(4), c);
            e.mem
                .set_u32(line.wrapping_add(0x204), size.wrapping_add(1));
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x005a_f3f0, script_compiler_get_next_line(Ptr, Ptr) -> u32)]
}
