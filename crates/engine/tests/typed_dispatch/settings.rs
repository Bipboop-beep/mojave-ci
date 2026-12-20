use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{settings, DISPATCH};

use settings::RegSettingCollection;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
fn setting(e: &mut Engine, prefix: u32) -> u32 {
    let setting = e.mem.alloc(12);
    let key = e.mem.alloc(32);
    e.mem.write(key, b"iTest:Section\0");
    e.mem.set_u8(key, prefix.to_le_bytes()[0]);
    e.mem
        .set_u32(setting + 8, if prefix == 0 { 0 } else { key });
    e.mem.set_u32(setting + 4, 0x7fa0_0081);
    setting
}
fn registry(e: &mut Engine, mode: u32, status: u32) -> u32 {
    let this = e.mem.alloc(0x114);
    let v = e.mem.alloc(32);
    e.mem.set_u32(this, v);
    e.mem.set_u32(v + 24, 0x031a_0000);
    e.mem.set_u32(v + 28, 0x031a_0010);
    if mode == 1 {
        e.mem.set_u32(this + 0x108, 0x243);
    }
    e.register_double(0x031a_0000, move |e, a| {
        if mode != 2 {
            e.mem.set_u32(a[0] + 0x108, 0x355);
        }
        ret(u32::from(mode != 2))
    });
    e.register(0x031a_0010, |e, a| {
        e.mem.set_u32(a[0] + 0x108, 0);
        ret(1)
    });
    e.register(0x00c3_2fb0, |_, _| ret(4));
    e.register_double(0x00fd_f000, move |e, a| {
        if status == 0 {
            e.mem.set_u32(a[7], 77);
            e.mem.set_u32(a[8], 1);
        }
        ret(status)
    });
    e.register_double(0x00fd_f00c, move |e, a| {
        if status == 0 {
            e.mem.set_u32(a[4], 78);
        }
        ret(status)
    });
    e.register_double(0x00fd_f004, move |_, _| ret(status));
    e.register_double(0x00fd_f010, move |e, a| {
        if a[3] == 1 {
            assert_eq!(e.mem.cstr(a[1]), b"sTest:Section");
        }
        ret(status)
    });
    e.register_double(0x00fd_f008, move |e, a| {
        if status == 0 {
            if e.mem.u32(a[3]) == 1 {
                assert_eq!(e.mem.u32(a[5]), 260);
                assert_eq!(e.mem.cstr(a[1]), b"sTest:Section");
                e.mem.write(a[4], b"new\0");
            } else {
                e.mem.set_u32(a[4], 0x7788);
            }
        }
        ret(status)
    });
    e.register(0x00c3_3170, |e, a| {
        let bytes = e.mem.u32(a[1]);
        e.mem.set_u32(a[0] + 4, bytes);
        ret(a[0])
    });
    this
}
fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISPATCH)
        .family(&engine_typed::crt::CRT)
}
#[test]
fn registry_handles() {
    Diff::new(entry!(
        0x00c5_d920,
        settings::open(Ptr<RegSettingCollection>, bool) -> bool
    ))
    .with(check)
    .inputs(&[Input::Flag, Input::Of(&[0, 256])])
    .setup(|e, c| vec![registry(e, 0, c.word(1)), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c5_d9b0,
        settings::close(Ptr<RegSettingCollection>) -> bool
    ))
    .with(check)
    .inputs(&[Input::Flag, Input::Of(&[0, 256])])
    .setup(|e, c| vec![registry(e, c.word(0), c.word(1))])
    .run()
    .assert_same();
}
#[test]
fn registry_values() {
    Diff::new(entry!(0x00c5_da10, settings::value_type(u32) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[98, 83, 105])])
        .setup(|e, c| vec![setting(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c5_d670,
        settings::write(Ptr<RegSettingCollection>, u32) -> bool
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 98, 99, 83, 105]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 256]),
    ])
    .setup(|e, c| vec![registry(e, c.word(1), c.word(2)), setting(e, c.word(0))])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c5_d780,
        settings::read(Ptr<RegSettingCollection>, u32) -> bool
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 98, 99, 83, 105]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 256]),
    ])
    .setup(|e, c| vec![registry(e, c.word(1), c.word(2)), setting(e, c.word(0))])
    .run()
    .assert_same();
}
fn ini(e: &mut Engine, mode: u32, dest: u32) -> Vec<u32> {
    e.map(0x010c_1a90, 8);
    e.mem.write(0x010c_1a90, b"MAIN\0");
    let p = setting(e, if mode == 0 { 0 } else { 105 });
    if mode == 1 {
        let k = e.mem.u32(p + 8);
        e.mem.set_u8(k + 5, 0);
    }
    let buf = e.mem.alloc(64);
    e.mem.write(buf, &[0xff; 64]);
    vec![p, buf * dest]
}
#[test]
fn ini_keys() {
    Diff::new(entry!(0x00c4_3da0, settings::ini_section(Ptr, u32)))
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| ini(e, c.word(0), c.word(1)))
        .with(check)
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_3e00, settings::ini_name(Ptr, u32)))
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| ini(e, c.word(0), c.word(1)))
        .with(check)
        .run()
        .assert_same();
}
fn viewer(diff: Diff) -> Diff {
    check(diff).goes_by_address(&[
        0x0044_f890,
        0x00a7_d330,
        0x00a7_d370,
        0x00a7_d3d0,
        0x00a7_d4d0,
        0x00a7_d510,
        0x00a7_d550,
        0x00a7_d5e0,
        0x0096_a610,
        0x00a9_9b20,
    ])
}
fn strings(e: &mut Engine) -> u32 {
    for addr in [
        0x00a7_d330,
        0x00a7_d370,
        0x00a7_d3d0,
        0x00a7_d4d0,
        0x00a7_d510,
        0x00a7_d550,
        0x00a7_d5e0,
    ] {
        e.register_double(addr, move |_, a| ret(addr ^ a.last().unwrap()));
    }
    e.register(0x0096_a610, |e, a| {
        let n = e.mem.u32(a[0]);
        let text = e.mem.u32(a[1]);
        e.mem.set_u32(a[0] + 4 + 4 * n, text);
        e.mem.set_u32(a[0], n + 1);
        ret(n)
    });
    e.register(0x0044_f890, |_, _| ret(17));
    e.register(0x00a9_9b20, |_, _| ret(0));
    e.mem.alloc(32)
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(
        0x00c5_d610,
        settings::registry_strings(Ptr<RegSettingCollection>, u32) -> u32
    ))
    .with(viewer)
    .setup(|e, _| vec![e.mem.alloc(0x114), strings(e)])
    .run()
    .assert_same();

    Diff::new(entry!(0x00c4_3d00, settings::ini_strings(Ptr, Ptr) -> u32))
        .with(viewer)
        .setup(|e, _| vec![e.mem.alloc(0x114), strings(e)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c6_15a0, settings::array_strings(Ptr, Ptr)))
        .with(viewer)
        .setup(|e, _| {
            e.map(0x0120_43a4, 4);
            e.mem.set_u32(0x0120_43a4, 0x1234);
            let array = e.mem.alloc(20);
            e.mem.set_u32(array + 12, 33);
            vec![array, strings(e)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c3_3280, settings::setting_strings(Ptr, Ptr)))
        .with(viewer)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[98, 99, 104, 105, 102, 83, 120]), Input::Flag])
        .setup(|e, c| {
            e.map(0x0108_0198, 4);
            e.mem.set_u8(0x0108_0198, 0);
            let p = setting(e, c.word(0));
            if c.word(1) == 0 {
                return vec![p, strings(e)];
            }
            // The name at this + 8 is read before the null setting fallback.
            e.map(0, 4096);
            e.mem.set_u32(8, e.mem.u32(p + 8));
            e.map(0x0120_2000, 4096);
            e.mem.set_u32(0x0120_2800, 0xa5a5_a5a5);
            vec![0, strings(e)]
        })
        .run()
        .assert_same();
}
#[test]
fn integer_array_lifetime() {
    Diff::new(entry!(0x00a9_9a50, settings::delete_integers(Ptr, u32) -> Ptr))
        .family_with_doubles(&DISPATCH)
        .goes_by_address(&[0x00aa_1460, 0x00a7_b300])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let a = e.mem.alloc(20);
            let values = e.mem.alloc(12);
            e.mem.set_u32(a + 16, values);
            for addr in [0x00aa_10f0, 0x00aa_1460, 0x00a7_b300] {
                e.register(addr, |_, _| ret(0));
            }
            vec![a, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn warning_arguments() {
    Diff::new((0x00c3_35a0, settings::warning as AbiFn))
        .family_with_doubles(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let n = c.word(0);
            e.register_double(0x00c3_be40, move |e, a| {
                let mut value = a[1];
                for i in 0..n {
                    value = value.rotate_left(5) ^ e.mem.u32(a[2] + 4 * i);
                }
                ret(value)
            });
            let mut args = vec![0x1234];
            args.extend(1..=n);
            args
        })
        .run()
        .assert_same();
}
