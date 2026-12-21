use super::*;
use env::material;

#[test]
fn contact_material() {
    Diff::new(entry!(0x0062_b150,material::contact_material(Ptr,Ptr)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::havok::HAVOK)
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x004a_3a40, 0x0045_7880])
        .inputs(&[Input::Of(&[0, 1, 31, 32]), Input::Of(&[0x11, 0x91, 3])])
        .setup(|e, c| {
            e.map(0x011d_e000, 4096);
            e.mem.set_u32(0x011d_ea10, 0x1234);
            let object = e.mem.alloc(32);
            let inner = e.mem.alloc(20);
            e.mem.set_u32(object, inner);
            let reference = e.mem.alloc(20);
            e.mem.set_u32(object + 28, c.word(1));
            e.mem.set_u32(reference + 16, c.word(0));
            let result = if c.word(0) == 0 { 0 } else { reference };
            e.register_double(0x004a_3a40, move |_, _| result.into_ret());
            e.register_double(0x0045_7880, |_, a| {
                assert_eq!(a, [0x1234, 0x9876]);
                0x1234_5678u32.into_ret()
            });
            vec![object, 0x9876]
        })
        .run()
        .assert_same();
}

fn settings(e: &mut Engine, first: u32) {
    e.map(0x011c_f000, 0x3000);
    for (i, p) in [
        0x011d_06d0,
        0x011d_0e40,
        0x011d_0c54,
        0x011d_0bf4,
        0x011d_0910,
        0x011d_0670,
        0x011d_10e0,
        0x011d_0298,
        0x011d_141c,
        0x011d_1224,
        0x011c_ffac,
        0x011d_088c,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_f32(p + 4, i as f32 + 0.125);
    }
    e.mem.set_u32(0x011d_06d4, first);
    e.mem.set_f32(0x011d_0e68, 2.25);
    e.mem.set_f32(0x011d_00d0, 0.75);
}
#[test]
fn material_weight() {
    Diff::new(entry!(0x0062_b1e0,material::material_weight(u32)->f64))
        .family(&engine_typed::game_update::GAME_UPDATE)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 23, 24, 25, 26, u32::MAX]),
            Input::Of(&[0x7f80_1234, 0x8000_0000, 1]),
        ])
        .setup(|e, c| {
            settings(e, c.word(1));
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn scaled_weight() {
    Diff::new(entry!(0x0062_b310,material::scaled_weight(Ptr)->f64))
        .family(&env::ENV)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        // Run the same Havok helpers on both sides so the nested layer lookup stays observable.
        .goes_by_address(&[0x0062_05a0, 0x0062_4070, 0x0062_40b0])
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        // ModelLoader calls these five helpers directly inside loaded_3d.
        .translation_calls_plainly(&[
            0x0043_b560,
            0x0043_b540,
            0x0043_b5b0,
            0x0043_b5f0,
            0x0043_b5d0,
        ])
        .goes_by_address(&[0x004a_e6a0])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 8, 0x1d]),
            Input::Of(&[0, 1, 5, 6, 8, 11, 14, 16, 17, 21, 22, 23, 31]),
            Input::Of(&[0x7f80_1234, 0x8000_0000, 0xc0a0_0000, 0x40b0_0001]),
        ])
        .setup(|e, c| {
            settings(e, c.word(3));
            e.map(0x0101_2000, 4096);
            let object = e.mem.alloc(12);
            let held = e.mem.alloc(48);
            e.mem.set_u32(object + 8, held);
            e.mem.set_u32(held + 44, c.word(1) | (c.word(2) << 8));
            let body = e.mem.alloc(20);
            let table = e.mem.alloc(0xe4);
            e.mem.set_u32(body, table);
            e.register_double(0x004a_e6a0, move |_, _| body.into_ret());
            let shape = if c.word(0) == 0 { 0 } else { e.mem.alloc(12) };
            e.mem.set_u32(table + 0xcc, 0x0f01_4310);
            e.register_double(0x0f01_4310, move |_, _| shape.into_ret());
            if shape != 0 {
                let container = e.mem.alloc(20);
                e.mem.set_u32(shape, table);
                e.mem.set_u32(shape + 8, container);
                e.mem.set_u32(container + 16, table);
                e.mem.set_u32(table + 8, 0x0f01_4320);
                e.mem.set_u32(table + 12, 0x0f01_4330);
                e.mem.set_u32(table + 0xe0, 0x0f01_4340);
                let start = if c.word(0) == 1 { u32::MAX } else { 0 };
                e.register_double(0x0f01_4320, move |_, _| start.into_ret());
                e.register_double(0x0f01_4330, |_, a| {
                    if a[1] < 2 { a[1] + 1 } else { u32::MAX }.into_ret()
                });
                e.register_double(0x0f01_4340, |_, a| a[1].into_ret());
            }
            vec![object]
        })
        .run()
        .assert_same();
}
