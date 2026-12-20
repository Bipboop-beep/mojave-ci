use super::ret;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{entry, Engine, Ptr};
use engine_typed::magic::methods;

fn owner_case(e: &mut Engine, c: &Case, offset: u32) -> Vec<u32> {
    let base = e.mem.alloc(0x60);
    let source = e.mem.alloc(0x60);
    let adjusted = e.mem.alloc(0x60);
    let table = e.mem.alloc(0x40);
    e.mem.set_u32(base + offset, table);
    let stage = c.word(0);
    for slot in [0x30, 0x34, 0x38, 0x3c] {
        let callback = 0x0090_6000 + slot;
        e.mem.set_u32(table + slot, callback);
        e.register_double(callback, move |_, _| ret(u32::from(stage == 2)));
    }
    for address in [
        0x0048_55a0,
        0x0048_7010,
        0x0040_56d0,
        0x0048_5680,
        0x0048_51b0,
        0x0040_5b10,
    ] {
        e.register(address, |_, _| ret(0));
    }
    e.register_double(0x00ec_43fb, move |_, _| {
        ret(if stage == 0 { 0 } else { adjusted })
    });
    e.register_double(0x0048_5270, move |_, _| ret(u32::from(stage == 1)));
    e.register_double(0x0040_5a00, move |_, _| ret(u32::from(stage == 3)));
    vec![base, source]
}
const OWNER_CALLS: &[u32] = &[
    0x0048_55a0,
    0x0048_7010,
    0x0040_56d0,
    0x0048_5680,
    0x0048_51b0,
    0x0040_5b10,
    0x00ec_43fb,
    0x0048_5270,
    0x0040_5a00,
];

#[test]
fn magic_form_save() {
    Diff::new(entry!(0x0040_c1d0, methods::magic_form_save(Ptr)))
        .goes_by_address(OWNER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| owner_case(e, c, 0x18)[..1].to_vec())
        .run()
        .assert_same();
}

#[test]
fn magic_form_differs() {
    Diff::new(entry!(0x0040_c450, methods::magic_form_differs(Ptr, u32) -> bool))
        .goes_by_address(OWNER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| owner_case(e, c, 0x18)[..2].to_vec())
        .run()
        .assert_same();
}

#[test]
fn magic_form_copy() {
    Diff::new(entry!(0x0040_c510, methods::magic_form_copy(Ptr, u32)))
        .goes_by_address(OWNER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| owner_case(e, c, 0x18)[..2].to_vec())
        .run()
        .assert_same();
}

#[test]
fn magic_object_save() {
    Diff::new(entry!(0x0040_c5f0, methods::magic_object_save(Ptr)))
        .goes_by_address(OWNER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| owner_case(e, c, 0x30)[..1].to_vec())
        .run()
        .assert_same();
}

#[test]
fn magic_object_differs() {
    Diff::new(entry!(0x0040_c870, methods::magic_object_differs(Ptr, u32) -> bool))
        .goes_by_address(OWNER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| owner_case(e, c, 0x30)[..2].to_vec())
        .run()
        .assert_same();
}

#[test]
fn magic_object_copy() {
    Diff::new(entry!(0x0040_c930, methods::magic_object_copy(Ptr, u32)))
        .goes_by_address(OWNER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| owner_case(e, c, 0x30)[..2].to_vec())
        .run()
        .assert_same();
}

const LOAD_CALLS: &[u32] = &[
    0x0048_5110,
    0x0047_26b0,
    0x0040_8da0,
    0x0040_5760,
    0x0040_1660,
    0x0047_2890,
    0x0048_7050,
    0x0040_3d30,
    0x0040_1680,
    0x0047_26f0,
    0x005a_e380,
    0x005b_5e40,
];

fn load_case(e: &mut Engine, c: &Case, offset: u32) -> Vec<u32> {
    let base = e.mem.alloc(0x70);
    let file = e.mem.alloc(0x300);
    let data = e.mem.alloc(16);
    let vtable = e.mem.alloc(0x184);
    let magic = e.mem.alloc(0x44);
    e.mem.set_u32(base, vtable);
    e.mem.set_u32(base + 12, 0x1357);
    e.mem.set_u32(base + offset, magic);
    for (table, slots) in [
        (vtable, &[0xe0, 0x134, 0x138, 0x180][..]),
        (magic, &[0x24, 0x28, 0x2c, 0x40][..]),
    ] {
        for &slot in slots {
            let addr = 0x0090_7000 + slot;
            e.mem.set_u32(table + slot, addr);
            e.register(addr, |_, _| ret(0));
        }
    }
    for &addr in LOAD_CALLS {
        e.register(addr, |_, _| ret(0));
    }
    let tags = [
        *b"EDID", *b"FULL", *b"OBND", *b"EFID", *b"CTDA", *b"DATA", *b"XXXX",
    ];
    let mut index = c.word(0) as usize;
    e.register_double(0x0047_26b0, move |_, _| {
        let tag = tags.get(index).copied().unwrap_or_default();
        index += 1;
        ret(u32::from_le_bytes(tag))
    });
    let mode = c.word(1);
    e.register_double(0x0047_26f0, move |_, _| ret(mode & 1));
    e.register_double(0x0040_1680, move |_, _| ret((mode >> 1) & 1));
    e.register_double(0x005a_e380, move |_, _| ret(mode & 1));
    e.register(0x0040_1660, |_, _| ret(19));
    e.register(0x0040_8da0, |_, _| ret(0x1234));
    e.register(0x0090_7024, |_, _| ret(u32::from_le_bytes(*b"DATA")));
    e.register_double(0x0090_7028, move |_, _| ret(data));
    e.register(0x0090_702c, |_, _| ret(16));
    e.register(0x0047_2890, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        ret(1)
    });
    vec![base, file]
}

#[test]
fn magic_form_load() {
    Diff::new(entry!(0x0040_c230,methods::magic_form_load(Ptr,Ptr)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(LOAD_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| load_case(e, c, 0x18))
        .run()
        .assert_same();
}

#[test]
fn magic_object_load() {
    Diff::new(entry!(0x0040_c650,methods::magic_object_load(Ptr,Ptr)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(LOAD_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| load_case(e, c, 0x30))
        .run()
        .assert_same();
}

#[test]
fn set_string_length() {
    Diff::new(entry!(
        0x0040_39c0,
        engine_typed::magic::records::set_string_length(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 0xfffe, 0xffff, 0x10000, u32::MAX])])
    .setup(|e, c| {
        let string = e.mem.alloc(8);
        e.mem.set_u32(string + 4, 0xa55a_5aa5);
        vec![string, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_string_capacity() {
    Diff::new(entry!(
        0x0040_3a00,
        engine_typed::magic::records::set_string_capacity(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 0xfffe, 0xffff, 0x10000, u32::MAX])])
    .setup(|e, c| {
        let string = e.mem.alloc(8);
        e.mem.set_u32(string + 4, 0xa55a_5aa5);
        vec![string, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_effect_setting() {
    const RELEASE: &[u32] = &[
        0x0048_3710,
        0x0046_ffb0,
        0x0040_2c40,
        0x0059_1300,
        0x0048_9070,
        0x0048_3630,
    ];
    Diff::new(entry!(0x0040_7230, methods::destroy_effect_setting(Ptr)))
        .goes_by_address(RELEASE)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let base = e.mem.alloc(0xb0);
            for i in (0..0xb0).step_by(4) {
                e.mem.set_u32(base + i, c.word(0));
            }
            for &addr in RELEASE {
                e.register(addr, |_, _| ret(0));
            }
            vec![base]
        })
        .run()
        .assert_same();
}

#[test]
fn load_object_component() {
    const CALLS: &[u32] = &[
        0x0048_92d0,
        0x0040_1660,
        0x0047_2890,
        0x0040_3570,
        0x0048_a7b0,
        0x0048_e3d0,
        0x0047_27f0,
        0x006e_cd40,
        0x0048_cd90,
        0x0047_81e0,
        0x0048_61f0,
    ];
    let tags = [
        *b"MODL", *b"MOSD", *b"MODD", *b"MODT", *b"MODS", *b"ICON", *b"ETYP", *b"SCRI", *b"DSTD",
        *b"DEST", *b"DATA", *b"XXXX",
    ];
    Diff::new(entry!(
        0x0040_9da0,
        methods::load_object_component(Ptr, Ptr, u32)
    ))
    .goes_by_address(CALLS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        Input::Flag,
    ])
    .goes_by_address(&[0x0048_92d0])
    .goes_by_address(&[0x0048_a7b0])
    .setup(move |e, c| {
        for &addr in CALLS {
            e.register(addr, |_, _| ret(0));
        }
        e.register(0x0040_1660, |_, _| ret(7));
        e.register(0x0040_3570, |_, _| ret(0x1234_5678));
        e.register(0x0047_27f0, |e, a| {
            e.mem.set_u32(a[1], 0x1234);
            ret(1)
        });
        vec![
            if c.word(1) == 0 {
                0x30
            } else {
                e.mem.alloc(0xb0) + 0x30
            },
            e.mem.alloc(0x300),
            u32::from_le_bytes(tags[c.word(0) as usize]),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn generate_magic_defaults() {
    const CALLS: &[u32] = &[
        0x0040_4eb0,
        0x0040_4ee0,
        0x0048_39c0,
        0x00ec_43fb,
        0x0040_1000,
        0x005e_2b70,
        0x0050_5c40,
        0x0040_e160,
        0x0045_c650,
        0x0087_4670,
        0x0087_eaa0,
        0x005a_e3d0,
        0x0040_8f60,
    ];
    Diff::new(entry!(0x0040_ca50, methods::generate_magic_defaults()))
        .goes_by_address(CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let mode = c.word(0);
            e.map(0x011c_3000, 0x1000);
            e.mem.set_u32(0x011c_3f2c, 0x8000);
            let table = e.mem.alloc(0x138);
            for slot in [0x128, 0x134, 0xc8] {
                let callback = 0x0090_8000 + slot;
                e.mem.set_u32(table + slot, callback);
                e.register(callback, |_, _| ret(0));
            }
            for &addr in CALLS {
                e.register(addr, |_, _| ret(0));
            }
            e.register(0x0048_39c0, |_, a| ret(a[0]));
            e.register_double(0x00ec_43fb, move |_, a| {
                ret(if mode == 1 || (mode == 2 && a[0] & 1 == 0) {
                    a[0]
                } else {
                    0
                })
            });
            e.register_double(0x0040_1000, move |e, a| {
                if mode == 3 && a[0] != 0x6c {
                    return ret(0);
                }
                let object = e.mem.alloc(a[0]);
                e.mem.set_u32(object, table);
                ret(object)
            });
            for addr in [0x005e_2b70, 0x0050_5c40, 0x0040_e160] {
                e.register(addr, |_, a| ret(a[0]));
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn format_string() {
    Diff::new((0x0040_6f60, methods::format_string as engine_core::AbiFn))
        .goes_by_address(&[0x0040_6f90])
        .inputs(&[Input::Of(&[0, 1, 2, 5, 12]), Input::Word])
        .setup(|e, c| {
            let count = c.word(0);
            e.register_double(0x0040_6f90, move |e, a| {
                let mut value = a[1];
                for i in 0..count {
                    value = value.rotate_left(5) ^ e.mem.u32(a[2] + 4 * i);
                }
                if count == 0 {
                    e.mem.set_u32(a[2], 0);
                }
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            let mut words = vec![e.mem.alloc(8), 0x4455];
            words.extend((0..count).map(|i| c.word(1).wrapping_add(i)));
            words
        })
        .run()
        .assert_same();
}
