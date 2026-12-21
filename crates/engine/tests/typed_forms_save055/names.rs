use engine as _;
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::forms::save_names;

fn file_with_name(e: &mut Engine, text: &[u8]) -> u32 {
    let file = e.mem.alloc(64);
    let table = e.mem.alloc(32);
    let path = e.mem.alloc(300);
    e.mem.set_cstr(path, text);
    e.mem.set_u32(file, table);
    e.mem.set_u32(table + 0x18, 0xed000018);
    e.register_double(0xed000018, move |_, _| path.into_ret());
    e.register_double(0x0040_ab30, |e, a| {
        let text = e.mem.cstr(a[0]);
        text.iter()
            .rposition(|b| *b == a[1] as u8)
            .map_or(0, |i| a[0] + i as u32)
            .into_ret()
    });
    e.register_double(0x0048_12f0, |e, a| {
        let needle: &[u8] = match a[1] {
            0x0108_1aec => b"Playing Time",
            0x0103_45e0 => b"-",
            0x0106_3cd8 => b",",
            0x0108_06b0 => b".ess",
            0x0107_fad4 => b"quicksave",
            0x0107_fae0 => b"autosave",
            _ => panic!("unexpected pattern"),
        };
        let text = e.mem.cstr(a[0]);
        text.windows(needle.len())
            .position(|w| w == needle)
            .map_or(0, |i| a[0] + i as u32)
            .into_ret()
    });
    e.register_double(0x0044_a670, |e, a| {
        (e.mem.cstr(a[0]).len() as u32).into_ret()
    });
    e.register_double(0x0040_6d30, |e, a| {
        let text = if a[2] == 0x0101_1584 {
            vec![]
        } else {
            e.mem.cstr(a[2])
        };
        e.mem.set_cstr(a[0], &text);
        0u32.into_ret()
    });
    let word = e.mem.alloc(32);
    e.mem.set_cstr(word, b"Save");
    e.register_double(0x0040_3df0, move |_, _| word.into_ret());
    file
}

#[test]
fn standard_filename_parses_number_label_and_playtime_independently() {
    Diff::new(entry!(0x0086_07e0,save_names::parse_name(Ptr,Ptr,Ptr,Ptr,Ptr)->bool))
        .goes_by_address(&[
            0x0040_ab30,
            0x0048_12f0,
            0x00ec_8a19,
            0x004a_dd50,
            0x00ec_a6d3,
            0x0044_a670,
            0x0040_3df0,
            0x0040_6d00,
            0x0040_6d30,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1, 2, 4, 7]),
        ])
        .setup(|e, c| {
            let text: &[u8] = match c.word(0) {
                0 => br"dir\Save 12 - Courier, Mojave, Level 17, Playing Time 01.02.03.ess",
                1 => br"dir\Save 22 - Playing Time 02.03.04",
                2 => br"dir\Save 31 - no time.ess",
                3 => br"dir\Custom - Playing Time 10.11.12",
                4 => br"dir\Save 44 Playing Time 12.13.14",
                // Two commas in a row: the label ends before it starts.
                5 => br"dir\Save 66 - Courier,, Playing Time 12.15.16",
                _ => br"dir\Save 55 - Actor, Level 1, Playing Time 12.14.16",
            };
            let file = file_with_name(e, text);
            e.register_double(0x00ec_8a19, |e, a| {
                u32::from(!e.mem.cstr(a[0]).starts_with(b"Save ")).into_ret()
            });
            e.register_double(0x004a_dd50, |e, a| {
                // It refuses a destination of `a[2] + 1 == 0` bytes.
                if a[2] == u32::MAX {
                    return 22u32.into_ret();
                }
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                0u32.into_ret()
            });
            e.register_double(0x00ec_a6d3, |e, a| {
                String::from_utf8(e.mem.cstr(a[0]))
                    .unwrap()
                    .trim()
                    .parse::<i32>()
                    .unwrap()
                    .into_ret()
            });
            e.register_double(0x0040_6d00, |e, a| {
                let mut text = e.mem.cstr(a[3]);
                text.extend(e.mem.cstr(a[4]));
                e.mem.set_cstr(a[0], &text);
                Ret::default()
            });
            let [number, label, time] = [1, 2, 4].map(|mask| {
                if c.word(1) & mask != 0 {
                    e.mem.alloc(300)
                } else {
                    0
                }
            });
            vec![0, file, number, label, time]
        })
        .run()
        .assert_same();
}
#[test]
fn fallback_description_distinguishes_named_quick_auto_and_numbered_saves() {
    Diff::new(entry!(
        0x0085_fed0,
        save_names::describe(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[
        0x0040_6d30,
        0x0086_07e0,
        0x0086_00b0,
        0x0048_12f0,
        0x0040_3df0,
        0x0040_6d50,
        0x0040_ab30,
        0x00ec_7ec0,
        0x0044_a670,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let mode = c.word(0);
        let file = file_with_name(
            e,
            match mode {
                0 => br"dir\quicksave.ess",
                1 => br"dir\autosave.ess",
                2 => br"dir\a very long custom save name.ess",
                3 => br"dir\Save 42.ess",
                4 => br"dir\abc",
                _ => br"dir\standard.ess",
            },
        );
        e.register_double(0x0086_07e0, move |_, _| (mode == 5).into_ret());
        e.register_double(0x0086_00b0, |e, a| {
            e.mem.set_cstr(a[4], b"Label");
            Ret::default()
        });
        e.register_double(0x0040_6d50, |e, a| {
            let mut text = e.mem.cstr(a[0]);
            if a[2] == 0x0108_1aa8 {
                text.extend_from_slice(b" - ");
            } else {
                text.extend(e.mem.cstr(a[2]));
            }
            e.mem.set_cstr(a[0], &text);
            0u32.into_ret()
        });
        e.register_double(0x00ec_7ec0, |e, a| {
            u32::from(!e.mem.cstr(a[0]).starts_with(b"Save ")).into_ret()
        });
        let label = e.mem.alloc(300);
        let name = if c.word(1) == 0 { 0 } else { e.mem.alloc(300) };
        vec![0, file, 0, name, label, 0]
    })
    .run()
    .assert_same();
}
#[test]
fn header_description_clears_failed_reads_formats_fields_and_rewinds_the_open_handle() {
    Diff::new(entry!(0x0086_00b0,save_names::read_description(Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,u8)->u32))
.goes_by_address(&[0x0085_7370,0x0089_05f0,0x0086_0e20,0x0040_6d30,0x0085_78b0,0x0086_0390,0x0040_3df0,0x0040_6d00])
.inputs(&[Input::Of(&[0,1,2,3,4,5]),Input::Of(&[0,1]),Input::Of(&[0,1])])
.setup(|e,c|{
let mode=c.word(0);
let table=e.mem.alloc(32);
let file=e.mem.alloc(16);
let opened=e.mem.alloc(16);
e.mem.set_u32(file,table);
e.mem.set_u32(opened,table);
e.mem.set_u32(table+20,0xed000014);
e.map(0x010a_2000,4096);e.mem.set_u32(0x010a_2480,9);
e.register_double(0xed000014,|_,_|Ret::default());
e.register_double(0x0085_7370,move|_,_|if mode==0{0}else{opened}.into_ret());
e.register_double(0x0089_05f0,move|_,_|(mode!=1).into_ret());
e.register_double(0x0086_0e20,move|_,_|if mode==2{0u32}else{128}.into_ret());
e.register_double(0x0040_6d30,|e,a|{e.mem.set_u8(a[0],0);Ret::default()});
e.register_double(0x0085_78b0,|_,_|Ret::default());
e.register_double(0x0086_0390,move|e,a|{
e.mem.set_u16(a[5],65535);
e.mem.set_f32(a[7],match mode{4=>f32::NAN,5=>f32::INFINITY,_=>-3.75});
for i in 0..8{e.mem.set_u16(a[8]+2*i,(i+10)as u16);}
e.mem.set_u32(a[9],3_723_999);123u32.into_ret()});
e.register_double(0x0040_3df0,|_,a|a[0].into_ret());
e.register_double(0x0040_6d00,|e,a|{e.mem.set_u32(a[0],a[2]);Ret::default()});
let mut args=vec![0,file];
for _ in 0..8{args.push(if c.word(2)==0{0}else{let p=e.mem.alloc(300);e.mem.set_u32(p,u32::MAX);p});}
args.push(c.word(1));args
}).run().assert_same();
}
