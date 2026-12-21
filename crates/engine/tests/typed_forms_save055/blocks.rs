use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Case, Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_blocks;
const CALLS: &[u32] = &[
    0x004b_9ba0,
    0x006b_7f20,
    0x0048_39c0,
    0x00ec_43fb,
    0x0043_fcd0,
    0x0085_f150,
    0x0085_f3d0,
    0x0085_f6c0,
    0x0085_5010,
    0x0040_1030,
    0x0040_5430,
    0x0085_79e0,
    0x0092_6690,
    0x005b_5e40,
];
const CASES: &[Input] = &[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])];
fn setup_blocks(e: &mut Engine, c: &Case) -> Vec<u32> {
    let mode = c.word(0);
    e.map(0x011d_e000, 0x1000);
    let game = e.mem.alloc(0x68);
    let map = e.mem.alloc(12);
    let reference = e.mem.alloc(0x6c);
    let table = e.mem.alloc(0x290);
    let block = e.mem.alloc(12);
    e.mem.set_u32(game, 0x1234);
    e.mem.set_u32(game + 4, if mode == 3 { 0x3456 } else { 0 });
    e.mem.set_u32(game + 0x14, 0x9988);
    for offset in [0x58, 0x5c, 0x60, 0x64] {
        e.mem.set_u32(game + offset, map);
    }
    e.mem.set_u32(0x011d_e45c, game);
    e.mem.set_u32(0x011d_ea3c, reference);
    e.mem.set_u32(reference, table);
    e.mem.set_u32(reference + 0x68, reference);
    e.mem
        .set_u32(reference + 8, if mode == 6 { 0x820 } else { 0x20 });
    e.mem.set_u32(reference + 12, 0xff00_3344);
    e.mem.set_u32(table + 0x28c, 0x00ff_a000);
    e.mem.set_u32(table + 0x130, 0x00ff_a010);
    e.register_double(0x00ff_a000, move |_, _| {
        if mode == 7 { 0x100u32 } else { 0 }.into_ret()
    });
    e.register_double(0x00ff_a010, |_, _| 0xabcdu32.into_ret());
    for &addr in CALLS {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x004b_9ba0, move |_, _| {
        if mode == 0 { 0u32 } else { 2 }.into_ret()
    });
    e.register_double(0x006b_7f20, move |e, a| {
        let next = e.mem.u32(a[1]) - 1;
        e.mem.set_u32(a[1], next);
        e.mem.set_u32(a[2], next * 0x3456);
        e.mem.set_u32(a[3], block + 4 * next);
        Ret::default()
    });
    e.register_double(0x0048_39c0, move |_, _| reference.into_ret());
    e.register_double(0x00ec_43fb, move |_, a| {
        if mode == 1 || mode == 2 && a[3] == 0x0118_a6d4 {
            0
        } else {
            reference
        }
        .into_ret()
    });
    e.register_double(0x0043_fcd0, move |_, _| (mode >= 4).into_ret());
    e.register_double(0x0040_1030, move |e, a| {
        e.mem.set_u32(a[0], 0xdddd_dddd);
        for offset in [0x58, 0x5c, 0x60, 0x64] {
            e.mem.set_u32(game + offset, map + 4);
        }
        Ret::default()
    });
    vec![game]
}
#[test]
fn animation_zero_key_is_the_player() {
    Diff::new(entry!(0x0085_f070, save_blocks::load_animations(Ptr)))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(setup_blocks)
        .run()
        .assert_same();
}
#[test]
fn attached_animation_requeues_without_freeing() {
    Diff::new(entry!(0x0085_f2e0, save_blocks::load_attached(Ptr)))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(setup_blocks)
        .run()
        .assert_same();
}
#[test]
fn havok_preserves_blocks_for_missing_nodes() {
    Diff::new(entry!(0x0085_f5d0, save_blocks::load_havok(Ptr)))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(setup_blocks)
        .run()
        .assert_same();
}
#[test]
fn controllers_restore_the_active_buffer() {
    Diff::new(entry!(0x0085_f450, save_blocks::load_controllers(Ptr)))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(CASES)
        .setup(setup_blocks)
        .run()
        .assert_same();
}
#[test]
fn map_values_include_the_size_prefix() {
    Diff::new(entry!(
        0x0085_efc0,
        save_blocks::read_block(Ptr, Ptr, u32, u16)
    ))
    .goes_by_address(&[0x0085_ef80, 0x0085_79e0, 0x0084_4700])
    .inputs(&[Input::Of(&[0, 3, 65535])])
    .setup(|e, c| {
        e.register_double(0x0085_ef80, |e, a| {
            let block = e.mem.alloc(a[1] + 2);
            e.mem.set_u16(block, a[1] as u16);
            block.into_ret()
        });
        e.register_double(0x0085_79e0, |e, a| {
            if a[2] != 0 {
                e.mem.set_u8(a[1] + a[2] - 1, 0x77);
            }
            Ret::default()
        });
        e.register_double(0x0084_4700, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        vec![0x1234, e.mem.alloc(4), 0xff00_1234, c.word(0)]
    })
    .run()
    .assert_same();
}
