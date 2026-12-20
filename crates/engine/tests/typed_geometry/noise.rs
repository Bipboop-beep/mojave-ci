use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::geometry::{noise, GEOMETRY};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&GEOMETRY)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::particles::PARTICLES)
        .goes_by_address(&[0x00c6_5530, 0x00c6_55d0])
}

fn constants(e: &mut Engine) {
    for page in [0x0101_1000, 0x0101_2000, 0x0101_5000, 0x0101_7000] {
        e.map(page, 0x1000);
    }
    for page in [
        0x0102_0000,
        0x0102_3000,
        0x0103_4000,
        0x0120_3000,
        0x0120_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(SIX, 6.0f64);
    e.set_global(FIFTEEN, 15.0f64);
    e.set_global(TEN, 10.0f64);
    e.set_global(ZERO, 0.0f64);
    e.set_global(TWO_HUNDRED_FIFTY_SIX, 256.0f64);
    e.set_global(OFFSET, 4096.0f64);
    e.set_global(ONE, 1.0f64);

    e.register(RAND, |e, _| {
        let next = e.mem.u32(0x0120_4370).wrapping_add(37);
        e.mem.set_u32(0x0120_4370, next);
        next.into_ret()
    });
    e.register(FTOL, |_, a| {
        engine_core::x87::fistp_chop(f64::take(a, &mut 0)).into_ret()
    });
}

#[test]
fn curves() {
    Diff::new(entry!(0x00c5_d2b0, noise::fade(f32) -> f32))
        .with(check)
        .inputs(&[Input::Of(&[
            0,
            0x3e80_0000,
            0x3f00_0000,
            0x3f80_0000,
            0xbf00_0000,
        ])])
        .setup(|e, c| {
            constants(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_d300, noise::interpolate(f32, f32, f32) -> f32))
        .with(check)
        .inputs(&[Input::Of(&[
            0,
            0x3e80_0000,
            0x3f00_0000,
            0x3f80_0000,
            0xbf00_0000,
        ])])
        .setup(|e, c| {
            constants(e);
            vec![c.word(0), 0xc000_0000, 0x4080_0000]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_d320, noise::sample(f32) -> f32))
        .with(check)
        .inputs(&[
            Input::Of(&[0, 0x3f80_0000, 0x7fc0_0000]),
            Input::Of(&[0xbf00_0000, 0x3e80_0000, 0x437f_8000]),
        ])
        .setup(|e, c| {
            constants(e);
            e.mem.set_u32(TABLES_BUILT, c.word(0));
            for i in 0..256 {
                e.mem.set_u32(PERMUTATION + i * 4, i);
                e.mem
                    .set_f32(GRADIENTS + i * 4, if i % 2 == 0 { 0.5 } else { -0.25 });
            }
            vec![c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn registries() {
    Diff::new(entry!(0x00c5_d4e0, noise::startup()))
        .with(check)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(REGISTRIES_STARTED, 1);
            e.mem.set_u8(REGISTRIES_STARTED, c.word(0).to_le_bytes()[0]);
            for addr in [
                0x00c6_5530,
                0x00c5_5200,
                0x00c5_46c0,
                0x00c6_18f0,
                0x00c5_f240,
                0x00c6_16c0,
                0x00c4_3500,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            vec![]
        })
        .goes_by_address(&[0x00c5_5200, 0x00c5_46c0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_d520, noise::shutdown()))
        .with(check)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(REGISTRIES_STARTED, 1);
            e.mem.set_u8(REGISTRIES_STARTED, c.word(0).to_le_bytes()[0]);
            for addr in [
                0x00c6_55d0,
                0x00c5_52a0,
                0x00c5_4760,
                0x00c6_1990,
                0x00c5_f2e0,
                0x00c6_1760,
                0x00c4_35a0,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            vec![]
        })
        .goes_by_address(&[0x00c5_52a0, 0x00c5_4760])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_d560, noise::lookup(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let p = e.mem.alloc(8);
            let vt = e.mem.alloc(0xa0);
            e.mem.set_u32(p, vt);
            e.mem.set_u32(vt + 0x9c, 0x00ee_1212);
            e.mem.set_u32(p + 4, 0x314);
            e.register(0x00ee_1212, |_, a| (a[0] + 4).into_ret());
            for addr in [ARCHIVE_GET_PATH, ARCHIVE_SPLIT_PATH, ARCHIVE_LOOKUP] {
                e.register(addr, |_, _| 0xbeefu32.into_ret());
            }
            vec![p]
        })
        .run()
        .assert_same();
}

const ARCHIVE_GET_PATH: u32 = 0x00af_4200;
const ARCHIVE_LOOKUP: u32 = 0x00af_6540;
const ARCHIVE_SPLIT_PATH: u32 = 0x00af_d270;
const FIFTEEN: u32 = 0x0101_5a38;
const FTOL: u32 = 0x00ec_62c0;
const GRADIENTS: u32 = 0x0120_3350;
const OFFSET: u32 = 0x0101_7a10;
const ONE: u32 = 0x0101_2070;
const PERMUTATION: u32 = 0x0120_3b58;
const RAND: u32 = 0x00ec_adb8;
const REGISTRIES_STARTED: u32 = 0x0120_4364;
const SIX: u32 = 0x0103_4208;
const TABLES_BUILT: u32 = 0x0120_4360;
const TEN: u32 = 0x0102_0758;
const TWO_HUNDRED_FIFTY_SIX: u32 = 0x0102_31d8;
const ZERO: u32 = 0x0101_2060;
