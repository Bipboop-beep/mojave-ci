use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::interface::{records, INTERFACE};

#[test]
fn reset_animation() {
    Diff::new(entry!(0x006f_fe10, records::reset_animation(Ptr)))
        .family(&INTERFACE)
        .inputs(&[Input::Of(&[0, 0xdead_beef, 0x7f80_1234])])
        .setup(|e, c| {
            let text = e.mem.alloc(0x2c);
            e.mem.write(text, &[0xcd; 0x2c]);
            e.map(0x0119_f000, 4096);
            for offset in [0, 4, 8] {
                e.mem.set_u32(0x0119_f278 + offset, c.word(0) ^ offset);
            }
            vec![text]
        })
        .run()
        .assert_same();
}
#[test]
fn connect_animation() {
    Diff::new(entry!(
        0x006f_fe80,
        records::connect_animation(Ptr, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 0xff00_ff00]),
        Input::Of(&[0, 1, 0xdead_beef]),
    ])
    .setup(|e, c| {
        let text = e.mem.alloc(0x2c);
        e.mem.write(text, &[0xcd; 0x2c]);
        vec![text, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}
#[test]
fn controls_bit_three() {
    Diff::new(entry!(0x0071_1e00, records::controls_bit_three(Ptr)))
        .inputs(&[Input::Of(&[0, 7, 8, 0xffff_fff7, u32::MAX])])
        .setup(|e, c| {
            let controls = e.mem.alloc(8);
            e.mem.set_u32(controls + 4, c.word(0));
            vec![controls]
        })
        .run()
        .assert_same();
}
#[test]
fn dump_texture_packer() {
    Diff::new(entry!(0x0071_7e30,records::dump_texture_packer(Ptr)->Ret))
        .goes_by_address(&[0x0070_0350])
        .inputs(&[Input::Of(&[0, 0x5678])])
        .setup(|e, c| {
            let manager = e.mem.alloc(0x17c);
            e.mem.set_u32(manager + 0x178, c.word(0));
            e.register_double(0x0071_7e50, |e, a| Ret {
                eax: e.mem.u32(a[0]),
                ..Ret::default()
            });
            e.register_double(0x0070_0350, |_, a| Ret {
                eax: a[0] ^ 0xffff_0000,
                edx: 0x1234,
                st0: -0.125,
            });
            vec![manager]
        })
        .run()
        .assert_same();
}
#[test]
fn construct_text_data() {
    Diff::new(entry!(0x0075_9330,records::construct_text_data(Ptr,u32,u32,u32,u32,u32)->Ptr))
        .goes_by_address(&[0x0040_37b0, 0x0096_a2d0, 0x0043_8390])
        .inputs(&[Input::Of(&[0, 0x100, 0x1234_5678, u32::MAX])])
        .setup(|e, c| {
            let text = e.mem.alloc(0x28);
            e.mem.write(text, &[0xcd; 0x28]);
            for addr in [0x0040_37b0, 0x0096_a2d0, 0x0043_8390] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![text, 640, 480, 0xffff_ffff, 12, c.word(0)]
        })
        .run()
        .assert_same();
}
