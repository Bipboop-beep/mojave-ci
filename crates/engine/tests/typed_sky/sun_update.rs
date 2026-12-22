//! The sun's update: its height, brightness and glare over the day and night, the glare's fade by
//! what hides the sun, the light indoors, and the host's turn of the light.
use super::answers::*;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::sky::{sun_update, SKY};

const CALLEES: &[u32] = &[
    0x0040_3e20,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_8860,
    0x0041_4430,
    0x0043_b5d0,
    0x0043_c490,
    0x0043_f850,
    0x0043_f8d0,
    0x0043_fa80,
    0x0044_0460,
    0x0044_0490,
    0x0044_1110,
    0x0044_edb0,
    0x0045_0410,
    0x0045_0f90,
    0x0045_c670,
    0x0046_1110,
    0x0047_69c0,
    0x0047_6c90,
    0x004a_0c10,
    0x004b_c280,
    0x004b_c2e0,
    0x004d_d130,
    0x004e_2180,
    0x004e_a950,
    0x004e_d230,
    0x0050_dd50,
    0x0051_4f30,
    0x0055_8310,
    0x0055_85e0,
    0x0059_5ea0,
    0x0059_5f50,
    0x0059_5fc0,
    0x0059_6030,
    0x005f_36f0,
    0x0064_2660,
    0x0064_47d0,
    0x0070_ec90,
    0x0082_5c00,
    0x008d_0600,
    0x0096_6a20,
    0x00a5_9d30,
];

/// The sun's family and callees, under every rounding.
trait SunDiff {
    fn sun(self) -> Diff;
}

impl SunDiff for Diff {
    fn sun(self) -> Diff {
        self.family_with_doubles(&SKY)
            .family(&leaf::LEAVES)
            .goes_by_address(CALLEES)
            .control_words(ROUNDING_BY_THREAD)
    }
}

/// The sky's mode, and the sun, sky and globals; every answer a case can change is set again by it.
fn sky_world(e: &mut Engine, mode: u32) -> [u32; 2] {
    for page in [
        0x0101_1000_u32,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0102_3000,
        0x0103_5000,
        0x0104_f000,
        0x011a_9000,
        0x011c_c000,
        0x011d_e000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (0x0101_1590_u32, 2.0),
        (0x0101_1588, 0.5),
        (0x0103_56d8, 24.0),
        (0x0101_2070, 1.0),
        (0x0102_3128, std::f64::consts::PI / 180.0),
    ] {
        e.mem.set_f64(address, value);
    }
    e.mem.set_u64(0x0101_7cf8, 0x3eb0_c6f7_a000_0000);
    e.mem.set_f32(0x0104_f2a8, -0.733);
    e.mem.set_f32(0x0101_62c0, 2.0);
    for (setting, value) in [
        (0x011c_cea4_u32, 1.37_f32),
        (0x011c_ce94, 397.3),
        (0x011c_cf0c, 351.7),
        (0x011c_ceb4, 113.9),
        (0x011c_ceec, 1.733),
        (0x011c_cec0, 0.0537),
    ] {
        e.mem.set_f32(setting + 4, value);
    }
    for k in 0..9 {
        e.mem
            .set_f32(0x011a_9448 + 4 * k, f32::from(u8::from(k % 4 == 0)));
    }
    for k in 0..3 {
        e.mem.set_f32(0x011f_426c + 4 * k, 0.117 + k as f32);
    }
    let sky = floats(e, 0x140);
    let nodes: Vec<u32> = (0..8).map(|_| block(e, 0xc0, &[])).collect();
    let mut words = vec![0x0301_0000];
    words.extend(&nodes);
    let this = block(e, 0x2c, &words);
    e.mem.set_f32(this + 0x20, 0.4137);
    stand_ins(
        e,
        &[
            0x0040_4eb0,
            0x0040_4ee0,
            0x008d_0600,
            0x0045_0f90,
            0x0044_0490,
            0x0070_ec90,
            0x0064_2890,
        ],
        0,
    );
    stand_ins(e, &[0x0047_6c90], mode);
    keeps(e, 0x0044_0460, &[(1, 3)], 0);
    keeps(e, 0x0043_fa80, &[(1, 9)], 0);
    keeps(e, 0x004b_c280, &[(1, 3)], 0);
    keeps(e, 0x004b_c2e0, &[(1, 3)], 0);
    keeps(e, 0x0050_dd50, &[(1, 3)], 0);
    [this, sky]
}

/// Sunrise 5.31 to 7.43, sunset 18.17 to 20.29.
fn day(e: &mut Engine, hour: f32) {
    floats_in_turn(e, 0x0096_6a20, &[f64::from(hour)]);
    for (address, value) in [
        (0x0059_5ea0_u32, 5.31_f32),
        (0x0059_5f50, 7.43),
        (0x0059_5fc0, 18.17),
        (0x0059_6030, 20.29),
    ] {
        floats_in_turn(e, address, &[f64::from(value)]);
    }
}

fn outside(e: &mut Engine, case: &Case) -> Vec<u32> {
    let options = case.word(1);
    let [this, sky] = sky_world(e, [2, 3][(options & 1) as usize]);
    day(e, case.f32(0));
    stand_ins(e, &[0x0063_66b0, 0x0064_2680], options >> 1 & 1);
    // The weathers: none, the current one, the last one, both.
    stand_ins(e, &[0x0044_edb0], (options >> 2 & 1) * 0x0301_edb0);
    stand_ins(e, &[0x0082_5c00], (options >> 3 & 1) * 0x0301_5c00);
    floats_in_turn(e, 0x0064_47d0, &[f64::from(case.f32(2))]);
    e.register_double(0x004e_d230, |_, a| {
        ret_f(f64::from(f32::from_bits(a[2])) * 0.737)
    });
    // The quads' properties: none, a sky's, another kind's.
    let (base, glare) = (floats(e, 0x80), floats(e, 0x80));
    let base_shape = e.mem.u32(this + 0x10);
    let properties = case.word(3);
    e.register_double(0x00a5_9d30, move |_, a| {
        ret(match properties {
            0 => 0,
            _ if a[0] == base_shape => base,
            _ => glare,
        })
    });
    stand_ins(e, &[0x0044_1110], if properties == 2 { 5 } else { 0xd });
    if properties == 3 {
        in_turn(e, 0x0044_1110, &[5, 0xd]);
    }
    // The glare: hidden by how much, under water or not, and where it was.
    let holder = block(e, 0x10, &[]);
    e.mem.set_u32(holder + 0xc, u32::from(properties != 0));
    e.mem
        .set_u32(0x011d_ea10, if case.word(6) == 3 { 0 } else { holder });
    let camera = floats(e, 0x80);
    stand_ins(e, &[0x0045_c670, 0x0055_8310], camera);
    let hidden = f64::from(case.f32(4));
    floats_in_turn(e, 0x0064_27c0, &[hidden]);
    stand_ins(e, &[0x004e_2180], u32::from(case.word(6) == 1));
    e.register_double(0x004d_d130, |_, a| {
        let rest = f64::from(f32::from_bits(a[0]));
        ret_f(rest * rest * 1.000_000_1)
    });
    e.mem.set_u32(this + 0x20, case.f32(5).to_bits());
    if case.word(6) == 2 {
        // The host's turn of the light, which both versions ask for, with a moon in the sky or not.
        engine::sky_sun::want_light_from_sky(e, || true);
        let moon = if options & 1 != 0 { floats(e, 0x80) } else { 0 };
        e.mem.set_u32(sky + 0x30, moon);
    }
    vec![this, sky, 0.0171_f32.to_bits()]
}

/// Every part of the day with the weathers' fades: night on both sides of midnight, sunrise,
/// the day, sunset, and the hours that are the bounds.
#[test]
fn sun_over_the_day() {
    for hour in [
        0.0_f32, 3.713, 5.685, 5.931, 6.371, 7.0549, 7.0551, 12.317, 18.545, 18.913, 19.771,
        19.915, 21.613, 23.977,
    ] {
        Diff::new(entry!(
            0x0064_1830,
            sun_update::sun_update(Ptr<_>, u32, f32)
        ))
        .sun()
        .inputs(&[
            Input::F32Swept(hour.to_bits()),
            Input::Of(&[0b0000, 0b0101, 0b1010, 0b1111]),
            Input::F32Swept(0.3719_f32.to_bits()),
            Input::Of(&[0, 1, 2, 3]),
            Input::F32Swept(0.2713_f32.to_bits()),
            Input::F32Swept(0.4137_f32.to_bits()),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .max_cases(64)
        .float_sweep(16)
        .setup(outside)
        .run()
        .assert_same();
    }
}

/// The glare scale moves a step towards what is seen of the sun: up, up to it, above it already,
/// down, down past the limit, at the limits themselves, and with a NaN on either side.
#[test]
fn sun_glare_follows_what_hides_it() {
    Diff::new(entry!(
        0x0064_1830,
        sun_update::sun_update(Ptr<_>, u32, f32)
    ))
    .sun()
    .inputs(&[
        Input::F32Swept(12.317_f32.to_bits()),
        Input::Of(&[0b0101, 0b0111]),
        Input::F32Swept(0.3719_f32.to_bits()),
        Input::Of(&[1]),
        Input::F32,
        Input::F32,
        Input::Of(&[0, 1]),
    ])
    .setup(outside)
    .run()
    .assert_same();
    for hidden in [0.0_f32, 0.2713, 0.7917, 0.9713, 1.0] {
        Diff::new(entry!(
            0x0064_1830,
            sun_update::sun_update(Ptr<_>, u32, f32)
        ))
        .sun()
        .inputs(&[
            Input::F32Swept(12.317_f32.to_bits()),
            Input::Of(&[0b0101, 0b0111]),
            Input::F32Swept(0.3719_f32.to_bits()),
            Input::Of(&[1]),
            Input::F32Swept(hidden.to_bits()),
            Input::F32Swept(0.5137_f32.to_bits()),
            Input::Of(&[0, 1]),
        ])
        .float_sweep(64)
        .setup(outside)
        .run()
        .assert_same();
    }
}

/// Modes 0 and 1 turn the light by the cell's angles or the fixed one; a mode past 3 does nothing.
#[test]
fn sun_light_indoors() {
    Diff::new(entry!(
        0x0064_1830,
        sun_update::sun_update(Ptr<_>, u32, f32)
    ))
    .sun()
    .inputs(&[
        Input::Of(&[0, 1, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 37, 359, 0x0100_0003, 0xffff_fff1]),
        Input::Of(&[0, 113, 0x0200_0005]),
        Input::F32,
    ])
    .setup(|e, case| {
        let [this, sky] = sky_world(e, case.word(0));
        day(e, 12.317);
        let holder = block(e, 0x40, &[]);
        e.mem
            .set_u32(holder + 0x34, (case.word(1) >> 1) * 0x0301_0034);
        e.mem
            .set_u32(0x011d_ea10, u32::from(case.word(1) != 0) * holder);
        stand_ins(e, &[0x0054_4910], case.word(2));
        stand_ins(e, &[0x0054_4970], case.word(3));
        // The turns leave matrices of their own.
        writes(
            e,
            0x004a_0c90,
            0,
            &[0x3f12_3456, 0xbe12_3456, 0x3e65_4321, 0x3f01_2345],
            0,
        );
        let turn: Vec<u32> = (0..9)
            .map(|k| (0.913 - 0.217 * k as f32).to_bits())
            .collect();
        writes(e, 0x0043_f850, 0, &turn, 0);
        vec![this, sky, case.f32(4).to_bits()]
    })
    .run()
    .assert_same();
}
