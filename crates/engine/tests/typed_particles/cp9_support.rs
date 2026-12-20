//! Shared differential test helpers for Checkpoint 9 particle system tests (`gamebryo-041` and
//! `gamebryo-046`).

use super::*;

const CP9_ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

/// Scratch area for stateful test stand-ins (outside the parent's `LOG` and `SKIP_WORD`).
pub const CP9_SCRATCH: u32 = 0x0300_5000;
/// Fake vtable function region for CP9 object stand-ins.
pub const CP9_VT_FN: u32 = 0x00ff_7000;
pub const CP9_VT_SLOTS: u32 = 0x200;

/// All cross-family native callees reached by Checkpoint 9 particle modules.
pub const CP9_BY_ADDRESS: &[u32] = &[
    0x0040_1050,
    0x0040_4010,
    0x0040_fbf0,
    0x0041_68a0,
    0x0043_9090,
    0x0043_a010,
    0x0043_b300,
    0x0045_7910,
    0x0045_7990,
    0x004a_0c10,
    0x004a_3760,
    0x004a_4c90,
    0x004a_fc50,
    0x004b_0220,
    0x004b_0310,
    0x004b_4500,
    0x004b_4880,
    0x0052_4c40,
    0x0052_5340,
    0x0052_ce40,
    0x0053_d280,
    0x0060_bef0,
    0x0062_c250,
    0x0063_9780,
    0x0063_97c0,
    0x0065_3290,
    0x0066_b0d0,
    0x006e_5cc0,
    0x0096_ae90,
    0x00a2_96c0,
    0x00a2_f8a0,
    0x00a3_5850,
    0x00a3_6250,
    0x00a3_8df0,
    0x00a3_8e00,
    0x00a3_8e90,
    0x00a3_8f50,
    0x00a3_8f80,
    0x00a3_8fe0,
    0x00a3_9010,
    0x00a3_9030,
    0x00a3_90a0,
    0x00a3_c340,
    0x00a3_c390,
    0x00a3_c500,
    0x00a4_0520,
    0x00a4_7600,
    0x00a4_7770,
    0x00a5_2f00,
    0x00a5_31a0,
    0x00a5_3280,
    0x00a5_32d0,
    0x00a5_38b0,
    0x00a5_3c30,
    0x00a5_6560,
    0x00a5_9af0,
    0x00a5_9be0,
    0x00a5_a310,
    0x00a5_d2f0,
    0x00a5_d3a0,
    0x00a5_d3d0,
    0x00a5_d3f0,
    0x00a5_d430,
    0x00a5_d450,
    0x00a5_d470,
    0x00a5_d610,
    0x00a5_d680,
    0x00a5_d6e0,
    0x00a5_f860,
    0x00a6_2be0,
    0x00a6_3430,
    0x00a6_3460,
    0x00a6_41f0,
    0x00a6_45b0,
    0x00a6_4670,
    0x00a6_70c0,
    0x00a6_9720,
    0x00a6_9780,
    0x00a6_9800,
    0x00a6_98a0,
    0x00a6_9970,
    0x00a6_9990,
    0x00a6_cd30,
    0x00a6_d220,
    0x00a6_d290,
    0x00a6_d390,
    0x00a6_d450,
    0x00a6_de50,
    0x00a7_4780,
    0x00a7_d330,
    0x00a7_d370,
    0x00a7_d450,
    0x00a7_d490,
    0x00a7_d510,
    0x00a7_d550,
    0x00a7_d5a0,
    0x00a7_d5e0,
    0x00a7_f3f0,
    0x00a7_fd90,
    0x00a8_0580,
    0x00a8_0610,
    0x00a8_0680,
    0x00a8_0820,
    0x00a8_09b0,
    0x00a8_0a10,
    0x00a8_6bf0,
    0x00a8_6c30,
    0x00a8_9770,
    0x00a8_9af0,
    0x00a8_a9a0,
    0x00a8_a9b0,
    0x00a9_0180,
    0x00a9_63f0,
    0x00a9_6440,
    0x00a9_6460,
    0x00a9_6480,
    0x00a9_64a0,
    0x00a9_6800,
    0x00a9_6a30,
    0x00a9_6cf0,
    0x00a9_7290,
    0x00a9_7420,
    0x00a9_b120,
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
    0x00c3_12a0,
    0x00c3_12f0,
    0x00e7_4d40,
    0x00ec_44d0,
    0x00ec_6040,
    0x00ec_61c0,
    0x00ec_62c0,
    0x00ec_658f,
    0x00ec_9b00,
    0x00ec_adb8,
    0x00ec_ae6c,
];

pub fn cp9_diff(diff: Diff) -> Diff {
    diff.family(&particles::PARTICLES)
        .goes_by_address(CP9_BY_ADDRESS)
}

pub fn cp9_float_diff(diff: Diff) -> Diff {
    cp9_diff(diff).control_words(CP9_ROUNDING_BY_THREAD)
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

fn cp9_vt_handler(e: &mut Engine, a: &[u32], slot: u32) -> Ret {
    let this = a.first().copied().unwrap_or(0);
    let vt = e.mem.u32(this);
    let answer = e.mem.u32(vt.wrapping_add(CP9_VT_SLOTS).wrapping_add(slot));
    log(e, 0xc900 | slot, this);
    ret_u32(answer)
}

/// Maps the global pages and registers cross-family & unconverted stand-ins used by `gamebryo-041`
/// tests. Never registers any member of `particles::PARTICLES`.
pub fn setup_cp9_world(e: &mut Engine) {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0101_8000,
        0x0102_2000,
        0x0102_3000,
        0x0102_8000,
        0x0102_9000,
        0x0103_0000,
        0x0106_e000,
        0x0109_6000,
        0x0109_b000,
        0x010b_d000,
        0x010b_e000,
        0x010b_f000,
        0x010c_0000,
        0x011a_9000,
        0x011a_c000,
        0x011a_e000,
        0x011a_f000,
        0x011f_3000,
        0x011f_4000,
        0x011f_5000,
        0x011f_6000,
        0x0120_2000,
        0x0300_0000,
        0x0300_5000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u32(0x0101_5f5c, NO_TIME);
    e.mem.set_u32(0x0101_6248, 0.5f32.to_bits());
    e.mem.set_u64(0x0101_7a40, 100.0f64.to_bits());
    e.mem.set_u32(0x0101_81bc, 0.05f32.to_bits());
    e.mem.set_u32(0x0101_1d78, 0.0f32.to_bits());
    e.mem.set_u32(0x0101_6970, NO_TIME);
    e.mem.set_u32(0x0102_2958, 10000.0f32.to_bits());
    e.mem
        .set_u64(0x0102_31b0, f64::from(f32::from_bits(NO_TIME)).to_bits());
    e.mem.set_u64(0x0102_8338, 512.0f64.to_bits());
    e.mem.set_u64(0x0102_9790, 32767.0f64.to_bits());
    e.mem.set_u32(0x0101_62c0, 2.0f32.to_bits());
    e.mem.set_u64(0x0101_6ff0, 1.5f64.to_bits());
    e.mem.set_u32(0x0101_7718, 3.0f32.to_bits());
    e.mem.set_u64(0x0106_efa0, f64::from(1.6f32).to_bits());
    e.mem.set_u64(0x0103_01a8, 500.0f64.to_bits());
    e.mem.set_u32(0x011a_f218, 1.570_796_4f32.to_bits());
    e.mem.set_u32(0x011a_f21c, std::f32::consts::TAU.to_bits());
    words(e, 0x011a_f220, &[NO_TIME, NO_TIME, NO_TIME]);
    words(e, 0x011f_4288, &[0, 0, 0, 0]);
    for i in 0..512u32 {
        let angle = (i as f64) * std::f64::consts::TAU / 512.0;
        e.mem
            .set_u32(0x011f_4ae0 + 4 * i, (angle.cos() as f32).to_bits());
    }
    e.mem.set_u32(0x010b_fe38, f32::MAX.to_bits());
    e.mem.set_u64(0x010b_fee8, (1.0f64 / 30.0f64).to_bits());
    e.mem.set_u16(0x0109_6320, 0xffff);
    e.mem.set_u32(0x0109_6324, NO_TIME);
    e.mem.set_u32(0x0109_b220, 0);
    e.mem.set_u32(0x011a_e754, 0x010b_d550);
    e.mem.set_u32(0x011a_e758, 0x010b_d560);
    e.mem.set_u32(0x010b_eaf8, 0.001f32.to_bits());
    e.mem.set_u64(0x010b_eb00, (-21.0f64).to_bits());
    words(e, 0x011a_9448, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    words(e, 0x011a_946c, &[ONE, 0, 0]);
    words(e, 0x011a_9478, &[0, ONE, 0]);
    words(e, 0x011f_426c, &[0, 0, 0]);
    e.mem.set_u32(0x0120_24e0, 0x010b_d500);
    e.mem.set_u32(0x0120_24e8, 0x010b_d580);
    e.mem.set_u32(0x0120_2500, 0x010b_d680);
    e.mem.set_u32(0x0120_2508, 0x010b_d8a0);
    e.mem.set_u32(0x0120_2530, 0x010b_dc60);
    e.mem.set_u32(0x0120_2538, 0x010b_dd20);
    e.mem.set_u32(0x0120_2540, 0x010b_de70);
    e.mem.set_u32(0x0120_2548, 0x010b_df80);
    e.mem.set_u32(0x0120_2558, 0x010b_e240);
    e.mem.set_u32(0x0120_2560, 0x010b_e370);
    e.mem.set_u32(0x0120_2680, 0x010b_e520);
    e.mem.set_u32(0x0120_26b0, 0x010b_e9b0);
    e.mem.set_u32(0x0120_26b8, 0x010b_ea60);
    e.mem.set_u32(0x0120_26c8, 0x010b_eb20);
    e.mem.set_u32(0x0120_26d0, 0x010b_ebd0);
    e.mem.set_u32(0x0120_26d8, 0x010b_ecb0);
    e.mem.set_u32(0x0120_26e0, 0x010b_edb0);
    e.mem.set_u32(0x0120_26e8, 0x010b_eeb0);
    e.mem.set_u32(0x0120_26f0, 0x010b_efb0);
    e.mem.set_u32(0x0120_26f8, 0x010b_f0b0);
    e.mem.set_u32(0x0120_2700, 0x010b_f1a0);
    e.mem.set_u32(0x0120_2708, 0x010b_f2a0);
    e.mem.set_u32(0x0120_2710, 0x010b_f340);
    e.mem.set_u32(0x0120_2718, 0x010b_f440);
    e.mem.set_u32(0x0120_2720, 0x010b_f540);
    e.mem.set_u32(0x0120_2728, 0x010b_f640);
    e.mem.set_u32(0x0120_2730, 0x010b_f740);
    e.mem.set_u32(0x0120_2738, 0x010b_f840);
    e.mem.set_u32(0x0120_2740, 0x010b_f940);
    e.mem.set_u32(0x0120_2748, 0x010b_fa40);
    e.mem.set_u32(0x0120_2750, 0x010b_fb40);
    e.mem.set_u32(0x0120_2758, 0x010b_fc40);
    e.mem.set_u32(0x0120_2760, 0x010b_fd40);
    e.mem.set_u32(0x0120_2768, 0x010b_fe30);
    e.mem.set_u32(0x0120_2770, 0x010b_ff20);
    e.mem.set_u32(0x0120_2778, 0x010b_ffd8);
    e.mem.set_u32(0x0120_2780, 0x010c_0080);
    e.mem.set_u32(0x0120_2788, 0x010c_0120);
    e.mem.set_u32(0x0120_2790, 0x010c_01e0);
    e.mem.set_u32(0x0120_2798, 0x010c_0310);
    e.mem.set_u32(0x0120_27a0, 0x010c_03c0);
    e.mem.set_u32(0x0120_27a8, 0x010c_04c0);
    e.mem.set_u32(0x0120_27b0, 0x010c_05d0);
    e.mem.set_u32(0x0120_27b8, 0x010c_06d0);
    e.mem.set_u32(0x0120_27c0, 0x010c_07f0);
    e.mem.set_u32(0x0120_27c8, 0x010c_08c0);
    e.mem.set_u32(0x0120_27d0, 0x010c_09e0);
    e.mem.set_u32(0x0120_27d8, 0x010c_0a40);
    e.mem.set_u32(0x0120_27e0, 0x010c_0b50);
    e.mem.set_u32(0x0120_27e8, 0x010c_0c40);
    e.mem.set_u32(0x0120_27f0, 0x010c_0dc0);
    e.mem.set_u32(0x0120_27f8, 0x010c_0e50);
    e.mem.set_u32(0x0120_2518, 0x010b_da20);

    for slot in (0..CP9_VT_SLOTS).step_by(4) {
        e.register_double(CP9_VT_FN + slot, move |e, a| cp9_vt_handler(e, a, slot));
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
    e.register(0x00ec_61c0, |e, a| {
        let (dst, val, len) = (a[0], a[1] as u8, a[2].min(0x400));
        for i in 0..len {
            e.mem.set_u8(dst.wrapping_add(i), val);
        }
        ret_u32(dst)
    });
    e.register(0x00ec_6040, |_, a| ret_f(f64_arg(a, 0).sqrt()));

    // Viewer string makers & string array helpers.
    e.register(0x00a7_d330, |_, a| ret_u32(a[0] ^ 0x1001));
    e.register(0x00a7_d370, |_, a| ret_u32(a[0] ^ (a[1] << 4) ^ 0x2002));
    e.register(0x00a7_d450, |_, a| ret_u32(a[0] ^ (a[1] << 4) ^ 0x2802));
    e.register(0x00a7_d490, |_, a| ret_u32(a[0] ^ (a[1] << 4) ^ 0x3003));
    e.register(0x00a7_d510, |_, a| ret_u32(a[0] ^ a[1] ^ 0x4004));
    e.register(0x00a7_d550, |_, a| ret_u32(a[0] ^ a[1] ^ 0x5005));
    e.register(0x00a7_d5a0, |_, a| ret_u32(a[0] ^ a[1] ^ 0x5505));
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
        0x0040_1050u32,
        0x004a_0c10,
        0x004a_fc50,
        0x004b_0220,
        0x004b_0310,
        0x004b_4880,
        0x0052_ce40,
        0x0060_bef0,
        0x00a2_f8a0,
        0x00a3_5850,
        0x00a3_8e00,
        0x00a3_8e90,
        0x00a3_8f50,
        0x00a3_8f80,
        0x00a3_9010,
        0x00a3_90a0,
        0x00a3_c500,
        0x00a5_31a0,
        0x00a5_38b0,
        0x00a5_9be0,
        0x00a5_a310,
        0x00a5_d3a0,
        0x00a5_d3d0,
        0x00a5_d430,
        0x00a5_d450,
        0x00a5_d610,
        0x00a5_d6e0,
        0x00a6_2be0,
        0x00a6_41f0,
        0x00a6_45b0,
        0x00a6_4670,
        0x00a6_4df0,
        0x00a6_4ea0,
        0x00a6_70c0,
        0x00a6_9780,
        0x00a6_9800,
        0x00a6_98a0,
        0x00a6_cd30,
        0x00a6_d220,
        0x00a6_d290,
        0x00a6_d390,
        0x00a6_d450,
        0x00a6_de50,
        0x00a7_4780,
        0x00a7_f3f0,
        0x00a7_fd90,
        0x00a8_0580,
        0x00a8_0610,
        0x00a8_0680,
        0x00a8_0820,
        0x00a8_09b0,
        0x00a8_0a10,
        0x00a8_6bf0,
        0x00a8_9af0,
        0x00a8_a9a0,
        0x00a9_0180,
        0x00a9_63f0,
        0x00a9_6440,
        0x00a9_6460,
        0x00a9_6480,
        0x00a9_64a0,
        0x00a9_6800,
        0x00a9_6cf0,
        0x00a9_7290,
        0x00a9_7420,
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
        0x00c3_12a0,
        0x00c3_12f0,
        0x00e7_4d40,
        0x00ec_623a,
        0x00ec_658f,
        0x00a4_7600,
        0x00a4_7770,
        0x0052_5340,
    ] {
        e.register(addr, |_, _| Ret::default());
    }

    // Boolean base stand-ins controlled by `CP9_SCRATCH + 8`.
    for addr in [
        0x0043_b300u32,
        0x00a3_8df0,
        0x00a3_8fe0,
        0x00a3_9030,
        0x00a5_d2f0,
        0x00a5_d470,
        0x00a8_9770,
        0x00a8_a9b0,
        0x00a9_6a30,
        0x00a9_b190,
    ] {
        e.register(addr, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 8)));
    }
    e.register(0x004a_4c90, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 0x58)));
    e.register(0x00a6_9720, |_, a| ret_u32(a[0] ^ a[1] ^ 0x6720));
    e.register(0x00a2_96c0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[3]);
        e.mem.set_u32(a[0] + 8, a[4]);
        e.mem.set_u32(a[0] + 12, a[6] & 0xff);
        ret_u32(a[0])
    });

    // Math, transform, plane, clone and interpolator stand-ins for gamebryo-046.
    e.register(0x0040_4010, |_, a| {
        let x = f32::from_bits(a[0]);
        let y = f32::from_bits(a[1]);
        ret_f(f64::from(if x >= y { x } else { y }))
    });
    e.register(0x00ec_9b00, |_, a| ret_f(f64_arg(a, 0).powf(f64_arg(a, 2))));
    e.register(0x00ec_ae6c, |_, a| ret_f(f64_arg(a, 0).exp()));
    e.register(0x0063_9780, |e, _| {
        let r = e.mem.u32(CP9_SCRATCH + 0x54) as f32 / 32767.0;
        ret_f(f64::from(r))
    });
    e.register(0x0063_97c0, |_, _| ret_f(0.5));
    e.register(0x0045_7990, |e, a| {
        let [x, y, z] = [e.mem.f32(a[0]), e.mem.f32(a[0] + 4), e.mem.f32(a[0] + 8)];
        ret_f(f64::from((x * x + y * y + z * z).sqrt()))
    });
    e.register(0x004a_3760, |e, a| {
        let s = f32::from_bits(a[1]);
        for i in 0..3u32 {
            let v = e.mem.f32(a[2] + 4 * i) * s;
            e.mem.set_f32(a[0] + 4 * i, v);
        }
        ret_u32(a[0])
    });
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret_u32(a[0])
    });
    e.register(0x00ec_62c0, |_, a| ret_u32(f64_arg(a, 0) as i32 as u32));
    e.register(0x0045_7910, |e, a| {
        let x = f32::from_bits(e.mem.u32(a[0]));
        let y = f32::from_bits(e.mem.u32(a[0] + 4));
        let z = f32::from_bits(e.mem.u32(a[0] + 8));
        let len = (x * x + y * y + z * z).sqrt();
        if len > 0.0 {
            e.mem.set_u32(a[0], (x / len).to_bits());
            e.mem.set_u32(a[0] + 4, (y / len).to_bits());
            e.mem.set_u32(a[0] + 8, (z / len).to_bits());
        }
        ret_f(f64::from(len))
    });
    e.register(0x0053_d280, |e, a| {
        let d = f32::from_bits(a[2]);
        for i in 0..3u32 {
            let v = f32::from_bits(e.mem.u32(a[0] + 4 * i)) / d;
            e.mem.set_u32(a[1] + 4 * i, v.to_bits());
        }
        ret_u32(a[1])
    });
    e.register(0x0043_9090, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 0x34)));
    e.register(0x00a8_6c30, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 0x38)));
    e.register(0x00a3_6250, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 0x3c)));
    e.register(0x004b_4500, |e, a| {
        for i in 0..3u32 {
            let v = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u32(a[1])
    });
    e.register(0x0052_4c40, |e, a| {
        for i in 0..3u32 {
            let v = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u32(a[1])
    });
    e.register(0x0062_c250, |e, a| {
        for i in 0..13u32 {
            let v = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret_u32(a[1])
    });
    e.register(0x00a6_9970, |e, a| {
        for i in 0..3u32 {
            let v = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, v);
        }
        e.mem.set_u32(a[0] + 0x0c, a[2]);
        ret_u32(a[0])
    });
    e.register(0x00a6_9990, |e, a| {
        for i in 0..3u32 {
            let v = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, v);
        }
        e.mem.set_u32(a[0] + 0x0c, 0);
        ret_u32(a[0])
    });
    e.register(0x00a5_9af0, |_, a| ret_u32(a[0] ^ a[1] ^ 0x7007));
    for addr in [
        0x00a3_c340u32,
        0x00a3_c390,
        0x00a4_0520,
        0x00a5_2f00,
        0x00a5_3280,
        0x00a5_32d0,
        0x00a5_6560,
    ] {
        e.register(addr, |_, a| ret_u32(a[0]));
    }
    e.register(0x00a5_f860, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret_u32(a[0])
    });
    e.register(0x00a5_b690, |e, _| {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block, 2);
        ret_u32(block + 8)
    });
    e.register(0x00c1_beb0, |e, a| {
        let set = a[0];
        let wanted = a[1].max(1);
        let old_base = e.mem.u32(set);
        let old_size = e.mem.u32(set + 8);
        let new_base = e.mem.alloc(wanted.wrapping_mul(4));
        if old_base != 0 {
            for i in 0..old_size.min(wanted) {
                let w = e.mem.u32(old_base + 4 * i);
                e.mem.set_u32(new_base + 4 * i, w);
            }
        }
        e.mem.set_u32(set, new_base);
        e.mem.set_u32(set + 4, wanted);
        Ret::default()
    });
    e.register(0x00ec_adb8, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 0x54)));
    e.register(0x0065_3290, |e, a| {
        if e.mem.u32(CP9_SCRATCH + 0x48) != 0 {
            ret_u32(a[0])
        } else {
            ret_u32(0)
        }
    });
    e.register(0x00a5_d3f0, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 0x4c)));
    e.register(0x00a5_d680, |e, _| ret_u32(e.mem.u32(CP9_SCRATCH + 0x4c)));
    e.register(0x006e_5cc0, |e, a| {
        let ptr = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], ptr);
        ret_u32(a[0])
    });
    e.register(0x0041_68a0, |e, a| {
        for i in 0..9u32 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + (i as usize % 4)]);
        }
        ret_u32(a[0])
    });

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
