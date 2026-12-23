const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const CONSTANT_0101712C: u32 = 0x0101_712c;

const CONSTANT_010249D8: u32 = 0x0102_49d8;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{water_fft, SHADER};

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const TEXTURE_GET_TEXTURE_00BA3780: u32 = 0x00ba_3780;

const TEXTURE_RETURN_RENDERED_00BA39A0: u32 = 0x00ba_39a0;

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const SIZE_ARRAYS_00BA3F90: u32 = 0x00ba_3f90;

const PARAM_CONSTRUCT_00B8A9E0: u32 = 0x00b8_a9e0;

const PARAM_INIT_CONSTANT_MAP_00B8AB10: u32 = 0x00b8_ab10;

const SET_EFFECT_00BA3C70: u32 = 0x00ba_3c70;

const TLS_ALLOCATION_CONTEXT: u32 = 0x2b4;

const HALF_01016248: u32 = 0x0101_6248;

const PARAMETER_0120005C: u32 = 0x0120_005c;

const PARAMETER_01200060: u32 = 0x0120_0060;

const PARAMETER_01200064: u32 = 0x0120_0064;

const PARAMETER_01200068: u32 = 0x0120_0068;

const LARGE_GRID_01200059: u32 = 0x0120_0059;

const GRID_SIZE_01200054: u32 = 0x0120_0054;

const GRID_SHIFT_01200050: u32 = 0x0120_0050;

const FLAG_01200058: u32 = 0x0120_0058;

const INVERSE_SIZE_0120004C: u32 = 0x0120_004c;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;

const SPEED_011F940C: u32 = 0x011f_940c;

const DIVISOR_0104F2F0: u32 = 0x0104_f2f0;

const RAND_00ECADB8: u32 = 0x00ec_adb8;

const RAND_MAX_01029790: u32 = 0x0102_9790;

const TABLE_VALUES_011ADA18: u32 = 0x011a_da18;

const TABLE_THRESHOLDS_011ADA24: u32 = 0x011a_da24;

const PI_0101FF40: u32 = 0x0101_ff40;

const DEGREES_0104ED58: u32 = 0x0104_ed58;

const AMPLITUDE_DIVISOR_0108C160: u32 = 0x0108_c160;

const GRAVITY_010B7F30: u32 = 0x010b_7f30;

const DIVISOR_010731A8: u32 = 0x0107_31a8;

const MINUS_ONE_0101A6B0: u32 = 0x0101_a6b0;

const ZERO_01012060: u32 = 0x0101_2060;

const QUARTER_010290B0: u32 = 0x0102_90b0;

const COS_00EC9F70: u32 = 0x00ec_9f70;

const SIN_00ECA0A0: u32 = 0x00ec_a0a0;

const EXP_00ECAE6C: u32 = 0x00ec_ae6c;

const MEMSET_00EC61C0: u32 = 0x00ec_61c0;

const MEMCPY_00EC44D0: u32 = 0x00ec_44d0;

const FTOL_00EC62C0: u32 = 0x00ec_62c0;

const HALF_DOUBLE_01011588: u32 = 0x0101_1588;

const WORD_SCALE_010217D0: u32 = 0x0102_17d0;

const MINUS_TWO_PI_010B7F38: u32 = 0x010b_7f38;

const MINUS_TWO_0106D4C8: u32 = 0x0106_d4c8;

const WAVE_STEP_010B7F40: u32 = 0x010b_7f40;

const SQRT_00EC6040: u32 = 0x00ec_6040;

const TEXTURE_BORROW_00BA3840: u32 = 0x00ba_3840;

const SET_PIXEL_CONSTANT_00B8A790: u32 = 0x00b8_a790;

const SET_TEXTURE_00BA3CB0: u32 = 0x00ba_3cb0;

const TEXTURE_ASSIGN_00BA3940: u32 = 0x00ba_3940;

const PASS_STEP_010B7E98: u32 = 0x010b_7e98;

const PASS_OFFSET_010B7F48: u32 = 0x010b_7f48;

const FOUR_0101E570: u32 = 0x0101_e570;

fn f64_arg(a: &[u32]) -> f64 {
    f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
}

const LOCK_SLOT: u32 = 0x0e70_0000;

const UNLOCK_SLOT: u32 = 0x0e70_0004;

const D3D_SLOT: u32 = 0x0e70_0008;

const RENDER_SLOT: u32 = 0x0e70_000c;

const ACTIVE_SLOT: u32 = 0x0e70_0010;

fn rig(e: &mut Engine) {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_6000,
        0x0101_a000,
        0x0101_e000,
        0x0101_f000,
        0x0102_1000,
        0x0102_9000,
        0x0104_e000,
        0x0104_f000,
        0x0106_d000,
        0x0107_3000,
        0x0108_c000,
        0x010b_7000,
        0x011a_d000,
        0x011f_9000,
        0x0120_0000,
    ] {
        e.map(page, 0x1000);
    }
    for (addr, value) in [
        (HALF_DOUBLE_01011588, 0.5f64),
        (ZERO_01012060, 0.0),
        (MINUS_ONE_0101A6B0, -1.0),
        (PI_0101FF40, f64::from(std::f32::consts::PI)),
        (WORD_SCALE_010217D0, 65535.0),
        (RAND_MAX_01029790, 32767.0),
        (QUARTER_010290B0, 0.25),
        (DEGREES_0104ED58, 180.0),
        (DIVISOR_0104F2F0, 25.0),
        (MINUS_TWO_0106D4C8, -2.0),
        (DIVISOR_010731A8, 75.0),
        (AMPLITUDE_DIVISOR_0108C160, 100000.0),
        (GRAVITY_010B7F30, f64::from(9.81f32)),
        (MINUS_TWO_PI_010B7F38, -f64::from(std::f32::consts::TAU)),
        (PASS_STEP_010B7E98, 0.0625),
        (WAVE_STEP_010B7F40, f64::from(std::f32::consts::TAU / 128.0)),
        (PASS_OFFSET_010B7F48, 0.03125),
    ] {
        e.set_global(addr, value);
    }
    e.set_global(HALF_01016248, 0.5f32);
    e.set_global(FOUR_0101E570, 4.0f32);
    for k in 0..8u32 {
        e.set_global(TABLE_VALUES_011ADA18 + 8 * k, (k + 1) as f32);
        e.set_global(TABLE_THRESHOLDS_011ADA24 + 8 * k, 2.0f32);
    }
    e.register(SQRT_00EC6040, |_, a| f64_arg(a).sqrt().into_ret());
    e.register(SIN_00ECA0A0, |_, a| f64_arg(a).sin().into_ret());
    e.register(COS_00EC9F70, |_, a| f64_arg(a).cos().into_ret());
    e.register(EXP_00ECAE6C, |_, a| f64_arg(a).exp().into_ret());
    e.register(RAND_00ECADB8, |_, _| 16383u32.into_ret());
    e.register(FTOL_00EC62C0, |_, a| {
        engine_core::x87::fistp_chop(f64_arg(a)).into_ret()
    });
    e.register(MEMSET_00EC61C0, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(MEMCPY_00EC44D0, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(MEMORY_DEALLOCATE_00AA4060, |_, _| Ret::default());

    e.register(TEXTURE_GET_TEXTURE_00BA3780, |e, a| {
        e.mem.u32(a[0] + 4).into_ret()
    });
    e.register(D3D_SLOT, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register(LOCK_SLOT, |e, a| {
        let bits = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[2] + 4, bits);
        Ret::default()
    });
    e.register(UNLOCK_SLOT, |_, _| Ret::default());
}

fn locked_texture(e: &mut Engine, holder: u32, bytes: u32) -> u32 {
    let d3d_vtable = e.mem.alloc(0x60);
    e.mem.set_u32(d3d_vtable + 0x4c, LOCK_SLOT);
    e.mem.set_u32(d3d_vtable + 0x50, UNLOCK_SLOT);
    let d3d = e.mem.alloc(0xc);
    e.mem.set_u32(d3d, d3d_vtable);
    let bits = e.mem.alloc(bytes);
    e.mem.set_u32(d3d + 8, bits);
    let data_vtable = e.mem.alloc(0xa0);
    e.mem.set_u32(data_vtable + 0x9c, D3D_SLOT);
    let data = e.mem.alloc(0xc);
    e.mem.set_u32(data, data_vtable);
    e.mem.set_u32(data + 8, d3d);
    let texture = e.mem.alloc(0x28);
    e.mem.set_u32(texture + 0x24, data);
    e.mem.set_u32(holder + 4, texture);
    bits
}

fn rows(e: &mut Engine, this: u32, n: u32) {
    for (offset, start) in [(0xa8u32, 0.0f32), (0xac, 100.0)] {
        let array = e.mem.alloc(4 * (n + 1));
        for row in 0..=n {
            let block = e.mem.alloc(4 * (n + 1));
            for column in 0..=n {
                let value = start + (row * 10 + column) as f32;
                e.mem.set_f32(block + 4 * column, value);
            }
            e.mem.set_u32(array + 4 * row, block);
        }
        e.mem.set_u32(this + offset, array);
    }
}

fn spectrum_rig(e: &mut Engine, n: u32, large: u8) -> (u32,) {
    rig(e);
    e.set_global(GRID_SIZE_01200054, n);
    e.set_global(LARGE_GRID_01200059, large);
    e.set_global(PARAMETER_01200064, 0.0f32);
    e.set_global(PARAMETER_01200060, 100000.0f32);
    e.set_global(PARAMETER_01200068, 10.0f32);

    e.set_global(TABLE_VALUES_011ADA18, 3.0f32);
    let this = e.mem.alloc(0xc0);
    rows(e, this, n);
    locked_texture(e, this + 0x58, 4 * n * n);
    locked_texture(e, this + 0x68, 16 * n * n);
    (this,)
}

fn render_rig(e: &mut Engine, passes: u32, flag: u8) -> (u32, Vec<u32>) {
    rig(e);
    e.set_global(GRID_SHIFT_01200050, passes);
    e.set_global(FLAG_01200058, flag);
    e.set_global(INVERSE_SIZE_0120004C, 0.25f32);
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x1c, ACTIVE_SLOT);
    let this = e.mem.alloc(0xc0);
    e.mem.set_u32(this, vtable);
    e.mem.set_u8(this + 0xb8, 1);
    e.mem.set_f32(this + 0xb0, 1.5);
    let effect_vtable = e.mem.alloc(8);
    e.mem.set_u32(effect_vtable + 4, RENDER_SLOT);
    let effects_list = e.mem.alloc(0x1c);
    let params = e.mem.alloc(0x1c);
    let mut effects = vec![];
    for index in 0..7u32 {
        let effect = e.mem.alloc(0x100) + 0x6c;
        e.mem.set_u32(effect, effect_vtable);
        e.mem.set_u32(effects_list + 4 * index, effect);
        e.mem.set_u32(params + 4 * index, 0x700 + index);
        effects.push(effect);
    }
    e.mem.set_u32(this + 0xc, effects_list);
    e.mem.set_u32(this + 0x1c, params);
    let textures = e.mem.alloc(8);
    e.mem.set_u32(textures, 0x800);
    e.mem.set_u32(textures + 4, 0x804);
    e.mem.set_u32(this + 0x2c, textures);
    e.register(ACTIVE_SLOT, |_, _| 0x2au32.into_ret());
    e.register(TEXTURE_GET_TEXTURE_00BA3780, |_, _| 1u32.into_ret());
    for target in [
        RENDER_SLOT,
        TEXTURE_BORROW_00BA3840,
        TEXTURE_RETURN_RENDERED_00BA39A0,
        TEXTURE_DESTRUCT_00BA3A00,
        TEXTURE_ASSIGN_00BA3940,
        SET_PIXEL_CONSTANT_00B8A790,
        SET_TEXTURE_00BA3CB0,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    (this, effects)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn free_texture_memory() {
    Diff::new(entry!(0x00ba_1250, water_fft::free_texture_memory(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.register(TEXTURE_GET_TEXTURE_00BA3780, |e, a| {
                e.mem.u32(a[0] + 4).into_ret()
            });
            e.register(TEXTURE_RETURN_RENDERED_00BA39A0, |_, _| Ret::default());
            let this = e.mem.alloc(0xbc);
            for offset in [0x88u32, 0x58] {
                e.mem.set_u32(this + offset + 4, 0x77);
            }
            e.mem.set_u8(this + 0xb8, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00ba_1770, water_fft::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            e.map(0x0e70_0000, 0x1000);
            e.mem.write(0x0e70_0000, &[0xcc; 0x1000]);
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            let mut next = 0x0e70_0000u32;
            e.register_double(PARAM_CONSTRUCT_00B8A9E0, move |_, _| {
                next += 0x100;
                next.into_ret()
            });
            for callee in [
                SIZE_ARRAYS_00BA3F90,
                ARRAY_SET_SIZE_00A90180,
                PARAM_INIT_CONSTANT_MAP_00B8AB10,
                ARRAY_SET_AT_00BA3AA0,
                SET_EFFECT_00BA3C70,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0xbc);
            let manager = e.mem.alloc(0x10);
            let effects = e.mem.alloc(0x190);
            for index in 0..7u32 {
                e.mem
                    .set_u32(effects + 0x174 + 4 * index, 0x0e71_0000 + index);
            }
            e.mem.set_u32(manager + 8, effects);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn active() {
    Diff::new(entry!(0x00ba_13b0, water_fft::active(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.set_global(SPEED_011F940C, 50.0f32);
            e.set_global(PARAMETER_0120005C, 3.0f32);
            let this = e.mem.alloc(0xc0);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn random() {
    Diff::new(entry!(0x00ba_13d0, water_fft::random(f32, f32) -> f32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            args![10.0f32, 2.0f32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_13d0, water_fft::random(f32, f32) -> f32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(RAND_00ECADB8, |_, _| 32767u32.into_ret());
            e.set_global(TABLE_THRESHOLDS_011ADA24, 0.25f32);
            e.set_global(TABLE_THRESHOLDS_011ADA24 + 8, 0.75f32);
            args![1.0f32, 2.0f32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_13d0, water_fft::random(f32, f32) -> f32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.set_global(TABLE_THRESHOLDS_011ADA24, 0.25f32);
            e.set_global(TABLE_THRESHOLDS_011ADA24 + 8, 0.75f32);
            e.register(RAND_00ECADB8, |_, _| 0u32.into_ret());
            args![0.0f32, 1.0f32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn spectrum() {
    Diff::new(entry!(0x00ba_1480, water_fft::spectrum(Ptr, f32, f32) -> f32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.set_global(PARAMETER_01200064, 0.0f32);
            e.set_global(PARAMETER_01200060, 100000.0f32);
            e.set_global(PARAMETER_01200068, 3.0f32);
            e.register(EXP_00ECAE6C, |_, _| 0.5f64.into_ret());
            let this = e.mem.alloc(4);
            args![this, 1.0f32, 0.0f32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_1480, water_fft::spectrum(Ptr, f32, f32) -> f32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.set_global(PARAMETER_01200064, 0.0f32);
            e.set_global(PARAMETER_01200060, 100000.0f32);
            e.set_global(PARAMETER_01200068, 3.0f32);
            e.register(EXP_00ECAE6C, |_, _| 0.5f64.into_ret());
            let this = e.mem.alloc(4);
            args![this, -1.0f32, 0.0f32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_1480, water_fft::spectrum(Ptr, f32, f32) -> f32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.set_global(PARAMETER_01200064, 0.0f32);
            e.set_global(PARAMETER_01200060, 100000.0f32);
            e.set_global(PARAMETER_01200068, 3.0f32);
            e.register(EXP_00ECAE6C, |_, _| 0.5f64.into_ret());
            let this = e.mem.alloc(4);
            e.register(COS_00EC9F70, |_, _| 0.0f64.into_ret());
            e.register(SIN_00ECA0A0, |_, _| 1.0f64.into_ret());
            args![this, 0.0f32, 2.0f32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn fill_utility() {
    Diff::new(entry!(0x00ba_1ac0, water_fft::fill_utility(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0xc0);
            let _reversal = locked_texture(e, this + 0x88, 8);
            let _butterfly = locked_texture(e, this + 0x78, 4 << 8);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 5);
            args![this, 4u32, 2u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn copy_spectrum() {
    Diff::new(entry!(0x00ba_1f20, water_fft::copy_spectrum(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.set_global(GRID_SIZE_01200054, 2u32);
            let this = e.mem.alloc(0xc0);
            rows(e, this, 2);
            let _heights = locked_texture(e, this + 0x58, 16);
            let _amplitudes = locked_texture(e, this + 0x68, 64);
            let refill = e.mem.alloc(4);
            e.mem.set_u8(refill, 1);
            args![this, refill].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_1f20, water_fft::copy_spectrum(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.set_global(GRID_SIZE_01200054, 2u32);
            let this = e.mem.alloc(0xc0);
            rows(e, this, 2);
            let heights = locked_texture(e, this + 0x58, 16);
            let _amplitudes = locked_texture(e, this + 0x68, 64);
            let refill = e.mem.alloc(4);
            e.mem.set_u8(refill, 1);

            e.mem.set_f32(heights, 7.0);
            args![this, refill].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_constants() {
    Diff::new(entry!(0x00ba_20e0, water_fft::update_constants(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this,) = spectrum_rig(e, 2, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_20e0, water_fft::update_constants(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this,) = spectrum_rig(e, 64, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_buffers() {
    Diff::new(entry!(0x00ba_2590, water_fft::update_buffers(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this,) = spectrum_rig(e, 2, 0);
            locked_texture(e, this + 0x88, 8);
            locked_texture(e, this + 0x78, 2 << 8);
            e.set_global(GRID_SHIFT_01200050, 1u32);
            e.mem.set_u32(this + 0xa8, 0);
            e.mem.set_u32(this + 0xac, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn initialize() {
    Diff::new(entry!(0x00ba_26f0, water_fft::initialize(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this,) = spectrum_rig(e, 2, 0);
            locked_texture(e, this + 0x88, 8);
            locked_texture(e, this + 0x78, 2 << 8);
            e.set_global(GRID_SHIFT_01200050, 1u32);
            let kept = e.mem.u32(this + 0x58 + 4);
            e.mem.set_u32(this + 0x58 + 4, 0);
            e.set_global(0x0120_0f00, kept);
            e.register(TEXTURE_BORROW_00BA3840, |e, a| {
                let texture = e.mem.u32(0x0120_0f00);
                e.mem.set_u32(a[0] + 4, texture);
                Ret::default()
            });
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn render() {
    Diff::new(entry!(
        0x00ba_2760,
        water_fft::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _effects) = render_rig(e, 2, 1);
        e.mem.set_u8(this + 5, 1);
        args![this, 0x11u32, 0x22u32, 0x33u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_2760,
        water_fft::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _effects) = render_rig(e, 0, 0);
        args![this, 0u32, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00ba_12d0, water_fft::destroy(Ptr)))
        .with(check)
        .setup(move |e, _| {
            for callee in [
                ARRAY_SET_AT_00BA3AA0,
                EFFECT_DESTRUCT_00BA3D30,
                MEMORY_DEALLOCATE_00AA4060,
                TEXTURE_DESTRUCT_00BA3A00,
                0x0e6e_0000,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            e.put_vtable(0x0e6f_0000, &[0x0e6e_0000]);

            let this = e.mem.alloc(0xbc);
            let list = e.mem.alloc(0x30);
            let param = e.mem.alloc(8);
            e.mem.set_u32(param, 0x0e6f_0000);
            e.mem.set_u32(list + 4 * 0xb, param);
            e.mem.set_u32(this + 0x1c, list);

            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    for large in [0u8, 1] {
        Diff::new(entry!(0x00ba_15e0, water_fft::construct(Ptr) ->Ptr))
            .with(check)
            .setup(move |e, _| {
                e.register(EFFECT_CONSTRUCT_00BA4080, |_, a| a[0].into_ret());
                e.register(ARRAY_SET_SIZE_00A90180, |_, a| a[0].into_ret());
                for page in [0x0101_7000u32, 0x0102_4000, 0x0101_6000, 0x0120_0000] {
                    e.map(page, 0x1000);
                }
                e.set_global(CONSTANT_0101712C, 5.0f32);
                e.set_global(CONSTANT_010249D8, 0x7f80_0002u32);
                e.set_global(HALF_01016248, 0.5f32);
                e.set_global(LARGE_GRID_01200059, large);

                let this = e.mem.alloc(0xb8);
                e.mem.write(this, &[0xcc; 0xb8]);

                vec![this]
            })
            .run()
            .assert_same();
    }
}
