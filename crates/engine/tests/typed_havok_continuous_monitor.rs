//! Differential fixtures for Havok continuous monitor.
use engine as _;
mod hkpcontinuoussimulation_monitoring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::continuous_monitor::hkpcontinuoussimulation_monitoring;
    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

    #[test]
    fn hk_ls_do_simple_collision_response() {
        Diff::new(entry!(
            0x00d0_c480,
            hkpcontinuoussimulation_monitoring::hk_ls_do_simple_collision_response(
                u32, u32, f32, u32
            )
        ))
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            engine_core::typed::diff::Input::Of(&[0, 5, 1]),
        ])
        .setup(|e, case| {
            let (a, b, first, second, breached) = [
                (1, 1, -2.0, -1.0, 0),
                (4, 1, -2.0, -1.0, 0),
                (1, 5, -2.0, -1.0, 0),
                (1, 1, -2.0, 1.0, 0),
                (4, 1, 1.0, 2.0, 0),
                (1, 1, 2.0, 1.0, 0),
                (1, 1, 1.0, -1.0, 0),
                (1, 1, 1.0, 1.0, 1),
            ][case.word(0) as usize];
            e.register_double(0x00d0_1700, |_, _| Ret::default());
            e.map(0x0100_0000, 0x100000);
            e.mem.set_f32(0x010c_794c, 0.375);
            e.mem.set_f32(0x010c_7954, 0.5);
            e.mem.set_f32(0x010c_795c, 0.25);
            let selector = case.word(1);
            e.mem
                .set_f64(0x010c_c8d0, if selector == 1 { 0.1 } else { 0.0078125 });
            e.mem.set_f32(0x0101_e2bc, 0.1);
            e.mem.set_f32(0x0104_da48, 100.0);
            let body_a = e.mem.alloc(0x300);
            let body_b = e.mem.alloc(0x300);
            let event = e.mem.alloc(0x100);
            let manager = e.mem.alloc(0x80);
            e.mem.set_u32(event + 12, body_a);
            e.mem.set_u32(event + 16, body_b);
            e.mem.set_u32(event + 20, manager);
            e.mem.set_f32(event, 0.75);
            e.mem.set_f32(event + 4, -2.0);
            e.mem.set_u32(event + 0x24, (selector << 16) | 0x0403);
            e.mem.set_u8(body_a + 0xe8, a);
            e.mem.set_u8(body_b + 0xe8, b);
            let output = e.mem.alloc(12);
            let data = e.mem.alloc(16);
            e.mem.set_u32(output, data);
            e.mem.set_u32(output + 8, 4);
            e.register_double(0x00d9_f250, move |e, a| {
                if selector != 1 {
                    let expected = [
                        0.5f32,
                        0.03125,
                        if selector == 0 { 100. } else { 0.25 },
                        -2.,
                        0.1,
                        9.,
                    ];
                    for (i, value) in expected.into_iter().enumerate() {
                        assert_eq!(e.mem.u32(a[2] + 4 * i as u32), value.to_bits());
                    }
                } else {
                    e.mem.set_u32(event + 0x28, e.mem.u32(a[2] + 4));
                }
                e.mem.set_f32(a[6] + 4, first);
                e.mem.set_f32(a[6] + 8, second);
                e.mem.set_u8(a[6] + 0x38, breached);
                Ret::default()
            });
            args![0x4242u32, event, 9.0f32, output].to_vec()
        })
        .goes_by_address(&[0x00d9_f250, 0x00d0_1700, 0x00c7_61f0])
        .run()
        .assert_same();
    }
}
