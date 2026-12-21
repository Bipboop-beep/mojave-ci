use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_changes;
#[test]
fn verbose_and_compact_changes_measure_flag_specific_parts_and_process_levels() {
    Diff::new(entry!(
        0x0085_b320,
        save_changes::build_changes(Ptr, Ptr, Ptr, u32, u8, u8)
    ))
    .family(&LEAVES)
    .goes_by_address(&[
        0x0040_6d30,
        0x0085_91b0,
        0x00ec_43fb,
        0x0040_6d00,
        0x0044_a670,
        0x0040_6d50,
        0x0059_e300,
        0x0085_a450,
        0x0040_1170,
    ])
    .inputs(&[
        Input::Of(&[
            0x2a, 0x2b, 0x47, 0x46, 0x49, 0x39, 8, 0x19, 0x3a, 0x3b, 0x3c, 0x69, 0,
        ]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
    ])
    .setup(|e, c| {
        let kind = c.word(0);
        let mode = c.word(2);
        let buffer = e.mem.alloc(500);
        let form = if mode == 0 { 0 } else { e.mem.alloc(128) };
        if form != 0 {
            let table = e.mem.alloc(84);
            e.mem.set_u32(form, table);
            e.mem.set_u32(table + 80, 0xed000050);
            e.mem.set_u32(form + 32, if mode == 5 { 0 } else { 42 });
            if mode >= 2 {
                let process = e.mem.alloc(48);
                e.mem.set_u32(form + 0x68, process);
                e.mem.set_u32(process + 0x28, mode - 2);
            }
        }
        e.register_double(0xed000050, |_, a| {
            (0x10007u32.wrapping_add(a[1].rotate_right(1))).into_ret()
        });
        e.register_double(0x0040_6d30, |e, a| {
            e.mem.set_u8(a[0], 0);
            Ret::default()
        });
        e.register_double(0x0085_91b0, move |_, a| {
            if mode == 2 { 4u32 } else { a[2] }.into_ret()
        });
        e.register_double(0x00ec_43fb, move |_, a| {
            let hit = match a[3] {
                0x0118_41cc => matches!(kind, 0x3a..=0x40 | 0x69),
                0x0118_4920 | 0x0118_46d4 => matches!(kind, 0x3b | 0x3c),
                0x0118_6500 => kind == 0x47,
                _ => false,
            };
            if hit { form } else { 0 }.into_ret()
        });
        e.register_double(0x0040_6d00, |e, a| {
            let text = format!(
                "{:08x}({:08x})",
                a[2],
                a.get(3).copied().unwrap_or_default()
            );
            e.mem.set_cstr(a[0], text.as_bytes());
            Ret::default()
        });
        e.register_double(0x0044_a670, |e, a| {
            (e.mem.cstr(a[0]).len() as u32).into_ret()
        });
        e.register_double(0x0040_6d50, |e, a| {
            let mut text = e.mem.cstr(a[0]);
            match a[2] {
                0x0102_0770 => text.push(b' '),
                0x0108_0000..=0x0108_ffff => text.extend(format!("{:08x}", a[2]).as_bytes()),
                _ => text.extend(e.mem.cstr(a[2])),
            };
            assert!(text.len() < a[1] as usize);
            e.mem.set_cstr(a[0], &text);
            0u32.into_ret()
        });
        e.register_double(0x0059_e300, move |_, _| (mode == 1).into_ret());
        e.register_double(0x0085_a450, |_, a| (a[2] + 0x1001c).into_ret());
        e.register_double(0x0040_1170, move |_, _| {
            if mode == 4 { 0x11cu32 } else { 0x1c }.into_ret()
        });
        vec![0, buffer, form, u32::MAX, kind, c.word(1)]
    })
    .run()
    .assert_same();
}
