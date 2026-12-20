use engine as _;
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::forms::save_files;
const PATHS: &[u32] = &[
    0x0040_6d30,
    0x0040_6d50,
    0x0045_6a20,
    0x0040_3df0,
    0x0046_4f30,
    0x004d_c110,
    0x0086_0ae0,
    0x0040_6d00,
    0x00fd_f0b8,
    0x00fd_f0d4,
    0x00ec_862c,
    0x0040_1000,
    0x00b0_0260,
    0x0040_ab30,
    0x0044_a670,
    0x00ec_7ec0,
    0x0085_7950,
    0x0048_12f0,
];
fn stream(e: &mut Engine) -> u32 {
    let file = e.mem.alloc(16);
    let table = e.mem.alloc(0x24);
    e.mem.set_u32(file, table);
    e.mem.set_u32(table + 0x18, 0x00ff_a100);
    e.mem.set_u32(table + 0x20, 0x00ff_a200);
    e.register_double(0x00ff_a100, |_, _| 0x1234u32.into_ret());
    e.register_double(0x00ff_a200, |_, _| Ret::default());
    file
}
#[test]
fn save_file_rotation_renames_the_cosave_first_and_reopens_existing_streams() {
    Diff::new(entry!(0x0085_7370,save_files::open_save(Ptr,Ptr,Ptr,u32)->Ptr))
        .goes_by_address(PATHS)
        // Re-saving closes the original stream and calls the same entry in new-file mode.
        .goes_by_address(&[0x0085_7370])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
        .setup(|e, c| {
            let mode = c.word(0);
            let game = e.mem.alloc(24);
            let file = stream(e);
            for &addr in PATHS {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x0040_1000, move |_, _| {
                if mode == 11 { 0 } else { file }.into_ret()
            });
            e.register_double(0x00b0_0260, |_, a| a[0].into_ret());
            e.register_double(0x0040_6d30, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret::default()
            });
            e.register_double(0x0040_6d50, |e, a| {
                e.mem.set_u32(a[0] + 4, a[2]);
                Ret::default()
            });
            e.register_double(0x0045_6a20, move |e, _| {
                let n = e.mem.u32(game);
                e.mem.set_u32(game, n + 1);
                (mode != 0 && (mode != 1 || n == 0)).into_ret()
            });
            e.map(0x011d_e000, 0x1000);
            e.mem.set_u32(0x011d_e45c, game);
            e.on_site_for_test(0x0085_762b, |e, a| {
                let game = e.mem.u32(0x011d_e45c);
                e.mem.set_u32(game + 4, a[0]);
                e.mem.set_u32(game + 8, a[1]);
                None
            });
            e.register_double(0x00ec_862c, move |e, a| {
                assert_eq!(e.mem.u32(game + 4), a[0]);
                assert_eq!(e.mem.u32(game + 8), a[1]);
                e.mem.set_u32(game + 12, 1);
                Ret::default()
            });
            e.register_double(0x0040_ab30, |_, _| 0x123au32.into_ret());
            e.register_double(0x0044_a670, move |_, _| {
                if mode == 4 { 3u32 } else { 12 }.into_ret()
            });
            e.register_double(0x00ec_7ec0, move |_, a| {
                u32::from(a[2] == 5 && mode != 5).into_ret()
            });
            e.register_double(0x0048_12f0, move |_, _| (mode == 6).into_ret());
            let given = if (4..=9).contains(&mode) { file } else { 0 };
            let action = match mode {
                3 | 7 => 1,
                8 => 2,
                9 => 3,
                10 => 4,
                _ => 0,
            };
            vec![game, given, if mode == 0 { 0 } else { 0x9876 }, action]
        })
        .run()
        .assert_same();
}
