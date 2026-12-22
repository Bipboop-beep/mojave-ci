use super::{cp9_support::*, *};
use engine_typed::{anim_keys::ANIM_KEYS, cell_refs::CELL_REFS, particles::motion, scene::SCENE};

fn settings(e: &mut Engine, value: u32) -> u32 {
    let obj = e.mem.alloc(0x3c);
    e.mem.set_u32(obj + 0xc, 3000);
    e.mem.set_u8(obj + 0x14, 1);
    e.mem.set_u32(obj + 0x18, value);
    e.mem.set_u32(obj + 0x20, value);
    obj
}
fn transfer(e: &mut Engine, case: &Case) -> Vec<u32> {
    setup_cp9_world(e);
    e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
    let stream = make_stream(e, 0x1401_0001, &[4000, 1, 0xbf40_0000]);
    vec![settings(e, 0x4088_0000), stream]
}
fn lifecycle(e: &mut Engine, case: &Case) -> Vec<u32> {
    setup_cp9_world(e);
    let this = e.mem.alloc(0x3c);
    e.mem.write(this, &[0x6b; 0x3c]);
    words(e, 0x011f_426c, &[case.word(0), 0x3f80_0000, 0x8000_0000]);
    vec![this]
}
fn equal(e: &mut Engine, case: &Case) -> Vec<u32> {
    setup_cp9_world(e);
    e.mem.set_u32(CP9_SCRATCH + 8, case.word(0));
    vec![settings(e, case.word(1)), settings(e, case.word(2))]
}
fn clone_args(e: &mut Engine, case: &Case) -> Vec<u32> {
    setup_cp9_world(e);
    e.mem.set_u32(CP9_SCRATCH, case.word(0));
    if case.word(0) != 0 {
        e.map(0, 0x1000);
    }
    vec![settings(e, 0x7f80_0001), 0x5000]
}
fn copy(e: &mut Engine, case: &Case) -> Vec<u32> {
    setup_cp9_world(e);
    vec![settings(e, case.word(0)), settings(e, 0x42b4_0000), 0x5000]
}
fn delete(e: &mut Engine, case: &Case) -> Vec<u32> {
    setup_cp9_world(e);
    vec![settings(e, 0x4060_0000), case.word(0)]
}
fn allocate(e: &mut Engine, case: &Case) -> Vec<u32> {
    setup_cp9_world(e);
    e.mem.set_u32(CP9_SCRATCH, case.word(0));
    vec![]
}
const VALUES: Input = Input::Of(&[0, 0x8000_0000, 0x3f80_0001, 0x7f80_0123]);

#[test]
fn modifier_lifecycle() {
    Diff::new(entry!(0x00c4_65a0, motion::wind_construct(Ptr) -> Ptr))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[VALUES])
        .setup(lifecycle)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6740, motion::wind_create() -> Ptr))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(allocate)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6670, motion::wind_clone(Ptr, Ptr) -> Ptr))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(clone_args)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6700, motion::wind_copy(Ptr, Ptr, Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[VALUES])
        .setup(copy)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6860, motion::wind_equal(Ptr, Ptr) -> bool))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag, VALUES, VALUES])
        .setup(equal)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6930, motion::wind_delete(Ptr, u32) -> Ptr))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(delete)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_67c0, motion::wind_load(Ptr, Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(transfer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6830, motion::wind_save(Ptr, Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(transfer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_67f0, motion::wind_link(Ptr, Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(transfer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6810, motion::wind_register(Ptr, Ptr) -> u8))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(transfer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3330, motion::parent_construct(Ptr) -> Ptr))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[VALUES])
        .setup(lifecycle)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3880, motion::parent_create() -> Ptr))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(allocate)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_37b0, motion::parent_clone(Ptr, Ptr) -> Ptr))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(clone_args)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3840, motion::parent_copy(Ptr, Ptr, Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[VALUES])
        .setup(copy)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_39a0, motion::parent_equal(Ptr, Ptr) -> bool))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag, VALUES, VALUES])
        .setup(equal)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3a70, motion::parent_delete(Ptr, u32) -> Ptr))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(delete)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3900, motion::parent_load(Ptr, Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(transfer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3970, motion::parent_save(Ptr, Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(transfer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3930, motion::parent_link(Ptr, Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(transfer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3950, motion::parent_register(Ptr, Ptr) -> u8))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[Input::Flag])
        .setup(transfer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3780, motion::parent_reset(Ptr)))
        .by(cp9_float_diff)
        .family(&ANIM_KEYS)
        .inputs(&[VALUES])
        .setup(lifecycle)
        .run()
        .assert_same();
}
#[test]
fn damping_string() {
    Diff::new(entry!(0x00c6_3a00, motion::parent_viewer(Ptr, Ptr)))
        .by(cp9_float_diff)
        .goes_by_address(&[0x0096_a610])
        .inputs(&[VALUES])
        .setup(|e, c| {
            setup_cp9_world(e);
            e.map(0x0120_4000, 0x1000);
            e.mem.set_u32(0x0120_43c8, 0x010c_3800);
            vec![settings(e, c.word(0)), make_viewer_strings(e, 8, 0, 4)]
        })
        .run()
        .assert_same();
}

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
fn motion_diff(diff: Diff) -> Diff {
    diff.family(&particles::PARTICLES)
        .family(&pathing::PATHING)
        .family(&dispatch::DISPATCH)
        .family(&leaf::LEAVES)
        .family_with_doubles(&CELL_REFS)
        .control_words(ROUNDING_BY_THREAD)
}
fn data(e: &mut Engine, count: u16) -> u32 {
    let data = e.mem.alloc(0x7c);
    let infos = e.mem.alloc(3 * 0x1c);
    let vertices = e.mem.alloc(3 * 12);
    for i in 0..3 {
        words(
            e,
            infos + 0x1c * i,
            &[0x3f00_0001 + i, 0x4000_0000, 0xc100_0001],
        );
        e.mem.set_u32(
            infos + 0x1c * i + 0x14,
            [0x3300_0000, 0x3f00_0001, 0x4000_0001][i as usize],
        );
        words(
            e,
            vertices + 12 * i,
            &[0x4000_0000, 0xc000_0001 + i, 0x3f80_0100],
        );
    }
    e.mem.set_u16(data + 0x50, count);
    e.mem.set_u32(data + 0x70, infos);
    e.mem.set_u32(data + 0x20, vertices);
    data
}
#[test]
fn wind() {
    Diff::new(entry!(0x00c4_68c0, motion::set_wind(f32, f32)))
        .family(&particles::PARTICLES)
        .family(&SCENE)
        .goes_by_address(&[0x0041_6870])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[VALUES, VALUES])
        .setup(|e, c| {
            e.map(0x0101_7000, 0x1000);
            e.map(0x0120_2000, 0x1000);
            e.mem.set_u64(0x0101_7a40, 100f64.to_bits());
            e.register(0x004a_0c90, |e, a| {
                words(e, a[0], &[0, ONE, 0, 0xbf80_0000, 0, 0, 0, 0, ONE]);
                Ret::default()
            });
            vec![c.word(0), c.word(1)]
        })
        .goes_by_address(&[0x004a_0c90])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_65e0, motion::wind_update(Ptr, f32, Ptr<_>)))
        .by(motion_diff)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0x3f80_0001, 0xc056_78ab]),
        ])
        .setup(|e, c| {
            e.map(0x0120_2000, 0x1000);
            words(e, 0x0120_2e68, &[0x4120_0001, 0xbf00_0000, 0x4070_0000]);
            vec![
                settings(e, 0x3f33_3333),
                c.word(1),
                data(e, c.word(0) as u16),
            ]
        })
        .run()
        .assert_same();
}
#[test]
fn parent_motion() {
    Diff::new(entry!(
        0x00c6_34b0,
        motion::parent_initialize(Ptr, Ptr<_>, u16)
    ))
    .by(motion_diff)
    .inputs(&[Input::Of(&[0, 2, 0x10001])])
    .setup(|e, c| {
        let this = settings(e, 0x3e00_0001);
        words(e, this + 0x30, &[ONE, 0xc020_0000, 0x4040_0000]);
        vec![this, data(e, 3), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00c6_3520, motion::parent_update(Ptr, f32, Ptr<_>)))
        .by(motion_diff)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            let this = settings(e, 0x3f00_0000);
            let target = e.mem.alloc(0x1c);
            let parent = e.mem.alloc(0x98);
            let mode = c.word(1);
            e.mem.set_u32(this + 0x10, target);
            if mode == 0 {
                let vt = e.mem.alloc(0x98);
                e.mem.set_u32(this, vt);
                e.mem.set_u32(vt + 0x94, 0x0341_2220);
                e.register(0x0341_2220, |e, a| {
                    e.mem.set_u32(a[0] + 0x24, 0x4040_0000);
                    Ret::default()
                });
            } else {
                e.mem.set_u32(target + 0x18, parent);
            }
            if mode >= 2 {
                e.mem.set_f32(this + 0x2c, 5.0);
            }
            if mode != 3 {
                words(e, this + 0x30, &[ONE, 0xbf80_0000, 0x4080_0000]);
            }
            if mode == 3 {
                e.mem.set_f32(parent + 0x94, 5.0);
            } else {
                words(e, parent + 0x8c, &[0x4012_3456, 0xc188_8888, 0x3e00_0001]);
            }
            e.mem.set_f32(this + 0x1c, 0.125);
            let time = match mode {
                2 => 0x3e00_0000,
                5 => 0xc100_0000,
                6 => 0x7fc0_1234,
                7 => {
                    // 1 - 2^-26 rounds below 1 only toward zero or down at 24 bits.
                    e.mem.set_u32(this + 0x1c, 0x3280_0000);
                    ONE
                }
                _ => 0x3f80_0001,
            };
            vec![this, time, data(e, c.word(0) as u16)]
        })
        .run()
        .assert_same();
}
