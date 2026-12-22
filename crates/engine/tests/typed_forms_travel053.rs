use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_typed::forms::door_travel as travel;
const MODES: Input = Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
fn fixture(e: &mut Engine, calls: &[u32]) -> u32 {
    for &call in calls {
        e.register_double(call, |_, _| Ret::default());
    }
    e.map(0x011d_ea3c, 4);
    let player = e.mem.alloc(0x80);
    e.set_global(0x011d_ea3c, player);
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    player
}
#[test]
fn travel_copies_position_and_angles_then_rechecks_the_current_player() {
    const CALLS: &[u32] = &[
        0x0056_8e50,
        0x0043_a2b0,
        0x0043_a320,
        0x0040_1000,
        0x0045_6540,
        0x0046_0140,
        0x0042_5fd0,
        0x0093_be30,
        0x008d_6f30,
    ];
    Diff::new(entry!(0x0051_8b70, travel::request_door_travel(Ptr, Ptr)))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            fixture(e, CALLS);
            e.map(0x011c_9354, 1);
            let door = e.mem.alloc(16);
            let reference = e.mem.alloc(0x24);
            let data = e.mem.alloc(0x20);
            e.mem
                .set_u32(reference + 0x20, if mode == 1 { 0 } else { door });
            for i in 1..7 {
                e.mem.set_u32(data + i * 4, 0x7f800000 + i);
            }
            e.register_double(0x0056_8e50, move |_, _| {
                if mode == 2 { 0 } else { data }.into_ret()
            });
            e.register_double(0x0043_a2b0, move |_, _| {
                if mode == 3 { 0u32 } else { 0x1234 }.into_ret()
            });
            e.register_double(0x0043_a320, |_, _| 0x5678u32.into_ret());
            e.register_double(0x0045_6540, |_, a| a[0].into_ret());
            e.register_double(0x0071_7e50, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0046_0140, |_, a| (a[0] + 16).into_ret());
            e.register_double(0x0042_5fd0, move |_, a| {
                ((mode & 1 != 0) ^ (a[0] == 0xabcd)).into_ret()
            });
            e.register_double(0x0093_be30, |e, a| {
                assert_eq!(e.mem.u32(a[1] + 0x24), 0x0051_8cf0);
                e.set_global(0x011d_ea3c, 0xfeedu32);
                Ret::default()
            });
            e.register_double(0x008d_6f30, move |_, a| {
                assert_eq!(a[0], 0xfeed);
                if mode == 4 { 0u32 } else { 0xabcd }.into_ret()
            });
            vec![door, if mode == 0 { 0 } else { reference }]
        })
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}
#[test]
fn choice_skips_visited_indices_and_defers_the_preferred_door() {
    const CALLS: &[u32] = &[
        0x0057_5d70,
        0x008d_6f30,
        0x0042_5fd0,
        0x0051_9b20,
        0x0087_1a30,
        0x0096_2810,
        0x0048_7f50,
        0x0057_c850,
        0x0054_afb0,
        0x0084_d310,
        0x0096_2850,
        0x0051_9bf0,
    ];
    Diff::new(entry!(0x0051_95e0,travel::choose_destination(Ptr,u32,u32)->u32))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            fixture(e, CALLS);
            let door = e.mem.alloc(0xa0);
            let first = door + 0x88;
            e.mem.set_u32(first, 0x1111);
            e.mem.set_u32(first + 4, first + 8);
            e.mem.set_u32(first + 8, 0x2222);
            e.register_double(0x0057_5d70, move |_, _| {
                if mode <= 3 { 0u32 } else { 0x51 }.into_ret()
            });
            e.register_double(0x008d_6f30, move |_, _| {
                if mode == 1 { 0u32 } else { 0x77 }.into_ret()
            });
            e.register_double(0x0042_5fd0, move |_, _| (mode != 2).into_ret());
            e.register_double(0x0087_1a30, move |_, _| first.into_ret());
            e.register_double(0x005a_e380, move |_, _| {
                if mode == 4 { 0u32 } else { 2 }.into_ret()
            });
            e.register_double(0x0096_2810, move |_, _| {
                if mode == 5 { 0x101u32 } else { 0x100 }.into_ret()
            });
            e.register_double(0x0048_7f50, move |e, _| {
                let n = e.mem.u32(door + 4);
                e.mem.set_u32(door + 4, n + 1);
                if n == 0 || (mode == 6 && n == 1) {
                    0u32
                } else {
                    1
                }
                .into_ret()
            });
            e.register_double(0x0057_c850, move |e, a| {
                let marked = mode == 6 && e.mem.u32(door + 4) == 2;
                e.mem.set_u8(a[2], u8::from(marked));
                marked.into_ret()
            });
            e.register_double(0x0054_afb0, move |e, a| {
                e.mem.set_u32(a[2], if mode == 9 { 0x123 } else { 0 });
                if mode == 7 || (mode == 8 && a[0] == 0x1111) {
                    0
                } else {
                    a[0]
                }
                .into_ret()
            });
            vec![door, if mode == 0 { 0 } else { 0x700 }, 0xdead]
        })
        .goes_by_address(&[0x005a_e380])
        .run()
        .assert_same();
}
#[test]
fn followers_snapshot_stops_eligible_actors_and_removes_others() {
    const CALLS: &[u32] = &[
        0x005d_43c0,
        0x0042_2700,
        0x0040_1000,
        0x0096_a2d0,
        0x0090_5820,
        0x008b_c860,
        0x008b_3ad0,
        0x0086_7da0,
        0x0069_3d50,
        0x0042_2690,
        0x0047_0470,
        0x0047_02f0,
        0x0042_2720,
    ];
    Diff::new(entry!(0x0051_9290, travel::update_door_followers()))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            let player = fixture(e, CALLS);
            e.map(0x0101_2070, 8);
            e.set_global(0x0101_2070, 1.0f64);
            let followers = e.mem.alloc(16);
            let head = e.mem.alloc(16);
            let actor = e.mem.alloc(0x70);
            e.mem.set_u32(actor + 0x68, 0x800);
            e.mem.set_u32(followers + 12, head);
            if mode > 1 {
                e.mem.set_u32(head, actor);
            }
            e.register_double(0x005d_43c0, move |_, _| (player + 0x44).into_ret());
            e.register_double(0x0042_2700, move |_, _| {
                if mode == 0 { 0 } else { followers }.into_ret()
            });
            e.register_double(0x0096_a2d0, |_, a| a[0].into_ret());
            for call in [0x0090_5820, 0x005a_e3d0] {
                e.register_double(call, |e, a| {
                    let v = e.mem.u32(a[1]);
                    e.mem.set_u32(a[0], v);
                    Ret::default()
                });
            }
            e.register_double(0x008b_c860, move |_, _| (mode & 1 != 0).into_ret());
            e.register_double(0x0086_7da0, move |_, _| {
                if mode == 3 { f64::NAN } else { 12.5000007f64 }.into_ret()
            });
            e.register_double(0x0042_2690, move |e, _| {
                e.mem.set_u32(head, 0);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x005a_e3d0])
        .run()
        .assert_same();
}
fn reference(e: &mut Engine, base: u32) -> u32 {
    let form = e.mem.alloc(0x48);
    let table = e.mem.alloc(0x1f8);
    e.mem.set_u32(form, table);
    e.mem.set_u32(form + 0x20, base);
    e.mem.set_u32(table + 0x1f4, 0x00ab_12f4);
    e.register_double(0x00ab_12f4, |_, a| (a[0] + 0x30).into_ret());
    form
}
#[test]
fn link_pair_checks_both_bases_and_places_markers_or_rotated_offsets() {
    const CALLS: &[u32] = &[
        0x00ec_43fb,
        0x0056_8e50,
        0x0056_8e70,
        0x0040_3e20,
        0x0040_4010,
        0x0053_7e90,
        0x0056_9b20,
        0x006f_4ed0,
        0x0043_0830,
        0x0043_a280,
        0x0057_2500,
        0x0051_7fa0,
        0x0043_9180,
        0x0043_9e90,
    ];
    Diff::new(entry!(0x0051_9810, travel::link_doors(u32, u32)))
        .family(&LEAVES)
        .goes_by_address(CALLS)
        .inputs(&[MODES])
        .setup(|e, c| {
            let mode = c.word(0);
            fixture(e, CALLS);
            let first = reference(e, 0x118);
            let second = reference(e, 0x218);
            let marker = reference(e, 0x318);
            e.map(0x0101_7a40, 8);
            e.set_global(0x0101_7a40, 0.25000001f64);
            e.map(0x0102_b3c8, 4);
            e.set_global(
                0x0102_b3c8,
                if mode == 9 {
                    0x7f800123u32
                } else {
                    0.25f32.to_bits()
                },
            );
            e.mem.set_u32(second + 0x30 + 8, 1.5f32.to_bits());
            for (setting, value) in [(0x011c_9398, 3.0f32), (0x011c_93c4, 4.0)] {
                e.map(setting, 4);
                e.mem.set_f32(setting, value);
            }
            e.register_double(0x00ec_43fb, move |_, a| {
                if mode == 2 && a[0] == 0x118 { 0 } else { a[0] }.into_ret()
            });
            e.register_double(0x0056_8e50, move |_, a| {
                u32::from(mode == 3 && a[0] == second).into_ret()
            });
            e.register_double(0x0056_8e70, move |e, a| {
                if mode == 4 && a[0] == first {
                    0
                } else {
                    e.mem.alloc(32)
                }
                .into_ret()
            });
            e.register_double(0x0040_3e20, |_, a| a[0].into_ret());
            e.register_double(0x0040_4010, |_, a| {
                f64::from(f32::from_bits(a[1])).into_ret()
            });
            e.register_double(0x0056_9b20, move |_, a| {
                if mode == 5 || (mode == 6 && a[0] == first) {
                    marker
                } else {
                    0
                }
                .into_ret()
            });
            e.register_double(0x0043_0830, |_, a| (a[0] + 0x30).into_ret());
            e.register_double(0x0051_7fa0, |_, a| (a[0] == 0x118).into_ret());
            e.register_double(0x0043_9e90, |_, a| a[1].into_ret());
            e.register_double(0x0043_a280, |e, a| {
                let angle = e.mem.u32(a[1] + 8);
                e.mem.set_u32(a[0] + 24, angle);
                Ret::default()
            });
            vec![
                if mode == 0 { 0 } else { first },
                if mode == 1 { first } else { second },
            ]
        })
        .run()
        .assert_same();
}
