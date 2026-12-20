use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_sections as sections;

const BUFFER: &[u32] = &[
    0x0085_8600,
    0x0085_86a0,
    0x0085_8700,
    0x0085_58a0,
    0x0085_7b50,
];
fn world(e: &mut Engine, stats: bool) -> (u32, u32) {
    e.map(0x011d_e000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    let game = e.mem.alloc(0x50);
    let file = e.mem.alloc(0x100);
    e.mem.set_u32(file, 4);
    e.mem.set_u32(game + 0x44, if stats { 0x1234 } else { 0 });
    for &addr in BUFFER {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x0085_7b50, |e, a| {
        let at = e.mem.u32(a[1]);
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[1] + at, &bytes);
        e.mem.set_u32(a[1], at + a[3]);
        a[3].into_ret()
    });
    e.register_double(0x0085_8600, |e, a| {
        let buffer = e.mem.alloc(32);
        e.mem.set_u32(a[0] + 0x14, buffer);
        buffer.into_ret()
    });
    (game, file)
}
#[test]
fn current_buffer_tracks_allocations_and_failures() {
    Diff::new(entry!(0x0085_8600,sections::create_buffer(Ptr,u32)->Ptr))
        .family(&LEAVES)
        .goes_by_address(&[0x0040_4eb0, 0x0040_4ee0, 0x0040_1000])
        .inputs(&[Input::Of(&[0, 16, u32::MAX])])
        .setup(|e, c| {
            let game = e.mem.alloc(0x18);
            e.mem.set_u32(game + 0x14, 0xfeed_beef);
            for at in [0x0040_4eb0, 0x0040_4ee0] {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0040_1000, |e, a| {
                if a[0] > 16 {
                    0
                } else {
                    e.mem.alloc(a[0].max(1))
                }
                .into_ret()
            });
            vec![game, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn effects_keep_the_full_size_and_skip_empty_payloads() {
    Diff::new(entry!(0x0085_8570, sections::save_effects(Ptr, Ptr)))
        .goes_by_address(BUFFER)
        .goes_by_address(&[0x0097_55b0, 0x0097_56c0])
        .inputs(&[Input::Of(&[0, 1, 0x1_0001]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (game, file) = world(e, c.word(1) != 0);
            let size = c.word(0);
            e.register_double(0x0097_55b0, move |_, _| size.into_ret());
            e.register_double(0x0097_56c0, |_, _| Ret::default());
            vec![game, file]
        })
        .run()
        .assert_same();
}
#[test]
fn globals_skip_empty_nodes_and_truncate_the_block_length() {
    Diff::new(entry!(0x0085_8480, sections::save_variables(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(BUFFER)
        .goes_by_address(&[
            0x0046_1190,
            0x005a_e380,
            0x0052_6ac0,
            0x0085_79b0,
            0x0085_7a10,
        ])
        .inputs(&[
            Input::Of(&[0, 2, 0xffff]),
            Input::Of(&[0x8000_0000, 0x7fc0_4321, 0x3f80_0000]),
        ])
        .setup(|e, c| {
            let count = c.word(0);
            let value = c.word(1);
            let (game, file) = world(e, count != 2);
            let list = e.mem.alloc(24);
            for i in 0..3 {
                let node = list + i * 8;
                let variable = e.mem.alloc(16);
                e.mem.set_u32(variable + 12, 0xff00_0011 + i);
                e.mem.set_u32(node, if i == 1 { 0 } else { variable });
                e.mem.set_u32(node + 4, if i == 2 { 0 } else { node + 8 });
            }
            e.register_double(0x0046_1190, move |_, _| {
                if count == 0 { 0 } else { list }.into_ret()
            });
            e.register_double(0x005a_e380, move |_, _| count.into_ret());
            e.register_double(0x0052_6ac0, move |_, _| f32::from_bits(value).into_ret());
            for at in [0x0085_79b0, 0x0085_7a10] {
                e.register_double(at, |e, a| {
                    let dest = e.mem.u32(a[0] + 0x14);
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(dest, &bytes);
                    e.mem.set_u32(a[0] + 0x14, dest + a[2]);
                    Ret::default()
                });
            }
            vec![game, file]
        })
        .run()
        .assert_same();
}
#[test]
fn global_sections_preserve_location_fallbacks_and_block_order() {
    const CALLS: &[u32] = &[
        0x0084_c580,
        0x004f_d3e0,
        0x0059_bb30,
        0x0057_5d70,
        0x008d_6f30,
        0x0043_6aa0,
        0x0085_8480,
        0x0045_9100,
        0x0045_9230,
        0x0097_5450,
        0x0097_54f0,
        0x0046_dd00,
        0x0063_e940,
        0x0063_e9f0,
        0x0086_1820,
        0x0070_65c0,
        0x0070_6610,
        0x004f_12b0,
        0x004f_1300,
    ];
    Diff::new(entry!(0x0085_8030, sections::save_global_data(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(BUFFER)
        .goes_by_address(CALLS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let (game, file) = world(e, c.word(0) == 2);
            let location = c.word(0);
            let full = c.word(1) != 0;
            let tes = e.mem.alloc(0x2c);
            e.mem.set_u32(0x011d_ea10, tes);
            e.mem.set_u32(tes + 0x28, 0x7788);
            let world = e.mem.alloc(16);
            let parent = e.mem.alloc(16);
            let xyz = e.mem.alloc(12);
            e.mem.set_u32(world + 12, 0x8000_0042);
            e.mem.set_u32(parent + 12, 0x309);
            for i in 0..3 {
                e.mem.set_u32(xyz + 4 * i, 0x7fc0_0000 + i);
            }
            for &at in CALLS {
                e.register_double(at, |_, _| Ret::default());
            }
            for (addr, answer) in [
                (0x0084_c580, 0xdead_beef),
                (0x004f_d3e0, world),
                (0x0059_bb30, 0x1234),
                (0x0057_5d70, if location == 2 { world } else { 0 }),
                (0x008d_6f30, if location != 0 { parent } else { 0 }),
                (0x0043_6aa0, xyz),
                (0x0046_dd00, 0x4321),
            ] {
                e.register_double(addr, move |_, _| answer.into_ret());
            }
            if full {
                for addr in [
                    0x0045_9100,
                    0x0097_5450,
                    0x0063_e940,
                    0x0070_65c0,
                    0x004f_12b0,
                ] {
                    e.register_double(addr, move |_, _| (addr & 0xfff).into_ret());
                }
            }
            vec![game, file]
        })
        .run()
        .assert_same();
}
