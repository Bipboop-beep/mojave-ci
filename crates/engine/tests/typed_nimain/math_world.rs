use engine_core::prelude::*;

/// Control words covering main thread (24-bit), worker thread (53-bit), and directed rounding.
pub(super) const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
pub(super) const WORKER_THREAD: u16 = 0x027f;

/// Runs `f` with x87 control word `cw`, restoring the previous control word afterwards.
pub(super) fn with_cw<T>(cw: u16, f: impl FnOnce() -> T) -> T {
    let saved = engine_core::x87::control_word();
    engine_core::x87::set_control_word(cw);
    let out = f();
    engine_core::x87::set_control_word(saved);
    out
}

const CRT_SQRT: u32 = 0x00ec_6040;
const CRT_SIN: u32 = 0x00ec_a0a0;
const CRT_COS: u32 = 0x00ec_9f70;
const CRT_ASIN: u32 = 0x00ec_9650;
const CRT_ACOS: u32 = 0x00ec_a1d0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_QUARTER_DOUBLE: u32 = 0x0109_c9e0;
const PI_FLOAT: u32 = 0x0109_c9c4;
const SINE_EPSILON: u32 = 0x0109_c9c0;
const SNAP_EPSILON: u32 = 0x0109_afc4;

/// Registers working interlocked ref-count and critical-section doubles.
pub(super) fn sync_doubles(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    for slot in [
        INITIALIZE_CRITICAL_SECTION,
        DELETE_CRITICAL_SECTION,
        ENTER_CRITICAL_SECTION,
        LEAVE_CRITICAL_SECTION,
    ] {
        e.register(slot, |_, _| Ret::default());
    }
}

/// Maps `NiObject`/`NiObjectNET` globals and registers sync doubles so native base methods run.
pub(super) fn object_world(e: &mut Engine) {
    sync_doubles(e);
    e.map(0x0109_b000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(0x0109_b220, 0);
    e.mem.set_u32(0x011f_4400, 10);
    e.mem.set_u32(0x011f_4418, 0x5151_0000);
    e.mem.set_u32(0x011f_4304, 0x5151_0001);
    e.mem.set_u32(0x011f_4420, 0x5151_0002);
}

/// Registers the viewer-string formatting doubles that `NiObject`/`NiObjectNET::GetViewerStrings` call.
pub(super) fn object_viewer_doubles(e: &mut Engine) {
    e.register(0x00a7_d330, |_, a| (0x6000_0000 ^ a[0]).into_ret());
    e.register(0x00a7_d5a0, |_, a| (0x6100_0000 ^ a[1]).into_ret());
    e.register(0x00a7_d510, |_, a| (0x6200_0000 ^ a[1]).into_ret());
    e.register(0x00a7_d5e0, |_, a| (0x6300_0000 ^ a[1]).into_ret());
    e.register(0x0096_ad30, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1].to_le_bytes()[0] as u16);
        Ret::default()
    });
    e.register(0x0096_ae90, |e, a| {
        let next = e.mem.u16(a[0] + 0xa).wrapping_add(1);
        e.mem.set_u16(a[0] + 0xa, next);
        Ret::default()
    });
}

/// The exe's constants this file's functions read, mapped and set.
pub(super) fn constants(e: &mut Engine) {
    for page in [0x0101_1000u32, 0x0101_a000, 0x0109_a000, 0x0109_c000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(HALF_DOUBLE, 0.5);
    e.mem.set_f64(MINUS_ONE_DOUBLE, -1.0);
    e.mem.set_f64(MINUS_QUARTER_DOUBLE, -0.25);
    e.mem.set_u32(PI_FLOAT, 0x4049_0fdb);
    e.mem.set_u32(SINE_EPSILON, 0x3a83_126f);
    e.mem.set_u32(SNAP_EPSILON, 0x322b_cc77);
}

/// The CRT maths helpers, as the engine's ST0-passing doubles.
pub(super) fn crt(e: &mut Engine) {
    e.register(CRT_SQRT, |_, a| f64::take(a, &mut 0).sqrt().into_ret());
    e.register(CRT_SIN, |_, a| f64::take(a, &mut 0).sin().into_ret());
    e.register(CRT_COS, |_, a| f64::take(a, &mut 0).cos().into_ret());
    e.register(CRT_ASIN, |_, a| f64::take(a, &mut 0).asin().into_ret());
    e.register(CRT_ACOS, |_, a| f64::take(a, &mut 0).acos().into_ret());
}
