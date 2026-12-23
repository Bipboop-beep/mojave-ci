use engine_core::prelude::*;
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};

pub(super) const ROUNDING_BY_THREAD: &[u16] = &[MAIN_THREAD, OTHER_THREADS, 0x047f, 0x087f, 0x0c7f];

pub(super) const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
pub(super) const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
pub(super) const NI_ALLOC: u32 = 0x00aa_1070;
pub(super) const NI_FREE: u32 = 0x00aa_10f0;
pub(super) const NI_SPRINTF: u32 = 0x00a3_05b0;
pub(super) const STRINGS_GROW: u32 = 0x0096_ad30;
pub(super) const STRINGS_SET_AT: u32 = 0x0096_ae90;
pub(super) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
pub(super) const UNITIZE: u32 = 0x004a_0c10;
pub(super) const UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
pub(super) const POINTS_EQUAL: u32 = 0x0043_90c0;

pub(super) const FAKE_READ: u32 = 0x00fa_0100;
pub(super) const FAKE_WRITE: u32 = 0x00fa_0104;
pub(super) const FAKE_DTOR: u32 = 0x00fa_0108;

pub(super) fn map_collision_globals(e: &mut Engine) {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_4000,
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0101_d000,
        0x0102_9000,
        0x0103_2000,
        0x0104_d000,
        0x0109_5000,
        0x0109_9000,
        0x0109_a000,
        0x010c_b000,
        0x010f_1000,
        0x011a_9000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f32(0x0101_1d78, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f32(0x0101_41cc, 0.0001);
    e.mem.set_u32(0x0101_5f5c, 0xff7f_ffff);
    e.mem.set_u32(0x0101_6970, 0x7f7f_ffff);
    e.mem.set_u64(0x0101_6978, 0x3f50_624d_e000_0000);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_u64(0x0101_7cf8, 0x3eb0_c6f7_a000_0000);
    e.mem.set_u32(0x0101_7d00, 0x3a83_126f);
    e.mem.set_u64(0x0101_dae8, 0x3ee4_f8b5_8000_0000);
    e.mem.set_f64(0x0102_90b0, 0.25);
    e.mem.set_u64(0x0103_2980, 0x3f1a_36e2_e000_0000);
    e.mem.set_u32(0x0104_da4c, 0x3400_0000);
    e.mem.set_f32(0x0109_59f4, 1e-6);
    e.mem.set_f64(0x0109_9ee0, f64::from(1.0f32 / 3.0f32));
    e.mem.set_u64(0x0109_a3a0, 0x3e7a_d7f2_a000_0000);
    e.mem.set_u64(0x010c_b650, 0xbfef_fffd_e000_0000);
    e.mem.set_u32(0x010f_1a7c, 0x7f7f_ffff);
    e.mem.set_f32(0x011a_9478, 0.0);
    e.mem.set_f32(0x011a_947c, 0.0);
    e.mem.set_f32(0x011a_9480, 1.0);
    e.mem.set_f32(0x011f_426c, 0.0);
    e.mem.set_f32(0x011f_4270, 0.0);
    e.mem.set_f32(0x011f_4274, 0.0);
}

pub(super) fn alloc_floats(e: &mut Engine, values: &[f32]) -> u32 {
    let at = e.mem.alloc((4 * values.len() as u32).max(4));
    for (i, v) in values.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *v);
    }
    at
}

pub(super) fn alloc_cstr(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    for (i, &b) in text.iter().enumerate() {
        e.mem.set_u8(at + i as u32, b);
    }
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

pub(super) fn alloc_stream(e: &mut Engine) -> u32 {
    let stream = e.mem.alloc(0x280);
    let binary = e.mem.alloc(0x18);
    e.mem.set_u32(binary + 4, 0x10);
    e.mem.set_u32(binary + 8, FAKE_READ);
    e.mem.set_u32(binary + 0x0c, FAKE_WRITE);
    e.mem.set_u32(stream + 0x24c, binary);
    e.mem.set_u32(stream + 0x250, binary);
    e.register(FAKE_READ, |e, a| {
        let len = a[2];
        for i in (0..len).step_by(4) {
            e.mem.set_f32(a[1] + i, 1.25 + (i as f32) * 0.5);
        }
        len.into_ret()
    });
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    stream
}

pub(super) fn register_alloc_stubs(e: &mut Engine, allow_alloc: bool) {
    e.register_double(MEMORY_ALLOCATE, move |e, a| {
        if allow_alloc {
            e.mem.alloc(a[1].max(4)).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
}

pub(super) fn register_unitize_stubs(e: &mut Engine) {
    e.register(UNITIZE, |e, a| {
        let p = a[0];
        let x = f64::from(e.mem.f32(p));
        let y = f64::from(e.mem.f32(p + 4));
        let z = f64::from(e.mem.f32(p + 8));
        let len = (x * x + y * y + z * z).sqrt();
        if len > 1e-6 {
            e.mem.set_f32(p, (x / len) as f32);
            e.mem.set_f32(p + 4, (y / len) as f32);
            e.mem.set_f32(p + 8, (z / len) as f32);
        } else {
            e.mem.set_f32(p, 0.0);
            e.mem.set_f32(p + 4, 0.0);
            e.mem.set_f32(p + 8, 0.0);
        }
        Ret::default()
    });
    e.register(UNITIZE_GET_LENGTH, |e, a| {
        let p = a[0];
        let x = f64::from(e.mem.f32(p));
        let y = f64::from(e.mem.f32(p + 4));
        let z = f64::from(e.mem.f32(p + 8));
        let len = (x * x + y * y + z * z).sqrt();
        if len > 1e-6 {
            e.mem.set_f32(p, (x / len) as f32);
            e.mem.set_f32(p + 4, (y / len) as f32);
            e.mem.set_f32(p + 8, (z / len) as f32);
        } else {
            e.mem.set_f32(p, 0.0);
            e.mem.set_f32(p + 4, 0.0);
            e.mem.set_f32(p + 8, 0.0);
        }
        Ret {
            st0: len,
            ..Ret::default()
        }
    });
}

pub(super) fn register_viewer_stubs(e: &mut Engine) {
    e.register(NI_SPRINTF, |e, a| {
        e.mem.set_u32(a[0], a[2]);
        Ret::default()
    });
    e.register(STRINGS_GROW, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1].to_le_bytes()[0] as u16);
        Ret::default()
    });
    e.register(STRINGS_SET_AT, |e, a| {
        let idx = a[1];
        let val = e.mem.u32(a[2]);
        let base = e.mem.u32(a[0] + 4);
        if base != 0 {
            e.mem.set_u32(base + idx * 4, val);
        }
        e.mem
            .set_u16(a[0] + 0x0a, (idx + 1).to_le_bytes()[0] as u16);
        Ret::default()
    });
}

pub(super) fn alloc_viewer_strings(e: &mut Engine, cap: u16) -> u32 {
    let arr = e.mem.alloc(0x14);
    let data = e.mem.alloc(0x40);
    e.mem.set_u32(arr + 4, data);
    e.mem.set_u16(arr + 8, cap);
    e.mem.set_u16(arr + 0x0a, 0);
    e.mem.set_u16(arr + 0x0c, 0);
    e.mem.set_u16(arr + 0x0e, 4);
    arr
}

pub(super) fn register_ref_release_stubs(e: &mut Engine) {
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    e.register(FAKE_DTOR, |_, _| Ret::default());
}
