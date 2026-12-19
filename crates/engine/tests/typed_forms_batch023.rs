//! Exercise the TESForm pointer adjustment, cast failure and each comparison exit.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::movable;

#[test]
fn copy_movable_static() {
    Diff::new(entry!(0x004f_bfe0, movable::copy_movable_static(Ptr, Ptr)))
        .records(0x0048_51b0)
        .run()
        .assert_same();
}

#[test]
fn movable_static_differs() {
    Diff::new(entry!(0x004f_c080,movable::movable_static_differs(Ptr,Ptr)->bool))
        .records(0x0048_5270)
        .run()
        .assert_same();
}

#[test]
fn register_reference_model() {
    Diff::new(entry!(
        0x004f_d440,
        movable::register_reference_model(Ptr, u32)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[
        0x004f_d4f0,
        0x009d_9f00,
        0x0050_fd90,
        0x0045_a5e0,
        0x0050_fbf0,
    ])
    .inputs(&[
        Input::Of(&[0, 0x40000, 0x100000, 0x20000]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0x64);
        e.mem.set_u32(this + 0x60, case.word(0));
        let target = e.mem.alloc(0x148);
        let list = e.mem.alloc(12);
        let mode = case.word(1);
        e.mem
            .set_u32(target + 0x144, if mode >= 2 { list } else { 0 });
        e.mem.set_u32(list + 8, if mode == 3 { 0x1234 } else { 0 });
        e.map(0x011c_3000, 0x1000);
        e.set_global(0x011c_3b3c, 0x4444u32);
        e.register_double(0x0050_fd90, |_, a| Ret {
            eax: a[0] + 16,
            ..Ret::default()
        });
        for addr in [0x0045_a5e0, 0x0050_fbf0] {
            e.register_double(addr, |_, _| Ret::default());
        }
        vec![this, if mode == 0 { 0 } else { target }]
    })
    .run()
    .assert_same();
}

use engine_typed::forms::sound_records;

#[test]
fn copy_sound_record() {
    Diff::new(entry!(
        0x0050_4cc0,
        sound_records::copy_sound_record(Ptr, u32)
    ))
    .sound_records_world(0x0048_51b0)
    .run()
    .assert_same();
}

#[test]
fn sound_record_differs() {
    Diff::new(entry!(0x0050_4e80,sound_records::sound_record_differs(Ptr,u32)->bool))
        .sound_records_world(0x0048_5270)
        .run()
        .assert_same();
}

use engine_typed::forms::combat_style;

fn pattern(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(0x108);
    for offset in 0..0x108 {
        e.mem.set_u8(base + offset, (offset as u8).wrapping_mul(17));
    }
    base
}

#[test]
fn swap_cssd() {
    Diff::new(entry!(0x0050_5610, combat_style::swap_cssd(Ptr)))
        .swap_case()
        .run()
        .assert_same();
}
#[test]
fn swap_csad() {
    Diff::new(entry!(0x0050_57a0, combat_style::swap_csad(Ptr)))
        .swap_case()
        .run()
        .assert_same();
}
#[test]
fn swap_cstd() {
    Diff::new(entry!(0x0050_59c0, combat_style::swap_cstd(Ptr)))
        .swap_case()
        .run()
        .assert_same();
}

#[test]
fn copy_style() {
    Diff::new(entry!(0x0050_54b0, combat_style::copy_style(Ptr, u32)))
        .styles(0x0048_51b0)
        .run()
        .assert_same();
}
#[test]
fn style_differs() {
    Diff::new(entry!(0x0050_5550,combat_style::style_differs(Ptr,u32)->bool))
        .styles(0x0048_5270)
        .run()
        .assert_same();
}

#[test]
fn save_style() {
    Diff::new(entry!(0x0050_53c0, combat_style::save_style(Ptr)))
        .goes_by_address(&[
            0x0048_55a0,
            0x0048_5680,
            0x0048_5990,
            0x0040_1500,
            0x0050_59c0,
            0x0050_57a0,
            0x0050_5610,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let mode = case.word(0);
            e.map(0x011c_5000, 0x1000);
            e.mem.set_u8(0x011c_54ba, u8::from(mode != 0));
            for addr in [0x0048_55a0, 0x0048_5680] {
                e.register_double(addr, |_, _| Ret::default());
            }
            let written = e.mem.alloc(0x108);
            let record = pattern(e);
            e.register_double(0x0048_5990, move |e, a| {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(written + (a[1] - record) + i, byte);
                }
                if mode == 2 {
                    e.mem.set_u8(0x011c_54ba, 0);
                }
                Ret::default()
            });
            vec![record]
        })
        .run()
        .assert_same();
}

#[test]
fn load_style() {
    Diff::new(entry!(0x0050_5180,combat_style::load_style(Ptr,Ptr)->bool))
        .goes_by_address(&[
            0x0047_2660,
            0x0048_5110,
            0x0048_4ab0,
            0x0047_26b0,
            0x0040_1660,
            0x0047_2890,
            0x0040_1680,
            0x0047_26f0,
            0x0040_3570,
            0x0040_1460,
            0x0050_59c0,
            0x0050_57a0,
            0x0050_5610,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[7, 0x40, 0x48])])
        .setup(|e, case| {
            let base = pattern(e);
            let file = e.mem.alloc(0x300);
            let table = e.mem.alloc(0x138);
            e.mem.set_u32(base, table);
            for slot in [0x18, 0xe0, 0x134] {
                e.mem.set_u32(table + slot, 0x0090_7000 + slot);
                e.register(0x0090_7000 + slot, |_, _| Ret::default());
            }
            let mode = case.word(0);
            let size = case.word(1);
            for (addr, value) in [
                (0x0047_2660, if mode == 0 { 0 } else { 0x4a }),
                (0x0048_5110, 0),
                (0x0048_4ab0, 0),
                (0x0040_1660, size),
                (0x0040_1680, mode & 1),
                (0x0047_26f0, u32::from(mode != 2)),
                (0x0040_3570, if mode == 3 { 11 } else { 12 }),
            ] {
                e.register_double(addr, move |_, _| Ret {
                    eax: value,
                    ..Ret::default()
                });
            }
            let mut tags = [*b"OBND", *b"EDID", *b"XXXX", *b"CSTD", *b"CSAD", *b"CSSD"].into_iter();
            e.register_double(0x0047_26b0, move |_, _| Ret {
                eax: u32::from_le_bytes(tags.next().unwrap_or_default()),
                ..Ret::default()
            });
            e.register_double(0x0047_2890, move |e, a| {
                for i in 0..size.min(a[2]) {
                    e.mem.set_u8(a[1] + i, i as u8);
                }
                Ret::default()
            });
            vec![base, file]
        })
        .run()
        .assert_same();
}

trait RecordCases {
    fn records(self, components: u32) -> Diff;
    fn sound_records_world(self, components: u32) -> Diff;
    fn swap_case(self) -> Diff;
    fn styles(self, components: u32) -> Diff;
}
impl RecordCases for Diff {
    fn records(self, components: u32) -> Diff {
        self.goes_by_address(&[
            0x00ec_43fb,
            components,
            0x005e_3fa0,
            0x004f_bf00,
            0x004f_c060,
            0x004f_c130,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(move |e, case| {
            let mode = case.word(0);
            let dst = e.mem.alloc(0x74);
            let src = e.mem.alloc(0x74);
            e.mem.set_u32(dst + 0x6c, 123);
            e.mem.set_u32(src + 0x6c, if mode == 3 { 456 } else { 123 });
            e.mem.set_u8(dst + 0x70, 7);
            e.mem.set_u8(src + 0x70, if mode == 2 { 8 } else { 7 });
            e.register_double(0x00ec_43fb, move |_, a| Ret {
                eax: if mode == 0 { 0 } else { a[0] - 0x14 },
                ..Ret::default()
            });
            e.register_double(components, move |_, _| Ret {
                eax: u32::from(mode == 1),
                ..Ret::default()
            });
            vec![dst + 0x14, src + 0x14]
        })
    }
    fn sound_records_world(self, components: u32) -> Diff {
        self.family(&engine_core::typed::leaf::LEAVES)
            .goes_by_address(&[
                0x00ec_43fb,
                components,
                0x0050_4e00,
                0x0050_4e20,
                0x0040_8da0,
                0x0048_9100,
                0x0050_4e40,
                0x0050_4e60,
                0x0040_1170,
                0x0040_8b20,
                0x0048_39c0,
                0x00ec_4835,
            ])
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
            .setup(move |e, case| {
                let mode = case.word(0);
                let dst = e.mem.alloc(0x220);
                let src = e.mem.alloc(0x220);
                let form = e.mem.alloc(0x10);
                e.mem.set_u32(form + 12, 0x1234);
                e.put_vtable(0x0060_0000, &[0, 0, 0, 0, 0, 0x0061_0000, 0x0061_0100]);
                e.register(0x0061_0000, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 4),
                    ..Ret::default()
                });
                e.register(0x0061_0100, |e, a| {
                    e.mem.set_u32(a[0] + 4, a[1]);
                    Ret::default()
                });
                for base in [src, dst] {
                    e.mem.zero(base, 0x220);
                    for i in 0..10 {
                        let entry = base + 0x24 + i * 32;
                        e.mem.set_u32(entry, 0x0060_0000);
                        e.mem.set_u32(
                            entry + 4,
                            i + 100 + u32::from(base == src && mode == 3 && i == 9),
                        );
                    }
                    for i in 0..11 {
                        e.mem.set_u32(
                            base + 0x168 + i * 12,
                            i + 200 + u32::from(base == src && mode == 2 && i == 10),
                        );
                    }
                    e.mem.set_u32(base + 0x218, if mode == 7 { 0 } else { 99 });
                }
                e.mem.set_u32(src + 0x21c, u32::from(mode == 5));
                e.register_double(0x00ec_43fb, move |_, a| Ret {
                    eax: if mode == 0 { 0 } else { a[0] },
                    ..Ret::default()
                });
                e.register_double(components, move |_, _| Ret {
                    eax: u32::from(mode == 1),
                    ..Ret::default()
                });
                e.register_double(0x0040_8da0, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 4),
                    ..Ret::default()
                });
                e.register_double(0x0048_9100, |e, a| {
                    e.mem.set_u32(a[0] + 4, a[1]);
                    Ret::default()
                });
                e.register_double(0x0050_4e40, move |_, _| Ret {
                    eax: if mode == 7 { 0 } else { form },
                    ..Ret::default()
                });
                e.register_double(0x0048_39c0, move |_, _| Ret {
                    eax: if mode == 4 || mode == 7 { 0 } else { form },
                    ..Ret::default()
                });
                e.register_double(0x0040_8b20, |_, a| Ret {
                    eax: u32::from(a[0] != a[1]),
                    ..Ret::default()
                });
                e.register(0x004f_15a0, |_, _| Ret::default());
                vec![dst, src]
            })
    }
    fn swap_case(self) -> Diff {
        self.goes_by_address(&[0x0040_1080])
            .setup(|e, _| vec![pattern(e)])
    }
    fn styles(self, components: u32) -> Diff {
        self.goes_by_address(&[
            components,
            0x00ec_43fb,
            0x0043_c490,
            0x006a_b360,
            0x0050_0940,
            0x0040_1460,
            0x00ec_4835,
        ])
        .inputs(&[Input::Of(&[0, 1, 0x58, 0xb4, 0x18, 0x107, 0x108])])
        .setup(move |e, case| {
            let offset = case.word(0);
            let dst = pattern(e);
            let src = pattern(e);
            if offset < 0x108 {
                e.mem.set_u8(src + offset, 0xff);
            }
            e.register_double(0x00ec_43fb, move |_, a| Ret {
                eax: if offset == 0 { 0 } else { a[0] },
                ..Ret::default()
            });
            e.register_double(components, move |_, _| Ret {
                eax: u32::from(offset == 1),
                ..Ret::default()
            });
            vec![dst, src]
        })
    }
}
