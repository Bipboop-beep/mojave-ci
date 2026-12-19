use engine_core::prelude::*;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

// Typed from 00dd92f0
pub fn the_function_of_an_entry_is_called_with_the_argument(
    e: &mut Engine,
    this: u32,
    index: u32,
    argument: u32,
) -> u32 {
    let section = e.mem.u32(this + 0x18);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let table = e.mem.u32(this + 0xc);
    let function = e.mem.u32(table.wrapping_add(index.wrapping_mul(0xc)) + 4);
    let result = e.call(function, &args![argument]).u32();
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    result
}
