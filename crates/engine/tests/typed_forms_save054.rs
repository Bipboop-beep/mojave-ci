use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::save_maps;

const CHANGE_CALLS: &[u32] = &[
    0x0047_c850,
    0x0085_5130,
    0x0085_5100,
    0x0085_4e70,
    0x0040_5430,
    0x0085_4fe0,
];

fn change_world(e: &mut Engine, case: u32) -> u32 {
    let map = e.mem.alloc(16);
    let change = e.mem.alloc(8);
    e.mem.set_u32(map, if case == 1 { 0 } else { change });
    e.mem.set_u32(change, if case == 2 { 0xf0 } else { 0xff });
    e.mem
        .set_u32(change + 4, if case == 2 { 0 } else { 0xdead_beef });
    e.map(0x011d_e000, 0x1000);
    e.mem.set_u32(0x011d_e45c, case);
    e.register_double(0x0047_c850, |_, a| (a[0] == 0).into_ret());
    for lookup in [0x0085_5130, 0x0085_5100] {
        e.register_double(lookup, |e, a| e.mem.u32(a[0]).into_ret());
    }
    e.register_double(0x0085_4e70, |e, a| {
        let flags = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], flags & !a[1]);
        Ret::default()
    });
    e.register_double(0x0040_5430, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        true.into_ret()
    });
    e.register_double(0x0085_4fe0, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    map
}

#[test]
fn flag_removal_deletes_only_after_the_last_flag() {
    Diff::new(entry!(0x0085_5150,save_maps::clear_flags(Ptr,Ptr,u32)->bool))
        .family(&LEAVES)
        .goes_by_address(CHANGE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let map = change_world(e, c.word(0));
            let form = e.mem.alloc(16);
            e.mem.set_u32(form + 12, 0xff00_1234);
            vec![map, form, 0xf0]
        })
        .run()
        .assert_same();
}

#[test]
fn force_overrides_a_prebuilt_buffer() {
    Diff::new(entry!(0x0085_5220,save_maps::remove_by_key(Ptr,u32,u8)->bool))
        .goes_by_address(CHANGE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 0x80])])
        .setup(|e, c| vec![change_world(e, c.word(0)), 0xff00_1234, c.word(1)])
        .run()
        .assert_same();
}

const DRAIN_CALLS: &[u32] = &[
    0x004b_9ba0,
    0x006b_7f20,
    0x0043_8af0,
    0x0085_4fe0,
    0x0047_0470,
    0x0047_02f0,
    0x0040_1030,
    0x0086_3740,
    0x0086_3860,
    0x0086_3960,
];
fn drain_world(e: &mut Engine, c: &engine_core::typed::diff::Case) -> Vec<u32> {
    let map = e.mem.alloc(20);
    e.mem.set_u32(map + 4, c.word(0));
    for offset in [8, 16] {
        let list = e.mem.alloc(24);
        e.mem.set_u32(map + offset, list);
        for i in 0..3 {
            let node = list + i * 8;
            let data = if i == 1 { 0 } else { e.mem.alloc(8) };
            e.mem.set_u32(node, data);
            e.mem.set_u32(node + 4, if i == 2 { 0 } else { node + 8 });
        }
    }
    e.mem.set_u32(map + 12, 0);
    for &addr in DRAIN_CALLS {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x004b_9ba0, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(0x006b_7f20, |e, a| {
        let pos = e.mem.u32(a[1]);
        let value = e.mem.u32(a[0] + 4 + pos * 4);
        e.mem.set_u32(a[1], pos - 1);
        e.mem.set_u32(a[2], pos * 31);
        e.mem.set_u32(a[3], value);
        Ret::default()
    });
    vec![map]
}
#[test]
fn clear_all_change_data() {
    Diff::new(entry!(0x0085_4f60, save_maps::clear_changes(Ptr)))
        .family(&LEAVES)
        .goes_by_address(DRAIN_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(drain_world)
        .run()
        .assert_same();
}
#[test]
fn interior_lists_borrow_references() {
    Diff::new(entry!(0x0085_5310, save_maps::destroy_interior(Ptr)))
        .family(&LEAVES)
        .goes_by_address(DRAIN_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(drain_world)
        .run()
        .assert_same();
}
#[test]
fn exterior_lists_own_references() {
    Diff::new(entry!(0x0085_5440, save_maps::destroy_exterior(Ptr)))
        .family(&LEAVES)
        .goes_by_address(DRAIN_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(drain_world)
        .run()
        .assert_same();
}
#[test]
fn numeric_buffers_skip_null_values() {
    Diff::new(entry!(0x0085_55b0, save_maps::destroy_buffers(Ptr)))
        .family(&LEAVES)
        .goes_by_address(DRAIN_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(drain_world)
        .run()
        .assert_same();
}
fn stats_world(e: &mut Engine, mode: u32) -> (u32, u32) {
    let stats = e.mem.alloc(8);
    let map = e.mem.alloc(12);
    let header = e.mem.alloc(12);
    e.mem.set_u32(stats, map);
    e.mem.set_u32(header, 0xdead_beef);
    e.mem.set_u8(header + 4, 0xfd);
    e.mem.set_u32(header + 5, 0xf00d_1234);
    e.mem.set_u8(header + 9, 0x88);
    e.mem.set_u16(header + 10, 0xa55a);
    for &addr in STAT_CALLS {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x0040_1000, move |e, a| {
        if mode == 2 && a[0] == 8 {
            0
        } else {
            e.mem.alloc(a[0])
        }
        .into_ret()
    });
    e.register_double(0x0086_3b40, move |e, a| {
        if mode == 1 {
            e.mem.set_u32(a[2], 0x1234);
        }
        (mode == 1).into_ret()
    });
    e.register_double(0x0096_a2d0, |_, a| a[0].into_ret());
    e.register_double(0x0086_3a60, |e, a| {
        e.mem.set_u32(a[0] + 4, a[2]);
        Ret::default()
    });
    (stats, header)
}
const STAT_CALLS: &[u32] = &[
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_1000,
    0x0086_3b40,
    0x0086_3a60,
    0x0096_a2d0,
    0x007a_7eb0,
];
#[test]
fn headers_use_the_existing_or_new_sorted_list() {
    Diff::new(entry!(0x0085_5a20, save_maps::add_header(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(STAT_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let (stats, header) = stats_world(e, c.word(0));
            vec![stats, header]
        })
        .run()
        .assert_same();
}
#[test]
fn packed_header_preserves_flags_and_appends_size() {
    Diff::new(entry!(0x0085_5970, save_maps::record_size(Ptr, Ptr, u16)))
        .family(&LEAVES)
        .goes_by_address(STAT_CALLS)
        .goes_by_address(&[0x0085_5a20])
        .inputs(&[Input::Of(&[0, 0xffff, 0x1324])])
        .setup(|e, c| {
            let (stats, header) = stats_world(e, 0);
            e.register_double(0x0085_5a20, |e, a| {
                let dest = e.mem.u32(a[0]);
                for offset in [0, 4, 8] {
                    let word = e.mem.u32(a[1] + offset);
                    e.mem.set_u32(dest + offset, word);
                }
                Ret::default()
            });
            vec![stats, header, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn stats_free_type_headers_then_extra_descriptions() {
    const CALLS: &[u32] = &[
        0x004b_9ba0,
        0x0086_3bc0,
        0x0040_1030,
        0x0047_0470,
        0x0047_02f0,
    ];
    Diff::new(entry!(0x0085_5730, save_maps::destroy_stats(Ptr)))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let stats = e.mem.alloc(8);
            let map = e.mem.alloc(12);
            let table = e.mem.alloc(4);
            e.mem.set_u32(map, table);
            e.mem.set_u32(table, 0x00ff_ab10);
            e.register_double(0x00ff_ab10, |_, _| Ret::default());
            let mode = c.word(0);
            e.mem.set_u32(stats, if mode == 0 { 0 } else { map });
            e.mem.set_u32(stats + 4, 0);
            for slot in [map + 4, stats + 4] {
                let node = e.mem.alloc(16);
                let record = e.mem.alloc(12);
                let description = e.mem.alloc(4);
                e.mem.set_u32(record + 4, description);
                e.mem.set_u32(node, record);
                e.mem.set_u32(node + 4, node + 8);
                e.mem.set_u32(node + 8, 0);
                e.mem.set_u32(node + 12, 0);
                if mode == 2 {
                    e.mem.set_u32(slot, node);
                }
            }
            for &addr in CALLS {
                e.register_double(addr, |_, _| Ret::default());
            }
            e.register_double(0x004b_9ba0, move |_, _| (mode == 2).into_ret());
            e.register_double(0x0086_3bc0, |e, a| {
                let list = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[1], 0);
                e.mem.set_u8(a[2], 0xff);
                e.mem.set_u32(a[3], list);
                Ret::default()
            });
            vec![stats]
        })
        .run()
        .assert_same();
}
