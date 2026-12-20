use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{radial_tile, DISPATCH};

const ZERO_DOUBLE: u32 = 0x0101_2060;
const INTERFACE_GET_MENUS_ROOT: u32 = 0x0070_6cd0;
const STRING_SET: u32 = 0x0040_37f0;
const TILE_IMAGE_CONSTRUCT: u32 = 0x0070_b5d0;
const TILE_IMAGE_DESTRUCT: u32 = 0x0070_b6c0;
const TILE_GET_FLOAT_00A011B0: u32 = 0x00a0_11b0;
const INTERFACE_GET_REAL_SCREEN_WIDTH: u32 = 0x0070_6e40;
const TILE_GET_VALUE: u32 = 0x00a0_0f30;
const CRT_ANGLE_00EC9010: u32 = 0x00ec_9010;
const CRT_MAGNITUDE_00EC6054: u32 = 0x00ec_6054;
const STRING_FORMAT_00406F60: u32 = 0x0040_6f60;
const PRINT_MESSAGE_005B5E40: u32 = 0x005b_5e40;
const ANGLE_LEFT_FLOAT: u32 = 0x0107_1e28;
const ANGLE_RIGHT_FLOAT: u32 = 0x0107_1e2c;
const HALF_TURN_DOUBLE: u32 = 0x0107_1e60;
const FULL_TURN_DOUBLE: u32 = 0x0109_57a0;

fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&engine_typed::magic::MAGIC)
}

#[test]
fn construct() {
    Diff::new(entry!(0x00a2_1660, radial_tile::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(TILE_IMAGE_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], 0x1111_1111);
                Ret::default()
            });
            let this = e.mem.alloc(0x60);

            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00a2_1690, radial_tile::destroy(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(TILE_IMAGE_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x60);

            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn contains() {
    Diff::new(entry!(0x00a2_16b0, radial_tile::contains(Ptr, f32, f32) -> bool))
        .with(check)
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let this = setup(e);
            let (x, y): (f32, f32) = match c.word(0) {
                0 => (60., 40.),
                1 => (14., 32.),
                2 => (60., 48.),
                3 => (10., 40.),
                4 => (20., 40.),
                5 => (222., 40.),
                _ => {
                    e.register(INTERFACE_GET_REAL_SCREEN_WIDTH, |_, _| st0(0.));
                    (0.046875, 0.03125)
                }
            };
            args![this, x, y].to_vec()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a2_16b0, radial_tile::contains(Ptr, f32, f32) -> bool))
        .with(check)
        .setup(|e, _| {
            let this = setup(e);
            e.register(TILE_GET_VALUE, |_, _| Ret::default());

            // Unscaled (30, 20) is 20 right of the centre.
            args![this, 30.0f32, 20.0f32].to_vec()
        })
        .run()
        .assert_same();
}

fn st0(v: f64) -> Ret {
    Ret {
        st0: v,
        ..Ret::default()
    }
}
fn setup(e: &mut Engine) -> u32 {
    e.map(ZERO_DOUBLE, 8);
    e.map(0x0107_1e00, 0x100);
    e.map(0x0109_5700, 0x100);
    e.set_global::<u32>(ANGLE_LEFT_FLOAT, 4.5f32.to_bits());
    e.set_global::<u32>(ANGLE_RIGHT_FLOAT, 1.5f32.to_bits());
    e.set_global::<u64>(HALF_TURN_DOUBLE, 3.25f64.to_bits());
    e.set_global::<u64>(FULL_TURN_DOUBLE, 6.5f64.to_bits());
    e.register(TILE_GET_FLOAT_00A011B0, |_, w| {
        st0(match w[1] {
            0x1004 => 10.0,
            0x1005 => 20.0,
            0x1006 => 0.0,
            0x1007 => 7.0,
            0x1008 => 1.0,
            _ => 100.0,
        })
    });
    e.register(INTERFACE_GET_REAL_SCREEN_WIDTH, |_, _| st0(1280.0));
    e.register(INTERFACE_GET_MENUS_ROOT, |_, _| Ret {
        eax: 0x0300_0000,
        ..Ret::default()
    });
    let value = e.mem.alloc(0x10);
    e.mem.set_f32(value + 8, 640.0);
    e.register_double(TILE_GET_VALUE, move |_, _| Ret {
        eax: value,
        ..Ret::default()
    });
    e.register(CRT_ANGLE_00EC9010, |_, _| st0(2.0));
    e.register(CRT_MAGNITUDE_00EC6054, |_, w| {
        st0(f64::from_bits(u64::from(w[0]) | u64::from(w[1]) << 32).sqrt())
    });
    e.register(STRING_FORMAT_00406F60, |_, _| Ret::default());
    e.register(PRINT_MESSAGE_005B5E40, |_, _| Ret::default());
    e.register(STRING_SET, |_, _| Ret::default());
    e.mem.alloc(0x40)
}
