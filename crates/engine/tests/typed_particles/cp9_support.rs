//! Shared differential test helpers for Checkpoint 9 particle system tests (`gamebryo-041` and
//! `gamebryo-046`).

use super::*;
use engine_core::typed::ROUNDING_BY_THREAD;

/// Scratch area for stateful test stand-ins (outside the parent's `LOG` and `SKIP_WORD`).
pub const CP9_SCRATCH: u32 = 0x0300_5000;
/// Fake vtable function region for CP9 object stand-ins.
pub const CP9_VT_FN: u32 = 0x00ff_7000;
pub const CP9_VT_SLOTS: u32 = 0x200;

/// All cross-family native callees reached by Checkpoint 9 particle modules.
pub const CP9_BY_ADDRESS: &[u32] = &[
    0x0040_fbf0,
    0x0043_a010,
    0x004a_fc50,
    0x0060_bef0,
    0x0096_ae90,
    0x00a5_9be0,
    0x00a5_a310,
    0x00a5_d430,
    0x00a6_2be0,
    0x00a7_4780,
    0x00a7_d330,
    0x00a7_d370,
    0x00a7_d490,
    0x00a7_d510,
    0x00a7_d550,
    0x00a7_d5e0,
    0x00a7_fd90,
    0x00a8_0580,
    0x00a8_0610,
    0x00a8_0680,
    0x00a8_0820,
    0x00a8_09b0,
    0x00a8_0a10,
    0x00a8_9770,
    0x00a9_0180,
    0x00a9_b140,
    0x00a9_b180,
    0x00a9_b190,
    0x00a9_b1a0,
    0x00a9_b2e0,
    0x00aa_1070,
    0x00aa_10f0,
    0x00aa_1360,
    0x00aa_13e0,
    0x00aa_1460,
    0x00ba_3aa0,
    0x00c1_add0,
    0x00c1_af60,
    0x00c1_b020,
    0x00c1_b4a0,
    0x00e7_4d40,
    0x00ec_44d0,
];

pub fn cp9_diff(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .family(&particles::PARTICLES)
        .goes_by_address(CP9_BY_ADDRESS)
}

pub fn cp9_float_diff(entry: (u32, AbiFn)) -> Diff {
    cp9_diff(entry).control_words(ROUNDING_BY_THREAD)
}

pub fn ret_u32(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// Allocates a guest object of `size` bytes with a `CP9_VT_SLOTS`-byte vtable whose slots map to
/// `CP9_VT_FN + slot`, and an answer table immediately after the vtable.
pub fn make_vtable_object(e: &mut Engine, size: u32, default_answer: u32) -> (u32, u32) {
    let obj = e.mem.alloc(size);
    let vt = e.mem.alloc(CP9_VT_SLOTS * 2);
    for slot in (0..CP9_VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, CP9_VT_FN + slot);
        e.mem.set_u32(vt + CP9_VT_SLOTS + slot, default_answer);
    }
    e.mem.set_u32(obj, vt);
    (obj, vt)
}

pub fn set_slot_answer(e: &mut Engine, vt: u32, slot: u32, answer: u32) {
    e.mem.set_u32(vt + CP9_VT_SLOTS + slot, answer);
}

fn cp9_vt_handler(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a.first().copied().unwrap_or(0);
    let slot = e.current_fn.wrapping_sub(CP9_VT_FN);
    let vt = e.mem.u32(this);
    let answer = e.mem.u32(vt.wrapping_add(CP9_VT_SLOTS).wrapping_add(slot));
    log(e, 0xc900 | slot, this);
    ret_u32(answer)
}

/// Maps the global pages and registers cross-family & unconverted stand-ins used by `gamebryo-041`
/// tests. Never registers any member of `particles::PARTICLES`.
pub fn setup_cp9_world(e: &mut Engine) {
    for page in [
        0x0101_5000u32,
        0x0102_9000,
        0x010b_d000,
        0x010b_e000,
        0x010c_0000,
        0x011a_9000,
        0x011a_c000,
        0x011f_4000,
        0x011f_6000,
        0x0120_2000,
        0x0300_0000,
        0x0300_5000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0101_5f5c, NO_TIME);
    e.mem.set_u32(0x0120_24e0, 0x010b_d500);
    e.mem.set_u32(0x0120_2538, 0x010b_dd20);
    e.mem.set_u32(0x0120_2560, 0x010b_e370);
    e.mem.set_u32(0x0120_2680, 0x010b_e520);
    e.mem.set_u32(0x0120_2798, 0x010c_0310);
    e.mem.set_u32(0x0120_27c0, 0x010c_07f0);

    for slot in (0..CP9_VT_SLOTS).step_by(4) {
        e.register(CP9_VT_FN + slot, cp9_vt_handler);
    }

    // Ref-count imports.
    e.register(0x00fd_f1c0, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], next);
        ret_u32(next)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        ret_u32(next)
    });

    // Allocators (`CP9_SCRATCH` nonzero makes `ni_new` return 0).
    e.register(0x00aa_13e0, |e, a| {
        if e.mem.u32(CP9_SCRATCH) != 0 {
            ret_u32(0)
        } else {
            ret_u32(e.mem.alloc(a[0].clamp(4, 0x2000)))
        }
    });
    e.register(0x00aa_1460, |_, _| Ret::default());
    e.register(0x00aa_1070, |e, a| {
        ret_u32(e.mem.alloc(a[0].clamp(4, 0x4000)))
    });
    e.register(0x00aa_10f0, |_, _| Ret::default());
    e.register(0x00aa_3e40, |e, a| {
        if e.mem.u32(CP9_SCRATCH + 4) != 0 {
            ret_u32(0)
        } else {
            ret_u32(e.mem.alloc(a[1].clamp(4, 0x1000)))
        }
    });
    e.register(0x00aa_4060, |_, _| Ret::default());
    e.register(0x00ec_44d0, |e, a| {
        let (dst, src, len) = (a[0], a[1], a[2].min(0x400));
        for i in 0..len {
            let b = e.mem.u8(src.wrapping_add(i));
            e.mem.set_u8(dst.wrapping_add(i), b);
        }
        ret_u32(dst)
    });

    // Viewer string makers & string array helpers.
    e.register(0x00a7_d330, |_, a| ret_u32(a[0] ^ 0x1001));
    e.register(0x00a7_d370, |_, a| ret_u32(a[0] ^ (a[1] << 4) ^ 0x2002));
    e.register(0x00a7_d490, |_, a| ret_u32(a[0] ^ (a[1] << 4) ^ 0x3003));
    e.register(0x00a7_d510, |_, a| ret_u32(a[0] ^ a[1] ^ 0x4004));
    e.register(0x00a7_d550, |_, a| ret_u32(a[0] ^ a[1] ^ 0x5005));
    e.register(0x00a7_d5e0, |_, a| ret_u32(a[0] ^ a[1] ^ 0x6006));
    e.register(0x0096_ad30, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        Ret::default()
    });
    e.register(0x0096_ae90, |e, a| {
        let text = e.mem.u32(a[2]);
        let base = e.mem.u32(a[0] + 4);
        if base != 0 {
            e.mem.set_u32(base + 4 * a[1], text);
        }
        e.mem.set_u16(a[0] + 0x0a, a[1] as u16 + 1);
        Ret::default()
    });

    // Cross-family & unconverted base/stream/container stand-ins.
    for addr in [
        0x004a_fc50u32,
        0x0060_bef0,
        0x00a5_9be0,
        0x00a5_a310,
        0x00a5_d430,
        0x00a6_2be0,
        0x00a6_45b0,
        0x00a6_4670,
        0x00a7_4780,
        0x00a7_b7d0,
        0x00a7_fd90,
        0x00a8_0580,
        0x00a8_0610,
        0x00a8_0680,
        0x00a8_0820,
        0x00a8_09b0,
        0x00a8_0a10,
        0x00a9_0180,
        0x00a9_b120,
        0x00a9_b140,
        0x00a9_b180,
        0x00a9_b1a0,
        0x00a9_b2e0,
        0x00ba_3aa0,
        0x00c1_add0,
        0x00c1_af60,
        0x00c1_b020,
        0x00c1_b4a0,
        0x00c2_4ef0,
        0x00c2_4f20,
        0x00c2_5340,
        0x00c2_5560,
        0x00c2_55b0,
        0x00c3_1650,
        0x00c3_1720,
        0x00c3_1750,
        0x00c3_1780,
        0x00c3_17e0,
        0x00c3_18b0,
        0x00c3_1950,
        0x00c3_19e0,
        0x00e7_4d40,
        0x00ec_623a,
    ] {
        e.register(addr, |_, _| Ret::default());
    }

    // Boolean base stand-ins controlled by `CP9_SCRATCH + 8`.
    for addr in [
        0x00a7_5f00u32,
        0x00a8_9770,
        0x00a9_b190,
        0x00c2_4de0,
        0x00c3_1670,
        0x00c3_1830,
    ] {
        e.register(addr, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 8)));
    }

    // List node allocator (`0043a010`).
    e.register(0x0043_a010, |e, _| {
        let node = e.mem.alloc(0x10);
        let held = e.mem.u32(CP9_SCRATCH + 0x0c);
        e.mem.set_u32(node + 8, held);
        ret_u32(node)
    });

    // Clone lookup (`00a53c30`), link-ID queries (`00a63460`, `00a63430`), `ni_stricmp` (`00aa1360`).
    e.register(0x00a5_3c30, |e, a| {
        let found = e.mem.u32(CP9_SCRATCH + 0x10);
        let out = e.mem.u32(CP9_SCRATCH + 0x14);
        e.mem.set_u32(a[2], out);
        ret_u32(found)
    });
    e.register(0x00a6_3460, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 0x18)));
    e.register(0x00a6_3430, |e, _| {
        let idx = e.mem.u32(CP9_SCRATCH + 0x1c);
        e.mem.set_u32(CP9_SCRATCH + 0x1c, idx + 1);
        ret_u32(e.mem.u32(CP9_SCRATCH + 0x20 + 4 * (idx % 4)))
    });
    e.register(0x00aa_1360, |e, a| {
        let mode = e.mem.u32(CP9_SCRATCH + 0x30);
        if (mode == 1 && a[1] == 0x010b_dd60) || (mode == 2 && a[1] == 0x010b_dd44) {
            ret_u32(0)
        } else {
            ret_u32(1)
        }
    });
}

/// Allocates a viewer string array (`NiTPrimitiveArray<char *>`) with given capacity/size/grow.
pub fn make_viewer_strings(e: &mut Engine, cap: u16, size: u16, grow: u16) -> u32 {
    let arr = e.mem.alloc(0x10);
    let buf = e.mem.alloc(0x80);
    e.mem.set_u32(arr + 4, buf);
    e.mem.set_u16(arr + 8, cap);
    e.mem.set_u16(arr + 0x0a, size);
    e.mem.set_u16(arr + 0x0e, grow);
    arr
}

/// Allocates an `NiStream` with input (+0x24c) and output (+0x250) binary stream stand-ins.
pub fn make_stream(e: &mut Engine, version: u32, read_words: &[u32]) -> u32 {
    const STREAM_READ_FN: u32 = 0x00ff_7c00;
    const STREAM_WRITE_FN: u32 = 0x00ff_7c04;
    let stream_buf = e.mem.alloc(0x80);
    for (i, w) in read_words.iter().enumerate() {
        e.mem.set_u32(stream_buf + 4 * i as u32, *w);
    }
    e.mem.set_u32(CP9_SCRATCH + 0x40, stream_buf);
    e.mem.set_u32(CP9_SCRATCH + 0x44, 0);
    e.register(STREAM_READ_FN, |e, a| {
        let buf = e.mem.u32(CP9_SCRATCH + 0x40);
        let idx = e.mem.u32(CP9_SCRATCH + 0x44);
        e.mem.set_u32(CP9_SCRATCH + 0x44, idx + 1);
        let word = e.mem.u32(buf + 4 * (idx % 16));
        let dst = a[1];
        let count = a[2];
        for i in 0..count.min(4) {
            e.mem.set_u8(dst + i, word.to_le_bytes()[i as usize]);
        }
        ret_u32(count)
    });
    e.register(STREAM_WRITE_FN, |e, a| {
        log(e, 0xc977, a[2]);
        ret_u32(a[2])
    });
    let (stream, _) = make_vtable_object(e, 0x260, 0);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(input + 8, STREAM_READ_FN);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(output + 0x0c, STREAM_WRITE_FN);
    e.mem.set_u32(stream + 0xd8, version);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(stream + 0x250, output);
    stream
}
