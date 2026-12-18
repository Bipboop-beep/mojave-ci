pub(super) use super::pointer_map::make_pointer_map;
use super::shared_math::SNAP_EPSILON;
pub(super) use super::shared_math::{constants, crt};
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

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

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
    e.map(0x0109_a000, 0x2000);
    e.mem.set_u32(SNAP_EPSILON, 0x322b_cc77);
    e.map(0x011f_4000, 0x3000);
    e.map(0x5151_0000, 0x10000);
    e.mem.set_u32(0x0109_b220, 0);
    e.mem.set_u32(0x011f_4400, 10);
    e.mem.set_u32(0x011f_4418, 0x5151_0000);
    e.mem.set_u32(0x011f_4304, 0x5151_0001);
    e.mem.set_u32(0x011f_4420, 0x5151_0002);
    e.mem.set_u32(0x011f_4424, 0x5151_0003);
    e.mem.set_u32(0x011f_4428, 0x5151_0004);
    e.mem.set_u32(0x011f_4988, 0x5151_000b);
    e.mem.set_u32(0x011f_4a30, 0x5151_0005);
    e.mem.set_u32(0x011f_4a68, 0x5151_000c);
    e.mem.set_u32(0x011f_4a80, 0x5151_000d);
    e.mem.set_u32(0x011f_4a98, 0x5151_0006);
    e.mem.set_u32(0x011f_4aa0, 0x5151_0007);
    e.mem.set_u32(0x011f_4ab0, 0x5151_0008);
    e.mem.set_u32(0x011f_4acc, 0x5151_000e);
    e.mem.set_u32(0x011f_4b54, 0x5151_0009);
    e.mem.set_u32(0x011f_5a38, 0x5151_000a);
    e.mem.set_u32(0x011f_5b60, 0x5151_000f);
    e.mem.set_u32(0x011f_5f34, 0x5151_0010);
    e.mem.set_u32(0x011f_5f40, 0x5151_0011);
    e.mem.set_u32(0x011f_5f48, 0x5151_0012);
    e.mem.set_u32(0x011f_5f64, 0x5151_0013);
    e.mem.set_u32(0x011f_4280, 0x5151_0014);
    e.mem.set_u32(0x011f_4884, 0x5151_0015);
    e.mem.set_u32(0x011f_4a28, 0x5151_0016);
    e.mem.set_u32(0x011f_4a48, 0x5151_0017);
    e.mem.set_u32(0x011f_5b88, 0x5151_0018);
    e.mem.set_u32(0x011f_5ef0, 0x5151_0019);
    e.mem.set_u32(0x011f_5f1c, 0x5151_001a);
    e.mem.set_u32(0x011f_5f24, 0x5151_001b);
    e.mem.set_u32(0x011f_5f2c, 0x5151_001c);
    e.mem.set_u32(0x011f_5f6c, 0x5151_001d);
    e.mem.set_u32(0x011f_6050, 0x5151_001e);
    e.mem.set_u32(0x011f_450c, 0x5151_001f);
    e.mem.set_u32(0x011f_5b70, 0x5151_0020);
    e.mem.set_u32(0x011f_5b90, 0x5151_0021);
    e.mem.set_u32(0x011f_4a40, 0x5151_0022);
    e.mem.set_u32(0x011f_5eac, 0x5151_0023);
    e.mem.set_u32(0x011f_5eb4, 0x5151_0024);
    e.mem.set_u32(0x011f_5e94, 0x5151_0025);
    e.mem.set_u32(0x011f_49e4, 0x5151_0026);
    e.mem.set_u32(0x011f_4430, 0x5151_0027);
    e.mem.set_u32(0x011f_443c, 0x5151_0028);
    e.mem.set_u32(0x011f_5e84, 0x5151_0029);
    e.mem.set_u32(0x011f_5b78, 0x5151_002a);
    e.mem.set_u32(0x011f_4a88, 0x5151_002b);
    e.mem.set_u32(0x011f_5af4, 0x5151_002c);
    e.mem.set_u32(0x011f_4a20, 0x5151_002d);
    e.mem.set_u32(0x011f_4a70, 0x5151_002e);
    e.mem.set_u32(0x011f_5b58, 0x5151_0030);
    e.mem.set_u32(0x011f_4a04, 0x5151_0031);
    e.mem.set_u32(0x011f_5e8c, 0x5151_002f);
}

/// Maps `.rdata` label pages and registers allocator, `NiSprintf` and array-append doubles
/// needed by native `NiGetViewerString` (`00a7d330`..`00a7d5e0`).
pub(super) fn object_viewer_doubles(e: &mut Engine) {
    e.map(0x5151_0000, 0x10000);
    e.map(0x0101_0000, 0x10000);
    e.map(0x0103_a000, 0x3000);
    e.map(0x0104_0000, 0x5000);
    e.map(0x0109_5000, 0xd000);
    e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(0x00a3_05b0, |_, _| Ret::default());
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

/// Registers all viewer-string allocator, array-append and bound-viewer doubles used by `NiMain`.
pub(super) fn all_viewer_doubles(e: &mut Engine) {
    object_viewer_doubles(e);
    e.register(0x0096_a610, |e, a| {
        let idx = e.mem.u16(a[0] + 0xa);
        e.mem.set_u16(a[0] + 0xa, idx.wrapping_add(1));
        u32::from(idx).into_ret()
    });
}

/// Allocates a minimal `NiTPrimitiveArray<char*>` header suitable for `GetViewerStrings`.
pub(super) fn make_viewer_strings(e: &mut Engine, cap: u16, grow: u16) -> u32 {
    let strings = e.mem.alloc(0x10);
    let base = e.mem.alloc(u32::from(cap.max(4)) * 4);
    e.mem.set_u32(strings + 4, base);
    e.mem.set_u16(strings + 8, cap);
    e.mem.set_u16(strings + 0xa, 0);
    e.mem.set_u16(strings + 0xc, 0);
    e.mem.set_u16(strings + 0xe, grow);
    strings
}

pub(super) const FAKE_STREAM_REG_STR: u32 = 0x00ff_2000;
pub(super) const FAKE_STREAM_REG_OBJ: u32 = 0x00ff_2004;

/// Registers the `NiStream` string/link/point/base-save doubles needed by `NiObjectNET`/`NiAVObject`.
pub(super) fn register_stream_doubles(e: &mut Engine) {
    e.register(0x00a6_34e0, |_, _| 0u32.into_ret());
    e.register(0x00a6_4df0, |_, _| Ret::default());
    e.register(0x00a6_4ea0, |_, _| Ret::default());
    e.register(0x00a6_41f0, |_, _| Ret::default());
    e.register(0x00a6_45b0, |_, _| Ret::default());
    e.register(0x00a6_4670, |_, _| Ret::default());
}

/// Allocates a `NiStream` with version, binary input/output callbacks, and stream vtable slots.
pub(super) fn make_stream(
    e: &mut Engine,
    version: u32,
    read_fn: u32,
    write_fn: u32,
    save_link_fn: u32,
) -> u32 {
    e.register(FAKE_STREAM_REG_STR, |_, _| 1u32.into_ret());
    e.register(FAKE_STREAM_REG_OBJ, |_, _| 1u32.into_ret());
    let vt = e.mem.alloc(0x40);
    e.mem.set_u32(vt + 0x20, FAKE_STREAM_REG_STR);
    e.mem.set_u32(vt + 0x24, FAKE_STREAM_REG_OBJ);
    e.mem.set_u32(vt + 0x30, save_link_fn);
    let stream = e.mem.alloc(0x3d0);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(input + 4, 4);
    e.mem.set_u32(input + 8, read_fn);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(output + 4, 4);
    e.mem.set_u32(output + 0xc, write_fn);
    e.mem.set_u32(stream, vt);
    e.mem.set_u32(stream + 0xd8, version);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(stream + 0x250, output);
    stream
}

/// Allocates a `NiRTTI` record pointing to a NUL-terminated name string.
pub(super) fn make_rtti(e: &mut Engine, name: &[u8], parent: u32) -> u32 {
    let text = e.mem.alloc((name.len() + 1) as u32);
    for (i, &b) in name.iter().enumerate() {
        e.mem.set_u8(text + i as u32, b);
    }
    e.mem.set_u8(text + name.len() as u32, 0);
    let rtti = e.mem.alloc(8);
    e.mem.set_u32(rtti, text);
    e.mem.set_u32(rtti + 4, parent);
    rtti
}

/// Builds a doubly-linked `NiTPointerList` at `list_addr` from `elements`.
pub(super) fn build_pointer_list(e: &mut Engine, list_addr: u32, elements: &[u32]) {
    let mut prev = 0u32;
    let mut head = 0u32;
    for &elem in elements {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, prev);
        e.mem.set_u32(node + 8, elem);
        if prev != 0 {
            e.mem.set_u32(prev, node);
        } else {
            head = node;
        }
        prev = node;
    }
    e.mem.set_u32(list_addr, head);
    e.mem.set_u32(list_addr + 4, prev);
    e.mem.set_u32(list_addr + 8, elements.len() as u32);
}

/// Registers the shared `NiTPointerList` node-pool lock and refill doubles, with optional initial free nodes.
pub(super) fn pool_world(e: &mut Engine, initial_nodes: usize) {
    e.map(0x011c_5000, 0x1000);
    e.mem.set_u32(0x011c_5f80, 0);
    e.mem.set_u32(0x011c_5f84, 0);
    let mut head = 0u32;
    for _ in 0..initial_nodes {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, head);
        head = node;
    }
    e.mem.set_u32(0x011c_5f58, head);
    e.register(0x0040_fbf0, |e, a| {
        e.mem.set_u32(a[0], 1);
        let cnt = e.mem.u32(a[0] + 4).wrapping_add(1);
        e.mem.set_u32(a[0] + 4, cnt);
        Ret::default()
    });
    e.register(0x0043_a080, |e, _| {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, e.mem.u32(0x011c_5f58));
        e.mem.set_u32(0x011c_5f58, node);
        Ret::default()
    });
}

pub(super) fn cloning_process(e: &mut Engine) -> u32 {
    let process = e.mem.alloc(0x40);
    let clones = make_pointer_map(e, &[]);
    let processed = make_pointer_map(e, &[]);
    e.mem.set_u32(process, clones);
    e.mem.set_u32(process + 4, processed);
    process
}

pub(super) fn stream_object(e: &mut Engine, size: u32, class_name: &[u8]) -> u32 {
    const GET_RTTI: u32 = 0x00ff_b1d0;
    const SET_GROUP: u32 = 0x00ff_b1d4;
    let rtti = make_rtti(e, class_name, 0);
    e.register_double(GET_RTTI, move |_, _| rtti.into_ret());
    e.register(SET_GROUP, |_, _| Ret::default());
    e.register(0x00a6_34e0, |_, _| Ret::default());
    let vt = e.mem.alloc(0x88);
    e.mem.set_u32(vt + 8, GET_RTTI);
    e.mem.set_u32(vt + 0x84, SET_GROUP);
    let obj = e.mem.alloc(size);
    e.mem.set_u32(obj, vt);
    obj
}
