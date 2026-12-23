//! Buffers and observable call traces shared by the three A006 fixtures.

use engine_core::Engine;

pub(super) fn alloc_sentinel(e: &mut Engine, size: u32) -> u32 {
    let addr = e.mem.alloc(size);
    e.mem.write(addr, &vec![0x6b; size as usize]);
    addr
}

const RECORDS: u32 = 96;

pub(super) fn make_log(e: &mut Engine) -> u32 {
    let log = alloc_sentinel(e, 4 + RECORDS * 12);
    e.mem.set_u32(log, 0);
    log
}

pub(super) fn push_log(e: &Engine, log: u32, tag: u32, a: u32, b: u32) {
    let n = e.mem.u32(log);
    assert!(n < RECORDS, "unexpected call count for {tag:x}");
    let row = log + 4 + n * 12;
    e.mem.set_u32(row, tag);
    e.mem.set_u32(row + 4, a);
    e.mem.set_u32(row + 8, b);
    e.mem.set_u32(log, n + 1);
}
