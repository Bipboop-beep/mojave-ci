use engine_core::prelude::*;

const GET_SYSTEM_TIME_AS_FILE_TIME_SLOT: u32 = 0x00fd_f184;
const GET_SYSTEM_TIME_AS_FILE_TIME: u32 = 0x0301_0300;
const FILE_TIME_TICKS_PER_SECOND: u64 = 10_000_000;
const FILE_TIME_OF_1970: u64 = 116_444_736_000_000_000;
#[allow(dead_code)]
pub const FLS_GETTER: u32 = 0x0e7f_0000;

/// The CRT finds `block` through the FLS getter stored in its TLS slot. A null block also
/// makes allocation fail, so `__getptd_noexit` returns no data.
#[allow(dead_code)]
pub fn thread_data(e: &mut Engine, block: u32) {
    const THREAD_GLOBALS: u32 = 0x011c_1000;
    const PAGE_SIZE: u32 = 0x1000;
    const GET_LAST_ERROR: u32 = 0x00fd_f094;
    const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const CALLOC_CRT: u32 = 0x00ed_0d24;
    e.map(THREAD_GLOBALS, PAGE_SIZE);
    e.register(GET_LAST_ERROR, |_, _| 0u32.into_ret());
    e.register(SET_LAST_ERROR, |_, _| 0u32.into_ret());
    e.register(TLS_GET_VALUE, |_, _| FLS_GETTER.into_ret());
    e.register_double(FLS_GETTER, move |_, _| block.into_ret());
    if block == 0 {
        e.register(CALLOC_CRT, |_, _| 0u32.into_ret());
    }
}

/// The clock reaches SpeedTree through the CRT's Windows import.
pub fn install_clock(e: &mut Engine, unix_seconds: fn(&Engine) -> u32) {
    e.map(0x00fd_f000, 0x1000);
    e.mem.set_u32(
        GET_SYSTEM_TIME_AS_FILE_TIME_SLOT,
        GET_SYSTEM_TIME_AS_FILE_TIME,
    );
    e.register_double(GET_SYSTEM_TIME_AS_FILE_TIME, move |e, a| {
        let ticks = u64::from(unix_seconds(e)) * FILE_TIME_TICKS_PER_SECOND + FILE_TIME_OF_1970;
        e.mem.set_u64(a[0], ticks);
        Ret::default()
    });
}

/// The constants and round-down control word of the CRT's real `floor`, with SSE2 disabled.
#[allow(dead_code)]
pub fn install_floor(e: &mut Engine) {
    const PAGE_SIZE: u32 = 0x1000;
    const FLOOR_CONTROL_WORD: u32 = 0x011c_2408;
    const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
    for page in [0x010f_1000, 0x011c_2000, 0x0127_0000] {
        e.map(page, PAGE_SIZE);
    }
    for (address, value) in [
        (0x010f_1f30, 1.0f64.to_bits()),
        (0x010f_1f40, 0x433),
        (0x010f_1f50, (-1.0f64).to_bits()),
        (0x010f_1f60, (-0.0f64).to_bits()),
        (0x010f_1f70, 0x7ff),
    ] {
        e.mem.set_u64(address, value);
    }
    e.mem.set_u32(FLOOR_CONTROL_WORD, 0x173f);
    e.mem.set_u32(SSE2_AVAILABLE, 0);
}

/// A single-byte C locale held by the thread and the global locale pointers.
#[allow(dead_code)]
pub fn c_locale(e: &mut Engine, block: u32) {
    const MBCINFO: u32 = 0x68;
    const LOCINFO: u32 = 0x6c;
    const CURRENT_MBCINFO: u32 = 0x011c_2218;
    const CURRENT_LOCINFO: u32 = 0x011c_23f8;
    const LOCALE_FLAGS: u32 = 0x0126_fdf8;
    const PAGE: u32 = 0x1000;
    e.map(block, PAGE);
    thread_data(e, block);
    let mb = e.mem.alloc(0x220);
    let loc = e.mem.alloc(0x100);
    e.map(CURRENT_MBCINFO, 4);
    e.map(LOCALE_FLAGS, 4);
    e.mem.set_u32(block + MBCINFO, mb);
    e.mem.set_u32(block + LOCINFO, loc);
    e.mem.set_u32(CURRENT_MBCINFO, mb);
    e.mem.set_u32(CURRENT_LOCINFO, loc);
    e.mem.set_u32(LOCALE_FLAGS, 3);
}

/// `fmod`'s descriptor (`011c18e0`) as the exe has it: the name, the argument count and flags at
/// +0xd, and the handler of each pair of argument classes from +0x10. Its page has to be mapped.
#[allow(dead_code)]
pub fn fmod_descriptor(e: &mut Engine) {
    const FMOD_DESCRIPTOR: u32 = 0x011c_18e0;
    const COUNT_AND_FLAGS: u32 = 0xd;
    const HANDLERS: u32 = 0x10;
    e.mem.write(FMOD_DESCRIPTOR, b"\x04fmod");
    e.mem.write(FMOD_DESCRIPTOR + COUNT_AND_FLAGS, &[2, 0x16]);
    for (k, target) in (0u32..).zip([
        0x00ec_9144u32,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
        0x00ed_2654,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
        0x00ed_268d,
        0x00ed_268d,
        0x00ed_26b7,
        0x00ed_268d,
        0x00ed_26f6,
        0x00ed_26f6,
        0x00ed_268f,
        0x00ed_26f6,
    ]) {
        e.mem.set_u32(FMOD_DESCRIPTOR + HANDLERS + 4 * k, target);
    }
}
