use engine as _;
use engine_core::{
    prelude::*,
    typed::{
        diff::{Diff, Input},
        leaf::LEAVES,
    },
};
use engine_typed::forms::saved_references;

#[test]
fn saved_objects_reuse_matching_bases_replace_stale_forms_and_select_projectiles() {
    Diff::new(entry!(0x0085_9a90,saved_references::create_saved(Ptr,u32,Ptr)->Ptr))
        .family(&LEAVES)
        .goes_by_address(&[
            0x0040_4eb0,
            0x0040_4ee0,
            0x0048_39c0,
            0x00ec_43fb,
            0x0085_a2e0,
            0x0040_1170,
            0x0040_1000,
            0x008d_1d30,
            0x008d_43a0,
            0x0055_a2f0,
            0x008c_ab20,
            0x0080_f6e0,
            0x0081_92a0,
            0x0081_17d0,
            0x0057_5690,
            0x0046_a010,
            0x005b_5e40,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, c| {
            let kind = c.word(0);
            let base = c.word(1);
            let mode = c.word(2);
            let game = e.mem.alloc(32);
            let record = e.mem.alloc(12);
            let existing = e.mem.alloc(64);
            let bound = e.mem.alloc(32);
            let table = e.mem.alloc(0x12c);
            e.mem
                .set_u32(existing + 32, if mode == 1 { bound } else { 0 });
            e.mem.set_u32(record, kind);
            e.mem.set_u32(record + 4, base);
            e.mem.set_u32(record + 8, 211);
            e.mem.set_u32(table + 0x128, 0xee000128);
            e.register_double(0xee000128, |e, a| {
                e.mem.set_u32(a[0] + 12, a[1]);
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, a| {
                let form = if a[0] == 0xff001111 {
                    if mode == 0 {
                        0
                    } else {
                        existing
                    }
                } else {
                    bound
                };
                form.into_ret()
            });
            e.register_double(0x00ec_43fb, move |_, a| {
                if (mode == 3 && a[0] == bound) || (mode == 4 && a[0] == existing) {
                    0u32
                } else {
                    a[0]
                }
                .into_ret()
            });
            e.register_double(0x0040_1170, move |_, _| (0x2a + base).into_ret());
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            for addr in [
                0x008d_1d30,
                0x008d_43a0,
                0x0055_a2f0,
                0x008c_ab20,
                0x0080_f6e0,
                0x0081_92a0,
                0x0081_17d0,
            ] {
                e.register_double(addr, move |e, a| {
                    e.mem.set_u32(a[0], table);
                    a[0].into_ret()
                });
            }
            for addr in [
                0x0040_4eb0,
                0x0040_4ee0,
                0x0085_a2e0,
                0x0057_5690,
                0x0046_a010,
                0x005b_5e40,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![game, 0xff001111, record]
        })
        .run()
        .assert_same();
}
#[test]
fn moved_reference_uses_last_matching_plugin_and_restores_actor_or_extra_data() {
    Diff::new(entry!(0x0085_9f20,saved_references::load_moved(Ptr,u32,Ptr)->Ptr))
        .goes_by_address(&[
            0x0048_39c0,
            0x00ec_43fb,
            0x0055_04e0,
            0x0040_6d90,
            0x0048_4e60,
            0x0047_39b0,
            0x0047_34d0,
            0x0058_54f0,
            0x0055_0e10,
            0x0047_2660,
            0x0056_4480,
            0x0046_01d0,
            0x0043_0830,
            0x0087_f890,
            0x005d_43c0,
            0x0041_b180,
            0x0041_b120,
            0x005b_5e40,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mode = c.word(0);
            let actor = c.word(1) != 0;
            let moved = e.mem.alloc(48);
            let table = e.mem.alloc(0x200);
            e.mem.set_u32(table + 0x88, 0xee000088);
            e.mem.set_u32(table + 0x1f4, 0xee0001f4);
            e.mem.set_u32(moved, if actor { 5 } else { 0 });
            e.mem.set_u32(moved + 16, 77);
            e.mem.set_f32(moved + 4, -4096.75);
            e.mem.set_f32(moved + 8, 8191.75);
            e.register_double(0xee000088, |_, _| Ret::default());
            e.register_double(0xee0001f4, |_, a| (a[0] + 4).into_ret());
            e.register_double(0x0048_39c0, |_, _| 123u32.into_ret());
            e.register_double(0x00ec_43fb, move |_, a| {
                let hit = match a[3] {
                    0x0118_3fb4 => mode == 1 || mode == 3,
                    0x0118_3fd0 => matches!(mode, 2 | 4 | 5),
                    0x0118_46d4 => actor,
                    _ => false,
                };
                (if hit { a[0] } else { 0 }).into_ret()
            });
            e.register_double(0x0055_04e0, move |_, _| {
                if mode == 5 { -1i32 } else { 3 }.into_ret()
            });
            e.register_double(0x0040_6d90, |_, a| {
                (f32::from_bits(a[0]).round_ties_even() as i32).into_ret()
            });
            e.register_double(0x0048_4e60, |_, a| (10 + a[1]).into_ret());
            e.register_double(0x0047_39b0, |_, a| (a[0] + 1).into_ret());
            e.register_double(0x0047_34d0, |_, a| (a[0] != 12).into_ret());
            e.register_double(0x0058_54f0, |_, a| (a[1] != 12).into_ret());
            e.register_double(0x0055_0e10, move |_, _| (mode < 3).into_ret());
            e.register_double(0x0047_2660, |_, a| (a[0] + 256).into_ret());
            e.register_double(0x0056_4480, move |e, a| {
                let r = e.mem.alloc(96);
                e.mem.set_u32(r, table);
                e.mem.set_u32(r + 4, a[0]);
                e.mem.set_u32(r + 24, 0x7fc00012);
                r.into_ret()
            });
            e.register_double(0x0043_0830, |_, a| (a[0] + 16).into_ret());
            e.register_double(0x005d_43c0, |_, a| (a[0] + 0x44).into_ret());
            for addr in [
                0x0046_01d0,
                0x0087_f890,
                0x0041_b180,
                0x0041_b120,
                0x005b_5e40,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![0, 1234, moved]
        })
        .run()
        .assert_same();
}
