//! Differential tests for `engine-fallout-unplaced-b` Group B1 (`unplaced-b-004`..`008`, 92 functions).

use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::leaf;
use engine_typed::{crt, dispatch, draw_f};

mod directshow;
mod input_rumble;
mod vats_camera;

pub(super) const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
pub(super) const SENTINEL_BYTE: u8 = 0x6b;
pub(super) const SENTINEL_WORD: u32 = 0x6b6b_6b6b;

pub(super) const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
pub(super) const MEMORY_FREE: u32 = 0x00aa_4060;

pub(super) fn alloc_sentinel(e: &mut Engine, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    for i in 0..size {
        e.mem.set_u8(p + i, SENTINEL_BYTE);
    }
    p
}

pub(super) fn make_vtable(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vt = alloc_sentinel(e, size);
    for &(off, addr) in slots {
        e.mem.set_u32(vt + off, addr);
    }
    vt
}

pub(super) fn make_obj(e: &mut Engine, size: u32, vt: u32) -> u32 {
    let obj = alloc_sentinel(e, size);
    e.mem.set_u32(obj, vt);
    obj
}

pub(super) fn write_wide(e: &mut Engine, s: &str) -> u32 {
    let units: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
    let buf = e.mem.alloc((units.len() as u32) * 2);
    for (i, u) in units.into_iter().enumerate() {
        e.mem.set_u16(buf + (i as u32) * 2, u);
    }
    buf
}

pub(super) fn map_rdata(e: &mut Engine) {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_b000,
        0x0101_e000,
        0x0102_3000,
        0x0107_c000,
        0x0107_f000,
        0x0108_b000,
        0x0109_3000,
        0x0109_5000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_u32(0x0101_2054, (-1.0f32).to_bits());
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_cstr(0x0101_2630, b", ");
    e.mem.set_cstr(0x0101_b7dc, b"Mercenary");
    e.mem.set_u32(0x0101_e2bc, 0x3dcc_cccd);
    e.mem.set_u64(0x0102_3128, 0x3f91_df46_a000_0000);
    e.mem.set_cstr(0x0107_fabc, b"-SAVE-");
    e.mem.set_cstr(0x0108_b5bc, b"uiRedeemedContent:GamePlay");
    e.mem.set_cstr(0x0109_598c, b"Caravan");
    e.mem.set_cstr(0x0109_5994, b"Tribal");
    e.mem.set_cstr(0x0109_599c, b"Classic");

    let guids: &[(u32, [u8; 16])] = &[
        (
            0x0107_cb08,
            [
                0xb2, 0xeb, 0x36, 0xe4, 0x4f, 0x52, 0xce, 0x11, 0x9f, 0x53, 0x00, 0x20, 0xaf, 0x0b,
                0xa7, 0x70,
            ],
        ),
        (
            0x0109_3b6c,
            [
                0xa2, 0x68, 0xa8, 0x56, 0xd4, 0x0a, 0xce, 0x11, 0xb0, 0x3a, 0x00, 0x20, 0xaf, 0x0b,
                0xa7, 0x70,
            ],
        ),
        (
            0x0109_3b8c,
            [
                0xa3, 0x68, 0xa8, 0x56, 0xd4, 0x0a, 0xce, 0x11, 0xb0, 0x3a, 0x00, 0x20, 0xaf, 0x0b,
                0xa7, 0x70,
            ],
        ),
        (
            0x0109_3bbc,
            [
                0x9c, 0x68, 0xa8, 0x56, 0xd4, 0x0a, 0xce, 0x11, 0xb0, 0x3a, 0x00, 0x20, 0xaf, 0x0b,
                0xa7, 0x70,
            ],
        ),
        (0x0109_3f04, [0u8; 16]),
    ];
    for &(addr, bytes) in guids {
        for (i, b) in bytes.into_iter().enumerate() {
            e.mem.set_u8(addr + i as u32, b);
        }
    }
}

pub(super) fn register_allocator_stubs(e: &mut Engine, fail_alloc: bool) {
    if fail_alloc {
        e.register_double(MEMORY_ALLOCATE, |_, _| 0u32.into_ret());
    } else {
        e.register_double(MEMORY_ALLOCATE, |e, a| {
            let size = a[1].max(4);
            let p = e.mem.alloc(size);
            for i in 0..size {
                e.mem.set_u8(p + i, SENTINEL_BYTE);
            }
            p.into_ret()
        });
    }
    e.register_double(MEMORY_FREE, |_, _| Ret::default());
}

pub(super) fn register_win_stubs(e: &mut Engine) {
    for addr in [
        0x00fd_f054u32, // InitializeCriticalSection
        0x00fd_f058,    // DeleteCriticalSection
        0x00fd_f05c,    // EnterCriticalSection
        0x00fd_f07c,    // CloseHandle
        0x00fd_f0d0,    // SetEvent
        0x00fd_f100,    // LeaveCriticalSection
        0x00fd_f10c,    // VirtualFree
        0x00fd_f1b4,    // ReleaseSemaphore
        0x00fd_f1cc,    // ResetEvent
        0x00fd_f454,    // CoInitialize
        0x00fd_f45c,    // CoTaskMemFree
        0x00fd_f464,    // CoUninitialize
        0x00fd_f468,    // CoFreeUnusedLibraries
    ] {
        e.register_double(addr, |_, _| 1u32.into_ret());
    }
    e.register_double(0x00fd_f460, |e, a| {
        let size = a[0].max(4);
        e.mem.alloc(size).into_ret()
    });
    e.register_double(0x00fd_f114, |e, a| {
        let size = a[1].max(4);
        e.mem.alloc(size).into_ret()
    });
    e.register_double(0x00fd_f0f8, |e, a| {
        e.mem.set_u32(a[0] + 0x1c, 0x10000);
        Ret::default()
    });
    e.register_double(0x00fd_f1c0, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register_double(0x00fd_f1c4, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}

pub(super) fn diff_dispatch(e: (u32, AbiFn)) -> Diff {
    Diff::new(e)
        .family(&dispatch::DISPATCH)
        .family(&leaf::LEAVES)
        .family(&crt::CRT)
        .family(&draw_f::DRAW_F)
}

pub(super) fn diff_dispatch_float(e: (u32, AbiFn)) -> Diff {
    diff_dispatch(e).control_words(ROUNDING_BY_THREAD)
}

pub(super) fn diff_with_by_addr(e: (u32, AbiFn), by_addr: &[u32]) -> Diff {
    diff_dispatch(e).goes_by_address(by_addr)
}

pub(super) fn diff_with_by_addr_float(e: (u32, AbiFn), by_addr: &[u32]) -> Diff {
    diff_dispatch_float(e).goes_by_address(by_addr)
}
