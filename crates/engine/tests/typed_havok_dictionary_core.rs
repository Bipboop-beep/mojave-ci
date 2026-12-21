//! Differential fixtures for Havok dictionary core.
use engine as _;
mod hkdataobjectdict_dictionary {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::dictionary_core::hkdataobjectdict_dictionary;
    #[test]
    fn hk_data_array_dict_create() {
        Diff::new(entry!(0x00dc_7de0, hkdataobjectdict_dictionary::hk_data_array_dict_create(u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let vt = e.mem.alloc(8);
                e.mem.set_u32(vt + 4, 0x0900_0004);
                let allocator = e.mem.alloc(4);
                e.mem.set_u32(allocator, vt);
                let router = e.mem.alloc(0x24);
                e.mem.set_u32(router + 16, allocator);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(0x0900_0004, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register_double(0x00dc_a1c0, |_, a| Ret {
                    eax: a[0],
                    ..Ret::default()
                });
                args![1u32-case.word(0), 0u32, 0u32].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00dc_a1c0]).run()
            .assert_same();
    }

    #[test]
    fn clear_class_name() {
        Diff::new(entry!(
            0x00dc_8f20,
            hkdataobjectdict_dictionary::clear_class_name(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            let record = e.mem.alloc(16);
            e.mem.set_u32(record + 8, 0x9100);
            e.register_double(0x00d8_7800, move |_, a| Ret {
                eax: if a[0] == this { 0x9200 } else { record },
                ..Ret::default()
            });
            e.register_double(0x00d8_7820, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            e.register_double(0x00d8_74d0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, 0x9100u32 + 4 * case.word(0), 0u32].to_vec()
        })
        .goes_by_address(&[0x00d8_7800, 0x00d8_7820, 0x00d8_74d0])
        .run()
        .assert_same();
    }
}
