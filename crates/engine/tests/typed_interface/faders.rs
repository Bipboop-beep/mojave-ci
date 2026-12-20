use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr,
};
use engine_typed::interface::faders;

#[test]
fn fader_queries_preserve_ordered_comparisons_and_quiet_signaling_nan() {
    Diff::new(entry!(0x0070_1400,faders::fading_in(Ptr,i32)->bool))
        .inputs(FADER_FIXTURE_INPUTS)
        .setup(fader_fixture)
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_1450,faders::opaque(Ptr,i32)->bool))
        .inputs(FADER_FIXTURE_INPUTS)
        .setup(fader_fixture)
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_14a0,faders::is_active(Ptr,i32)->bool))
        .inputs(FADER_FIXTURE_INPUTS)
        .setup(fader_fixture)
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_14e0,faders::alpha(Ptr,i32)->f32))
        .inputs(FADER_FIXTURE_INPUTS)
        .setup(fader_fixture)
        .run()
        .assert_same();
}

const FADER_FIXTURE_INPUTS: &[Input] = &[
    Input::Of(&[0, 1, 2]),
    Input::Flag,
    Input::Flag,
    Input::Of(&[
        0x8000_0000,
        0x3f7f_ffff,
        0x3f80_0000,
        0x3f80_0001,
        0x7f80_0000,
        0x7f80_0123,
        0xffc0_0001,
    ]),
];
fn fader_fixture(e: &mut engine_core::Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let index = c.word(0);
    e.map(0x011d_8000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    let slot = 0x011d_8828 + index * 0x1c;
    e.set_global(0x0101_2070, 1.0f64);
    e.mem.set_u32(slot + 0x10, c.word(1));
    e.mem.set_u8(slot + 8, c.word(2) as u8);
    e.mem.set_u32(slot + 0x14, c.word(3));
    vec![0, index]
}

#[test]
fn removal_detaches_immediately_or_begins_fading_at_full_opacity() {
    Diff::new(entry!(0x0070_10e0, faders::remove(Ptr, i32, bool)))
        .goes_by_address(&[0x0096_11e0, 0x0066_b0d0, 0x0045_7d70])
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x3f80_0000, 0x3f00_0000, 0x7f80_0123]),
        ])
        .setup(|e, c| {
            for page in [0x011d_8000, 0x011d_e000, 0x0101_2000, 0x0106_e000] {
                e.map(page, 4096);
            }
            let slot = 0x011d_8844;
            e.set_global(0x0101_2070, 1.0f64);
            e.set_global(0x0106_ea1c, f32::from_bits(0x3f7f_f972));
            e.set_global(0x011d_ea10, 0x2345u32);
            e.mem.set_u8(0x011d_8909, c.word(1) as u8);
            e.mem.set_u8(slot + 8, 1);
            e.mem.set_u32(slot + 16, c.word(0) * 0x4567);
            e.mem.set_u32(slot + 20, c.word(3));
            e.mem.set_u32(slot + 24, 0x8888);
            let parent = e.mem.alloc(4);
            let table = e.mem.alloc(0xec);
            e.mem.set_u32(parent, table);
            e.mem.set_u32(table + 0xe8, 0x1234_5678);
            e.register_double(0x0096_11e0, move |e, _| {
                e.mem.set_u32(slot + 16, 0x7777);
                engine_core::Ret {
                    eax: parent,
                    ..Default::default()
                }
            });
            e.register_double(0x1234_5678, |_, _| Default::default());
            e.register_double(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Default::default()
            });
            e.register_double(0x0045_7d70, |_, _| Default::default());
            vec![0, 1, c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn steps_three_faders_sharing_a_delay_and_detaches_expired_nodes() {
    Diff::new(entry!(0x0070_11d0, faders::update(Ptr, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::interface::INTERFACE)
        .goes_by_address(&[0x0040_4eb0, 0x0040_4ee0, 0x0096_11e0, 0x0082_1600])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x3e80_0000, 0x3f80_0000, 0x7f80_0011]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            for page in [0x011d_8000, 0x0101_2000, 0x011f_6000, 0x011a_c000] {
                e.map(page, 4096);
            }
            e.set_global(0x0101_2070, 1.0f64);
            e.set_global(0x0101_2060, 0.0f64);
            e.set_global(0x011f_63a0, 1.0f32);
            e.set_global(0x011a_c3a0, 2.0f32);
            e.mem.set_u8(0x011d_8808, c.word(0) as u8);
            for i in 0..3 {
                let slot = 0x011d_8828 + 28 * i;
                e.mem.set_u8(slot + 8, u8::from(i == 0));
                e.mem
                    .set_u32(slot + 12, if i == 0 { 0x3f00_0000 } else { 0x3f80_0000 });
                e.mem.set_u32(
                    slot + 16,
                    if i == 2 && c.word(3) == 0 {
                        0
                    } else {
                        0x4560 + i
                    },
                );
                e.mem
                    .set_u32(slot + 20, if i == 2 { 0x3f00_0000 } else { c.word(1) });
                e.mem
                    .set_u32(slot + 24, if i == 2 { 0 } else { 0x4321 + i });
            }
            let parent = e.mem.alloc(4);
            let table = e.mem.alloc(0xec);
            e.mem.set_u32(parent, table);
            e.mem.set_u32(table + 0xe8, 0x1234_5678);
            let parent = parent * c.word(2);
            e.register_double(0x0096_11e0, move |_, _| engine_core::Ret {
                eax: parent,
                ..Default::default()
            });
            for address in [0x0040_4eb0, 0x0040_4ee0, 0x0082_1600, 0x1234_5678] {
                e.register_double(address, |_, _| Default::default());
            }
            vec![0, 1]
        })
        .run()
        .assert_same();
}
