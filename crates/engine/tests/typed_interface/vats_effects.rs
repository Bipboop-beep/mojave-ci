use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::{
    animation, cell_refs, crt, draw, extra_data, game_update,
    interface::{self, vats_effects},
    multibound, scene, scripts, shader,
};

#[test]
fn construct_initializes_targets_settings_and_accumulator() {
    Diff::new(entry!(0x007f_fec0, vats_effects::construct(Ptr) -> Ptr))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&animation::ANIMATION)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&crt::CRT)
        .family(&game_update::GAME_UPDATE)
        .family(&multibound::MULTIBOUND)
        .family(&scene::SCENE)
        .family(&scripts::SCRIPTS)
        .family_with_doubles(&shader::SHADER)
        .family_with_doubles(&interface::INTERFACE)
        .goes_by_address(&[
            0x00b6_60d0,
            0x00a6_1b90,
            0x00ec_782f,
            0x00fd_f094,
            0x00fd_f044,
            0x00fd_f1dc,
            0x00fd_f160,
            0x00fd_f05c,
            0x00fd_f1d0,
        ])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            for page in [
                0x010a_4000,
                0x011a_c000,
                0x011c_1000,
                0x011d_b000,
                0x011f_4000,
                0x011f_6000,
                0x011f_8000,
            ] {
                e.map(page, 0x1000);
            }
            e.mem.set_u32(0x011f_6394 + 0x14, 1234);
            e.mem.set_i32(0x011d_b75c + 4, 100);
            e.mem.set_u32(0x011d_b744 + 4, 0);
            let this = e.mem.alloc(0x300);
            let acc = e.mem.alloc(0x280);
            e.register_double(0x00fd_f1c0, |e, a| {
                let eax = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], eax);
                Ret {
                    eax,
                    ..Default::default()
                }
            });
            e.register_double(0x00b6_60d0, |_, a| Ret {
                eax: a[0],
                ..Default::default()
            });
            e.mem.set_u32(
                0x011d_b6c0,
                [2.5f32.to_bits(), 0x7f80_1234][c.word(0) as usize],
            );
            let ptd = e.mem.alloc(0x100);
            let alloc_ref = e.mem.alloc(4);
            let allocator = e.mem.alloc(8);
            let alloc_vt = e.mem.alloc(0x20);
            e.mem.set_u32(0x011f_6080, alloc_ref);
            e.mem.set_u32(alloc_ref, allocator);
            e.mem.set_u32(allocator, alloc_vt);
            e.mem.set_u32(alloc_vt + 4, 0xdead_0004);
            e.register_double(0xdead_0004, move |_, _| Ret {
                eax: acc,
                ..Default::default()
            });
            e.register_double(0x00a6_1b90, |_, _| Ret::default());
            e.register_double(0x00ec_782f, |_, _| Ret::default());
            e.register_double(0xdead_f044, move |_, _| Ret {
                eax: ptd,
                ..Default::default()
            });
            e.register_double(0x00fd_f094, |_, _| Ret {
                eax: 42,
                ..Default::default()
            });
            e.register_double(0x00fd_f044, |_, _| Ret {
                eax: 0xdead_f044,
                ..Default::default()
            });
            e.register_double(0x00fd_f1dc, |_, _| Ret::default());
            e.register_double(0x00fd_f160, |_, _| Ret::default());
            e.register_double(0x00fd_f05c, |_, _| Ret::default());
            e.register_double(0x00fd_f1d0, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn draw_target_to_texture_handles_skip_queries_and_restore() {
    Diff::new(entry!(
        0x0080_0f30,
        vats_effects::draw_target_to_texture(Ptr, u32, i32, u8, u32, u32, u8)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&cell_refs::CELL_REFS)
    .family_with_doubles(&crt::CRT)
    .family(&draw::DRAW)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family(&multibound::MULTIBOUND)
    .family(&scene::SCENE)
    .family(&scripts::SCRIPTS)
    .family_with_doubles(&shader::SHADER)
    .family_with_doubles(&interface::INTERFACE)
    .goes_by_address(&[
        0x005b_5e40,
        0x005e_58f0,
        0x0080_1450,
        0x0040_1000,
        0x0042_2820,
        0x00b6_b8d0,
    ])
    .inputs(&[
        // skip (target vcall 0x22c)
        Input::Flag,
        // occlusion mode: 0, 1, 2
        Input::Of(&[0, 1, 2]),
        // End the render pass, issue occlusion queries, and vary actor refraction.
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, c| {
        for page in [
            0x0101_2000,
            0x0107_8000,
            0x011d_e000,
            0x011f_4000,
            0x011f_9000,
            0x011f_a000,
            0x011f_d000,
            0x0120_0000,
            0x0120_3000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f64(0x0101_2060, 0.0);
        let this = e.mem.alloc(0x300);
        let target = e.mem.alloc(0x100);
        let renderer = e.mem.alloc(0x300);
        let vt = e.mem.alloc(0x500);
        let rvt = e.mem.alloc(0x100);
        let query = e.mem.alloc(0x10);
        let acc = e.mem.alloc(0x280);
        e.mem.set_u32(0x011f_4748, renderer);
        e.mem.set_u32(0x011f_9fa0, renderer);
        e.mem.set_u32(this + 4, target);
        e.mem.set_u32(this + 0x2cc, acc);
        e.mem.set_u8(this + 0x118, c.word(3) as u8);
        e.mem.set_u32(this + 0x23c, 3);
        let device = e.mem.alloc(4);
        let device_table = e.mem.alloc(0x1dc);
        e.mem.set_u32(renderer + 0x288, device);
        e.mem.set_u32(device, device_table);
        e.mem.set_u32(device_table + 0x1d8, 0xdead_01d8);
        let query_table = e.mem.alloc(0x1c);
        e.mem.set_u32(query, query_table);
        e.mem.set_u32(query_table + 0x18, 0xdead_0018);
        e.register_double(0x0040_1000, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Default::default()
        });
        e.register_double(0xdead_01d8, move |e, a| {
            e.mem.set_u32(a[2], query);
            Ret::default()
        });
        e.register_double(0xdead_0018, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        let actor = c.word(4);
        let extra = e.mem.alloc(0x10);
        e.mem.set_u32(extra + 0xc, 0x7f80_1234);
        e.register_double(0x0042_2820, move |_, _| Ret {
            eax: if actor == 3 { extra } else { 0 },
            ..Default::default()
        });
        e.mem.set_u32(target, vt);
        e.mem.set_u32(renderer, rvt);
        let skip = c.word(0);
        e.mem.set_u32(vt + 0x22c, 0xdead_022c);
        e.mem.set_u32(vt + 0x100, 0xdead_0100);
        e.mem.set_u32(vt + 0x420, 0xdead_0420);
        e.mem.set_u32(vt + 0x384, 0xdead_0384);
        e.mem.set_u32(rvt + 0xb4, 0xdead_00b4);
        e.mem.set_u32(rvt + 0xac, 0xdead_00ac);
        e.register_double(0xdead_022c, move |_, _| Ret {
            eax: skip,
            ..Default::default()
        });
        e.register_double(0xdead_0100, move |_, _| Ret {
            eax: u32::from(actor != 0),
            ..Default::default()
        });
        e.register_double(0xdead_0420, |_, _| Ret::default());
        e.register_double(0xdead_0384, |_, _| Ret::default());
        e.register_double(0xdead_00b4, |_, _| Ret::default());
        e.register_double(0xdead_00ac, |_, _| Ret::default());
        e.register_double(0x005b_5e40, |_, _| Ret::default());
        e.register_double(0x005e_58f0, move |e, a| {
            e.mem.set_f32(a[2], if actor >= 2 { 1.0 } else { 0.0 });
            Ret::default()
        });
        e.register_double(0x0080_1450, |_, _| Ret::default());

        let texture = e.mem.alloc(0x34);
        e.mem.set_u32(texture + 8, 0x2345);
        e.mem.set_u32(renderer + 0x200, c.word(3));
        e.register_double(0x00b6_b8d0, |_, _| Ret::default());
        vec![this, texture, c.word(1), 1, 2, 3, c.word(2)]
    })
    .run()
    .assert_same();
}
