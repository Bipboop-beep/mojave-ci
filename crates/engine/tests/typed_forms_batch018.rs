use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf,
};
use engine_typed::forms::{shared_queries, FORMS};

#[test]
fn signed_string_bucket_wraps_and_stops_at_nul() {
    Diff::new(entry!(0x0044_9cb0,shared_queries::string_bucket(Ptr,u32)->u32))
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Of(&[1, 17, 257, u32::MAX]),
            Input::Of(&[0, 1, 3, 17]),
        ])
        .max_cases(16)
        .setup(|e, c| {
            let table = e.mem.alloc(12);
            e.mem.set_u32(table + 8, c.word(0));
            let key = e.mem.alloc(20);
            for i in 0..20 {
                e.mem.set_u8(
                    key + i,
                    if i == c.word(1) {
                        0
                    } else {
                        [0xff, 0x80, b'A'][i as usize % 3]
                    },
                );
            }
            vec![table, key]
        })
        .run()
        .assert_same();
}

#[test]
fn ammo_form_and_indexed_list_with_head_fallback() {
    Diff::new(entry!(0x0047_4920,shared_queries::selected_ammo(Ptr)->u32))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[
            Input::Of(&[0, 0x28, 0x29, 0x55]),
            Input::Of(&[0, 1, 2, 3, u32::MAX]),
            Input::Flag,
        ])
        .max_cases(40)
        .setup(|e, c| {
            let component = e.mem.alloc(8);
            let form = e.mem.alloc(0x24);
            if c.word(0) != 0 {
                e.mem.set_u32(component + 4, form);
            }
            e.mem.set_u8(form + 4, c.word(0) as u8);
            e.mem.set_u32(form + 0x20, c.word(1));
            if c.word(2) != 0 {
                let mut node = form + 0x18;
                for item in [0x1300, 0x1500, 0x1700] {
                    e.mem.set_u32(node, item);
                    if item != 0x1700 {
                        let next = e.mem.alloc(8);
                        e.mem.set_u32(node + 4, next);
                        node = next;
                    }
                }
            }
            vec![component]
        })
        .run()
        .assert_same();
}

#[test]
fn destruction_stage_health_and_percentage_boundaries() {
    Diff::new(entry!(0x0047_7bc0,shared_queries::damage_stage(u32,u32)->u32))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::crt::CRT)
        .control_words(&[0x027f, 0x007f])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[
                0, 0x80000000, 0x42480000, 0x42480001, 0x42c80000, 0x43160000, 0x43490000,
                0x7fc01234,
            ]),
        ])
        .max_cases(40)
        .setup(|e, c| {
            e.map(0x0101_2000, 0x1000);
            e.map(0x0101_7000, 0x1000);
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_f64(0x0101_7a40, 100.0);
            let reference = e.mem.alloc(0x24);
            let table = e.mem.alloc(0x104);
            e.mem.set_u32(reference, table);
            e.mem.set_u32(table + 0x100, 0x00fe_9710);
            e.register(0x00fe_9710, |_, _| Ret::default());
            let form = e.mem.alloc(0x80);
            e.mem.set_u32(reference + 0x20, form);
            if c.word(0) >= 2 {
                e.mem.set_u8(form + 4, 0x15);
            }
            let data = e.mem.alloc(12);
            if c.word(0) >= 3 {
                e.mem.set_u32(form + 0x6c, data);
            }
            e.mem.set_u32(data, if c.word(0) == 4 { 200 } else { 0 });
            let stages = e.mem.alloc(12);
            e.mem.set_u32(data + 8, stages);
            e.mem.set_u8(data + 4, 3);
            for (i, pct) in [(0, 75), (1, 50), (2, 25)] {
                let stage = e.mem.alloc(8);
                e.mem.set_u32(stages + 4 * i, stage);
                e.mem.set_u8(stage + 1, pct);
                e.mem.set_u32(stage + 4, 0xa0 + i);
            }
            vec![if c.word(0) == 0 { 0 } else { reference }, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn item_extra_owner_rank_global_and_condition() {
    Diff::new(entry!(
        0x0040_ea20,
        shared_queries::apply_item_extra(u32, u32, u32)
    ))
    .family(&FORMS)
    .family(&engine_typed::dispatch::DISPATCH)
    .goes_by_address(&[0x0041_9700, 0x0041_97d0, 0x0041_98a0, 0x0041_9970])
    .control_words(&[0x027f, 0x007f])
    .inputs(&[
        Input::Of(&[0, 8, 0x2a, 0x12]),
        Input::Of(&[0, 3, u32::MAX]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
    ])
    .max_cases(84)
    .setup(|e, c| {
        e.map(0x0101_2000, 0x1000);
        e.map(0x0101_4000, 0x1000);
        e.mem.set_f32(0x0101_41cc, 0.125);
        let extra = e.mem.alloc(12);
        let owner = e.mem.alloc(8);
        e.mem.set_u8(owner + 4, c.word(0) as u8);
        if c.word(0) != 0 {
            e.mem.set_u32(extra, owner);
        }
        e.mem.set_u32(extra + 4, c.word(1));
        let case = c.word(2);
        let multiplier = match case {
            3 => 1.0,
            4 => 0.875,
            5 => f32::NAN,
            6 => 0.9375,
            _ => 0.375,
        };
        e.mem.set_f32(extra + 8, multiplier);
        let list = e.mem.alloc(16);
        let form = e.mem.alloc(8);
        let table = e.mem.alloc(20);
        e.mem.set_u32(form, table);
        e.mem.set_u32(table + 16, 0x00fe_9714);
        e.mem
            .set_u32(form + 4, if case == 2 { 0 } else { 0x80000007 });
        e.register(0x00fe_9714, |e, a| e.mem.u32(a[0] + 4).into_ret());
        for (method, offset) in [
            (0x0041_9700, 0),
            (0x0041_97d0, 4),
            (0x0041_98a0, 8),
            (0x0041_9970, 12),
        ] {
            e.register_double(method, move |e, a| {
                e.mem.set_u32(a[0] + offset, a[1]);
                Ret::default()
            });
        }
        vec![
            extra,
            if case == 0 { 0 } else { list },
            if case == 1 { 0 } else { form },
        ]
    })
    .run()
    .assert_same();
}
