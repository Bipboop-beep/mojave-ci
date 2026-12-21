use super::*;
use env::cast;

#[test]
fn controller_state() {
    Diff::new(entry!(0x0063_2d00,cast::controller_state(Ptr)->u32))
        .inputs(&[Input::Of(&[0, 1, 0x8000_0001, u32::MAX])])
        .setup(|e, c| {
            let controller = e.mem.alloc(0x604);
            e.mem.set_u32(controller + 0x600, c.word(0));
            vec![controller]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_hit_vectors() {
    Diff::new(entry!(0x0063_2dc0,cast::copy_hit_vectors(Ptr,Ptr)->Ptr))
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 4, 16, 32]), Input::Flag])
        .setup(|e, c| {
            let base = e.mem.alloc(64);
            for offset in (0..64).step_by(4) {
                e.mem.set_u32(base + offset, 0x7f80_0001 + offset);
            }
            let other = base + c.word(0);
            if c.word(1) == 0 {
                vec![base, other]
            } else {
                vec![other, base]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn set_cast_layers() {
    Diff::new(entry!(0x0063_2df0,cast::set_cast_layers(Ptr)->u32))
        .goes_by_address(&[0x00c8_2870])
        .inputs(&[Input::Of(&[0, 1, 0x8000_0001])])
        .setup(|e, c| {
            let eax = c.word(0);
            e.register_double(0x00c8_2870, move |_, a| {
                assert_eq!(a, [0x28, 0x700e_ef7e, 0]);
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
            vec![0]
        })
        .run()
        .assert_same();
}
