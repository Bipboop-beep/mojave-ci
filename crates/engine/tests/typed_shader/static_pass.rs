//! The static pass lists with empty, partial and populated texture stages.
use super::{
    loaders, obj, render_pools, ret, set, tile, vtable, world, Common, ROUNDING_BY_THREAD, VT_FN,
};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::shader::static_pass;

#[test]
fn delete_shader() {
    Diff::new(entry!(0x00be_2290,static_pass::delete_shader(Ptr,u32)->Ptr))
        .with_shader_doubles()
        .goes_by_address(&[0x00aa_1460])
        .inputs(&[Input::Of(&[2, 3])])
        .setup(|e, c| {
            e.register(0x00be_0f10, |_, _| ret(0));
            e.register(0x00aa_1460, |_, _| ret(0));
            vec![e.mem.alloc(0x6c), c.word(0)]
        })
        .run()
        .assert_same();
}

fn pass_world(e: &mut Engine, slots: &[u32], stages: u32, mode: u32) {
    world(e);
    loaders::stand_ins(e);
    e.map(0x0120_0000, 0x1000);
    e.map(0x011a_d000, 0x1000);
    set(e, 0x0120_0458, 0x7f80_0042);
    set(e, 0x011f_91b0, mode);
    set(e, 0x011f_948c, 2);
    e.mem.set_u8(0x011a_d80c, (mode & 1) as u8);
    for addr in [
        0x011f_950c,
        0x011f_9534,
        0x011f_9538,
        0x011f_953c,
        0x011f_9540,
        0x011f_9544,
    ] {
        set(e, addr, addr + 0x80);
    }
    for addr in (0x011f_da48..=0x011f_dff4).step_by(4) {
        let program = loaders::counted(e, 2);
        set(e, addr, program);
    }
    tile::pass_pool(e, stages.max(1), 32);
    render_pools(e, slots.len() as u32 + 1, 10 * slots.len() as u32);
    set(e, 0x0126_f734, 1);
    let vt = vtable(e, &[]);
    e.register(VT_FN, |_, _| ret(0));
    let mut last = 0;
    for (i, &slot) in slots.iter().enumerate() {
        let pass = if mode == 1 && i % 2 == 1 {
            last
        } else {
            let pass = obj(e, 0x70, vt);
            let count = match mode {
                1 => 16,
                2 => 1,
                _ => 0,
            };
            set(e, pass + 0x18, count);
            set(e, pass + 0x14, count);
            let array = if count == 0 {
                e.mem.alloc(32 * 4)
            } else {
                tile::stages(e, 32)
            };
            set(e, pass + 0x24, array);
            e.mem.set_u16(pass + 0x28, 32);
            e.mem.set_u16(pass + 0x2a, count as u16);
            for offset in [0x44, 0x5c] {
                if mode != 0 {
                    let old = loaders::counted(e, mode);
                    set(e, pass + offset, old);
                }
            }
            set(e, pass + 0x64, if mode == 1 { 2 } else { 1 });
            pass
        };
        set(e, slot, pass);
        last = pass;
    }
    e.register(0x00b7_9950, |e, a| {
        set(e, a[0] + 0x5c, a[1]);
        ret(0)
    });
    e.register(0x00ba_53c0, |e, a| {
        let old = e.mem.u32(a[0]);
        let next = e.mem.u32(a[1]);
        if old != next {
            let refs = e.mem.u32(old + 0x64);
            set(e, old + 0x64, refs - 1);
            set(e, a[0], next);
            let refs = e.mem.u32(next + 0x64);
            set(e, next + 0x64, refs + 1);
        }
        ret(a[0])
    });
}

trait StaticPass {
    fn with_passes(self, slots: &'static [u32], stages: u32) -> Diff;
}
impl StaticPass for Diff {
    fn with_passes(self, slots: &'static [u32], stages: u32) -> Diff {
        self.with_shader_doubles()
            .max_calls(100_000)
            .goes_by_address(&[
                0x00b7_9950,
                0x00e7_ecd0,
                0x00ec_658f,
                0x00aa_1420,
                0x0040_1050,
            ])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                pass_world(e, slots, stages, c.word(0));
                vec![]
            })
    }
}

#[test]
fn setup_be22b0() {
    Diff::new(entry!(0x00be_22b0, static_pass::setup_be22b0()))
        .with_passes(
            &[
                0x011f_e01c,
                0x011f_e158,
                0x011f_e17c,
                0x011f_e180,
                0x011f_e184,
                0x011f_e15c,
                0x011f_e160,
                0x011f_e164,
                0x011f_e168,
                0x011f_e16c,
                0x011f_e170,
                0x011f_e174,
                0x011f_eb50,
                0x011f_eb54,
                0x011f_e048,
                0x011f_e04c,
            ],
            18,
        )
        .run()
        .assert_same();
}

#[test]
fn setup_be39e0() {
    Diff::new(entry!(0x00be_39e0, static_pass::setup_be39e0()))
        .with_passes(
            &[
                0x011f_e188,
                0x011f_e18c,
                0x011f_e1f4,
                0x011f_e1f8,
                0x011f_e190,
                0x011f_e194,
                0x011f_e1fc,
                0x011f_e200,
                0x011f_e198,
                0x011f_e19c,
                0x011f_e1a0,
                0x011f_e204,
                0x011f_e208,
                0x011f_e1a4,
                0x011f_e1a8,
                0x011f_e20c,
                0x011f_e1ac,
                0x011f_e1b0,
                0x011f_e218,
                0x011f_e1b4,
                0x011f_e1b8,
                0x011f_e21c,
                0x011f_e220,
                0x011f_e1bc,
                0x011f_e224,
                0x011f_e228,
                0x011f_e1c4,
                0x011f_e234,
                0x011f_e1c8,
                0x011f_e1cc,
                0x011f_e22c,
                0x011f_e230,
                0x011f_e1d0,
                0x011f_e1d4,
                0x011f_e1d8,
                0x011f_e238,
                0x011f_e23c,
                0x011f_e1dc,
                0x011f_e240,
            ],
            95,
        )
        .run()
        .assert_same();
}

#[test]
fn setup_be7420() {
    Diff::new(entry!(0x00be_7420, static_pass::setup_be7420()))
        .with_passes(&[0x011f_e1e8, 0x011f_e1ec], 8)
        .run()
        .assert_same();
}

#[test]
fn setup_be78e0() {
    Diff::new(entry!(0x00be_78e0, static_pass::setup_be78e0()))
        .with_passes(&[0x011f_e4a8, 0x011f_e4b0, 0x011f_e4ac, 0x011f_e4b4], 10)
        .run()
        .assert_same();
}

#[test]
fn setup_be7f40() {
    Diff::new(entry!(0x00be_7f40, static_pass::setup_be7f40()))
        .with_passes(
            &[
                0x011f_e520,
                0x011f_e524,
                0x011f_e528,
                0x011f_e52c,
                0x011f_e530,
                0x011f_e534,
                0x011f_e538,
                0x011f_e540,
            ],
            14,
        )
        .run()
        .assert_same();
}

#[test]
fn setup_be8960() {
    Diff::new(entry!(0x00be_8960, static_pass::setup_be8960()))
        .with_passes(&[0x011f_e548, 0x011f_e54c, 0x011f_e550, 0x011f_e554], 10)
        .run()
        .assert_same();
}

#[test]
fn setup_be8fb0() {
    Diff::new(entry!(0x00be_8fb0, static_pass::setup_be8fb0()))
        .with_passes(&[0x011f_e908, 0x011f_e90c, 0x011f_e910, 0x011f_e914], 16)
        .run()
        .assert_same();
}

#[test]
fn setup_be9920() {
    Diff::new(entry!(0x00be_9920, static_pass::setup_be9920()))
        .with_passes(&[0x011f_e940, 0x011f_e944, 0x011f_e948, 0x011f_e94c], 4)
        .run()
        .assert_same();
}

#[test]
fn setup_beac70() {
    Diff::new(entry!(0x00be_ac70, static_pass::setup_beac70()))
        .with_passes(&[0x011f_e930, 0x011f_e934], 4)
        .run()
        .assert_same();
}

#[test]
fn setup_beb070() {
    Diff::new(entry!(0x00be_b070, static_pass::setup_beb070()))
        .with_passes(
            &[
                0x011f_dffc,
                0x011f_e000,
                0x011f_e004,
                0x011f_e008,
                0x011f_e00c,
            ],
            3,
        )
        .control_words(ROUNDING_BY_THREAD)
        .run()
        .assert_same();
}

#[test]
fn setup_beb830() {
    Diff::new(entry!(0x00be_b830, static_pass::setup_beb830()))
        .with_passes(&[0x011f_e010, 0x011f_e014, 0x011f_e018], 3)
        .run()
        .assert_same();
}

#[test]
fn setup_bebd20() {
    Diff::new(entry!(0x00be_bd20, static_pass::setup_bebd20()))
        .with_passes(
            &[
                0x011f_e3e4,
                0x011f_e3e8,
                0x011f_e3ec,
                0x011f_e8cc,
                0x011f_e3f0,
                0x011f_e3f4,
                0x011f_e408,
                0x011f_e40c,
                0x011f_e410,
                0x011f_e41c,
                0x011f_e420,
                0x011f_e424,
                0x011f_e428,
                0x011f_e438,
                0x011f_e43c,
                0x011f_e440,
                0x011f_e44c,
                0x011f_e450,
                0x011f_e454,
                0x011f_e464,
                0x011f_e468,
                0x011f_e46c,
                0x011f_e478,
                0x011f_e47c,
                0x011f_e480,
                0x011f_e490,
                0x011f_e494,
                0x011f_e498,
                0x011f_e038,
                0x011f_e03c,
                0x011f_e040,
                0x011f_e044,
            ],
            236,
        )
        .run()
        .assert_same();
}

#[test]
fn setup_bf0720() {
    Diff::new(entry!(0x00bf_0720, static_pass::setup_bf0720()))
        .with_passes(
            &[
                0x011f_e24c,
                0x011f_e250,
                0x011f_e254,
                0x011f_e264,
                0x011f_e268,
                0x011f_e26c,
                0x011f_e278,
                0x011f_e27c,
                0x011f_e280,
                0x011f_e290,
                0x011f_e294,
                0x011f_e298,
                0x011f_e2a4,
                0x011f_e2a8,
                0x011f_e2ac,
                0x011f_e2bc,
                0x011f_e2c0,
                0x011f_e2c4,
                0x011f_e2d0,
                0x011f_e2d4,
                0x011f_e2d8,
                0x011f_e2e8,
                0x011f_e2ec,
                0x011f_e2f0,
                0x011f_e304,
                0x011f_e308,
                0x011f_e310,
                0x011f_e314,
                0x011f_e31c,
                0x011f_e320,
                0x011f_e324,
                0x011f_e32c,
                0x011f_e330,
                0x011f_e338,
                0x011f_e33c,
                0x011f_e340,
                0x011f_e348,
                0x011f_e34c,
                0x011f_e8bc,
                0x011f_e8c0,
                0x011f_e8c4,
            ],
            328,
        )
        .control_words(ROUNDING_BY_THREAD)
        .run()
        .assert_same();
}

#[test]
fn setup_bf66c0() {
    Diff::new(entry!(0x00bf_66c0, static_pass::setup_bf66c0()))
        .with_passes(
            &[
                0x011f_e354,
                0x011f_e358,
                0x011f_e368,
                0x011f_e36c,
                0x011f_e378,
                0x011f_e37c,
                0x011f_e38c,
                0x011f_e390,
                0x011f_e39c,
                0x011f_e3a0,
                0x011f_e3b0,
                0x011f_e3b4,
                0x011f_e3c0,
                0x011f_e3c4,
                0x011f_e3d4,
                0x011f_e3d8,
            ],
            112,
        )
        .run()
        .assert_same();
}

#[test]
fn setup_bf8f70() {
    Diff::new(entry!(0x00bf_8f70, static_pass::setup_bf8f70()))
        .with_passes(&[0x011f_e4c0, 0x011f_e4cc, 0x011f_e4f0, 0x011f_e4fc], 16)
        .run()
        .assert_same();
}

#[test]
fn setup_bf96b0() {
    Diff::new(entry!(0x00bf_96b0, static_pass::setup_bf96b0()))
        .with_passes(
            &[
                0x011f_e560,
                0x011f_e564,
                0x011f_e56c,
                0x011f_e570,
                0x011f_e578,
                0x011f_e57c,
                0x011f_e584,
                0x011f_e588,
                0x011f_e590,
                0x011f_e594,
                0x011f_e59c,
                0x011f_e5a0,
                0x011f_e5a8,
                0x011f_e5ac,
                0x011f_e5b4,
                0x011f_e5b8,
                0x011f_e5c0,
                0x011f_e5c4,
                0x011f_e5cc,
                0x011f_e5d0,
            ],
            120,
        )
        .run()
        .assert_same();
}

#[test]
fn setup_bfbf60() {
    Diff::new(entry!(0x00bf_bf60, static_pass::setup_bfbf60()))
        .with_passes(&[0x011f_e918, 0x011f_e91c, 0x011f_e920, 0x011f_e924], 14)
        .run()
        .assert_same();
}

#[test]
fn setup_bfc860() {
    Diff::new(entry!(0x00bf_c860, static_pass::setup_bfc860()))
        .with_passes(
            &[
                0x011f_e244,
                0x011f_e7c0,
                0x011f_e8b8,
                0x011f_e7bc,
                0x011f_e7c8,
                0x011f_e7b4,
                0x011f_e7cc,
                0x011f_e248,
                0x011f_e7d4,
                0x011f_e7dc,
                0x011f_e7d8,
                0x011f_e7e0,
                0x011f_e7e4,
                0x011f_e7ec,
                0x011f_e7e8,
                0x011f_e7f0,
                0x011f_e7f4,
                0x011f_e7fc,
                0x011f_e7f8,
                0x011f_e800,
                0x011f_e804,
                0x011f_e80c,
                0x011f_e808,
                0x011f_e810,
                0x011f_e814,
                0x011f_e81c,
                0x011f_e818,
                0x011f_e820,
                0x011f_e824,
                0x011f_e82c,
                0x011f_e828,
                0x011f_e830,
                0x011f_e834,
                0x011f_e83c,
                0x011f_e838,
                0x011f_e840,
                0x011f_e844,
                0x011f_e84c,
                0x011f_e848,
                0x011f_e850,
                0x011f_e854,
                0x011f_e85c,
                0x011f_e858,
                0x011f_e860,
                0x011f_e864,
                0x011f_e86c,
                0x011f_e868,
                0x011f_e870,
                0x011f_e874,
                0x011f_e87c,
                0x011f_e878,
                0x011f_e880,
                0x011f_e884,
                0x011f_e88c,
                0x011f_e888,
                0x011f_e894,
                0x011f_e89c,
                0x011f_e898,
                0x011f_e8a0,
                0x011f_e8a4,
                0x011f_e8ac,
                0x011f_e8a8,
                0x011f_e8b0,
                0x011f_e8b4,
                0x011f_e7c4,
                0x011f_e7b8,
                0x011f_e7d0,
            ],
            869,
        )
        .run()
        .assert_same();
}

#[test]
fn setup_c00be0() {
    Diff::new(entry!(0x00c0_0be0, static_pass::setup_c00be0()))
        .with_passes(&[0x011f_e938, 0x011f_e93c], 4)
        .run()
        .assert_same();
}

#[test]
fn setup_c01020() {
    Diff::new(entry!(0x00c0_1020, static_pass::setup_c01020()))
        .with_passes(
            &[
                0x011f_e780,
                0x011f_e784,
                0x011f_e788,
                0x011f_e78c,
                0x011f_e790,
            ],
            3,
        )
        .run()
        .assert_same();
}

#[test]
fn setup_c017c0() {
    Diff::new(entry!(0x00c0_17c0, static_pass::setup_c017c0()))
        .with_passes(&[0x011f_e794, 0x011f_e798, 0x011f_e79c], 0)
        .control_words(ROUNDING_BY_THREAD)
        .run()
        .assert_same();
}

#[test]
fn setup_c01c20() {
    Diff::new(entry!(0x00c0_1c20, static_pass::setup_c01c20()))
        .with_passes(&[0x011f_e7a0, 0x011f_e7a4], 0)
        .control_words(ROUNDING_BY_THREAD)
        .run()
        .assert_same();
}

#[test]
fn setup_c01f60() {
    Diff::new(entry!(0x00c0_1f60, static_pass::setup_c01f60()))
        .with_passes(&[0x011f_e7a8, 0x011f_e7ac, 0x011f_e7b0], 0)
        .run()
        .assert_same();
}

#[test]
fn setup_c02340() {
    Diff::new(entry!(0x00c0_2340, static_pass::setup_c02340()))
        .with_passes(
            &[
                0x011f_eb58,
                0x011f_eb5c,
                0x011f_eb70,
                0x011f_eb74,
                0x011f_eb88,
                0x011f_eb8c,
                0x011f_eba0,
                0x011f_eba4,
            ],
            4,
        )
        .control_words(ROUNDING_BY_THREAD)
        .run()
        .assert_same();
}

#[test]
fn setup_bea040() {
    Diff::new(entry!(0x00be_a040, static_pass::setup_bea040()))
        .with_passes(
            &[
                0x011f_e244,
                0x011f_e7c0,
                0x011f_e7bc,
                0x011f_e7c8,
                0x011f_e7b4,
                0x011f_e7cc,
            ],
            12,
        )
        .run()
        .assert_same();
}
