//! Directory enumeration, system files and BSFileCache coordination.
use super::FAMILY;
use crate::{crt, dispatch};
use engine_core::prelude::*;

const PATTERN: u32 = 0x144;
const STATUS: u32 = 0x248;
const CALLBACK: u32 = 0x011f_8250;
const LOCK: u32 = 0x011f_8254;
const GUARD: u32 = 0x011f_826c;
const SLEEP: u32 = 0x00fd_f104;
const CACHE_VTABLE: u32 = 0x010a_47cc;
const WIN32_VTABLE: u32 = 0x010a_483c;
const STATE: u32 = 0x5c;
const WAITING: u32 = 0x47;

// Typed from 00b006b0
pub fn set_directory(e: &mut Engine, this: Ptr, directory: u32) -> u32 {
    if directory == 0 {
        return 2;
    }
    let pattern = this.addr() + PATTERN;
    super::opening::strcpy_s(e, pattern, 0x104, directory);
    super::opening::strcat_s(e, pattern, 0x104, 0x010a_47b0);
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + STATUS, 0);
    e.mem.u32(this.addr() + STATUS)
}

// Typed from 00b00720
pub fn next_file(e: &mut Engine, this: Ptr, finished: Ptr) -> u32 {
    let base = this.addr();
    match e.mem.u32(base) {
        0 => {
            let first = e.call(0x00fd_f070, &args![base + PATTERN, base + 4]).u32();
            e.mem.set_u32(base, first);
            let status = if e.mem.u32(base) == u32::MAX { 4 } else { 0 };
            e.mem.set_u32(base + STATUS, status);
        }
        u32::MAX => e.mem.set_u32(base + STATUS, 4),
        _ => {
            let handle = e.mem.u32(base);
            let next = e.call(0x00fd_f068, &args![handle, base + 4]).u32();
            e.mem.set_u8(finished.addr(), u8::from(next == 0));
        }
    }
    e.mem.u32(base + STATUS)
}

// Typed from 00b007d0
pub fn close_search(e: &mut Engine, this: Ptr) -> u32 {
    let handle = e.mem.u32(this.addr());
    if handle != u32::MAX {
        e.call(0x00fd_f064, &args![handle]);
    }
    e.mem.u32(this.addr() + STATUS)
}

// Typed from 00b00820
pub fn construct_search(e: &mut Engine, this: Ptr, directory: u32) -> Ptr {
    for offset in [STATUS, 0x250, 0x254] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    typed_call!(FAMILY, 0x00b0_06b0, set_directory(e, this, directory));
    this
}

// Typed from 00b00860
pub fn destroy_search(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(FAMILY, 0x00b0_07d0, close_search(e, this))
}

// Typed from 00b008d0
pub fn package_name(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr())
}

// Typed from 00b00900
pub fn construct_system_file(
    e: &mut Engine,
    this: Ptr,
    path: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, second);
    e.mem.set_u32(base + 8, third);
    e.mem.set_u8(base + 12, fourth.to_le_bytes()[0]);
    let opened = typed_call!(
        dispatch::FAMILY,
        0x00af_eac0,
        dispatch::unplaced_b_g4_a::fn_00afeac0(e, this, Ptr::new(path))
    );
    e.mem.set_u32(base, opened);
    this
}

// Typed from 00b00950
pub fn close_system_file(e: &mut Engine, this: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x00af_f090,
        dispatch::lifecycle::close_handle_query_close_handle(e, this)
    );
}

// Typed from 00b00980
pub fn invoke_callback(e: &mut Engine, a: u32, b: u32, c: u32) -> u8 {
    let flags = e.global::<u32>(GUARD);
    if flags & 1 == 0 {
        e.set_global(GUARD, flags | 1);
        e.call(0x00fd_f054, &args![LOCK]);
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(0x00fd_c3f0))
        );
    }
    e.call(0x00fd_f05c, &args![LOCK]);
    let answer = if e.global::<u32>(CALLBACK) == 0 {
        1
    } else {
        let target = e.global::<u32>(CALLBACK);
        e.call(target, &args![a, b, c]).u8()
    };
    e.call(0x00fd_f100, &args![LOCK]);
    answer
}

// Typed from 00b00ec0
pub fn destroy_tasklet_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x0106_c800);
    let lock = base.wrapping_add(0x10);
    while e.call(0x00fd_f1bc, &args![lock, 1u32, 0u32]).u32() != 0 {
        e.call(SLEEP, &args![0u32]);
    }
    let data = base.wrapping_add(8);
    if e.mem.u32(data) != 0 {
        e.mem.set_u32(data, 0);
    }
    e.mem.set_u32(lock, 0);
    e.mem.set_u32(base, 0x0106_c814);
}

// Typed from 00b00f20
pub fn construct_cache(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, CACHE_VTABLE);
    for (offset, value) in [
        (0x24, 0),
        (0x50, 0),
        (0x60, 0),
        (STATE, 1),
        (4, 0),
        (8, 0),
        (12, 0),
        (0x14, 0),
        (0x18, 0),
        (0x28, u32::MAX),
        (0x10, 0),
        (0x1c, 0),
        (0x2c, 1),
        (0x20, 0),
        (0x30, 0),
        (0x40, 0),
    ] {
        e.mem.set_u32(base.wrapping_add(offset), value);
    }
    for offset in [0x44, 0x45, WAITING] {
        e.mem.set_u8(base.wrapping_add(offset), 0);
    }
    for (offset, value) in [(0x34, 0), (0x48, 0), (0x4c, 2), (0x58, 0), (0x54, 0)] {
        e.mem.set_u32(base.wrapping_add(offset), value);
    }
    this
}

// Typed from 00b01020
pub fn destroy_cache(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CACHE_VTABLE);
}

// Typed from 00b01040
pub fn start_cache(e: &mut Engine, this: Ptr) -> u32 {
    let source = e.mem.u32(this.addr().wrapping_add(0x38));
    e.vcall(this.addr(), 0x2c, &args![0u32, source, 1u32, 0u32])
        .u32()
}

fn paused(e: &Engine, cache: u32) -> bool {
    matches!(e.mem.u32(cache.wrapping_add(STATE)), 2 | 3)
}
fn wait_for_worker(e: &mut Engine, cache: u32) {
    if paused(e, cache) {
        while e.mem.u8(cache.wrapping_add(WAITING)) == 0 {
            e.call(SLEEP, &args![10u32]);
        }
    }
}

// Typed from 00b01080
pub fn pause_worker(e: &mut Engine, this: u32) {
    let flag = this.wrapping_add(WAITING);
    while paused(e, this) {
        e.mem.set_u8(flag, 1);
        e.call(SLEEP, &args![50u32]);
    }
    e.mem.set_u8(flag, 0);
}

// Typed from 00b010d0
pub fn request_pause(e: &mut Engine, this: u32) {
    let state = this.wrapping_add(STATE);
    if e.mem.u32(state) == 1 {
        e.mem.set_u32(state, 2);
    }
    wait_for_worker(e, this);
}

// Typed from 00b01130
pub fn stop_worker(e: &mut Engine, this: u32) {
    if e.mem.u32(this.wrapping_add(0x60)) != 0 {
        let state = this.wrapping_add(STATE);
        if e.mem.u32(state) == 1 || e.mem.u32(state) == 2 {
            e.mem.set_u32(state, 3);
        }
        wait_for_worker(e, this);
    }
}

// Typed from 00b011b0
pub fn is_redirected(e: &mut Engine, this: Ptr, key: u32) -> bool {
    let index = e.vcall(this.addr(), 0x14, &args![key]).i32();
    typed_call!(FAMILY, 0x00b0_11e0, redirected_at(e, this, index))
}

// Typed from 00b011e0
pub fn redirected_at(e: &mut Engine, this: Ptr, index: i32) -> bool {
    let count = e.mem.u32(this.addr().wrapping_add(0x24)) as i32;
    if index < 0 || index >= count {
        return false;
    }
    let array = e.mem.u32(this.addr().wrapping_add(0x50));
    let storage = e.mem.u32(array.wrapping_add(4));
    let entry = e
        .mem
        .u32(storage.wrapping_add((index as u32).wrapping_mul(4)));
    e.mem.u32(entry.wrapping_add(12)) == 2
}

fn shared_state(e: &mut Engine) -> u32 {
    typed_call!(
        FAMILY,
        0x00af_f100,
        super::search_paths::file_cache_singleton(e)
    )
    .wrapping_add(STATE)
}

// Typed from 00b01220
pub fn enter_guard(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    let state = shared_state(e);
    if e.mem.u32(state) != 4 {
        let cache = typed_call!(
            FAMILY,
            0x00af_f100,
            super::search_paths::file_cache_singleton(e)
        );
        let held = paused(e, cache);
        e.mem.set_u8(this.addr(), u8::from(held));
        let state = shared_state(e);
        if e.mem.u32(state) == 1 {
            e.mem.set_u32(state, 2);
        }
    }
    this
}

// Typed from 00b012a0
pub fn leave_guard(e: &mut Engine, this: Ptr) {
    let state = shared_state(e);
    if e.mem.u32(state) != 4 && e.mem.u8(this.addr()) == 0 {
        let state = shared_state(e);
        if e.mem.u32(state) == 2 {
            e.mem.set_u32(state, 1);
        }
    }
}

// Typed from 00b012f0
pub fn set_paths(e: &mut Engine, _this: Ptr, first: u32, second: u32) {
    e.set_global(0x011a_d028, first);
    e.set_global(0x011a_d02c, second);
}

// Typed from 00b01c00
pub fn construct_win32_cache(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00b0_0f20, construct_cache(e, this));
    e.mem.set_u32(this.addr(), WIN32_VTABLE);
    this
}

// Typed from 00b01c20
pub fn destroy_win32_cache(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), WIN32_VTABLE);
    typed_call!(FAMILY, 0x00b0_1020, destroy_cache(e, this));
}
