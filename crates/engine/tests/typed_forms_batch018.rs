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
        .goes_by_address(&[0x005a_e380])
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
    .ignore_calls(&[0x0040_eb10])
    .run()
    .assert_same();
}

use engine_typed::forms::package_location;

#[test]
fn location_copy_preserves_unrelated_fields_and_honors_cleared_sources() {
    Diff::new(entry!(
        0x0067_f4d0,
        package_location::copy_location(Ptr, Ptr, bool)
    ))
    .family(&FORMS)
    .family(&engine_typed::ai_queries::AI_QUERIES)
    .translation_calls_plainly(&[0x0067_f390])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 0xff]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .max_cases(80)
    .setup(|e, c| {
        let dst = e.mem.alloc(12);
        let src = e.mem.alloc(12);
        e.mem
            .set_u8(dst, if c.word(1) == 1 { c.word(0) as u8 } else { 4 });
        e.mem.set_u32(dst + 4, 0x44444444);
        e.mem.set_u32(dst + 8, 0x55555555);
        e.mem.set_u8(src, c.word(0) as u8);
        e.mem.set_u32(src + 4, 0xff800001);
        e.mem.set_u32(src + 8, 0x1990);
        vec![
            dst,
            match c.word(1) {
                2 => dst,
                3 => 0,
                _ => src,
            },
            c.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn location_selects_stored_actor_acquired_or_linked_reference() {
    Diff::new(entry!(0x0067_f2a0,package_location::resolve_reference(Ptr, Ptr)->Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .translation_calls_plainly(&[0x0067_f390])
        .goes_by_address(&[0x0056_9b80])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 0xff]),
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(27)
        .setup(|e, c| {
            let loc = e.mem.alloc(12);
            let actor = e.mem.alloc(0x70);
            let process = e.mem.alloc(8);
            let vt = e.mem.alloc(0x518);
            e.mem.set_u32(actor + 0x68, process);
            e.mem.set_u32(process, vt);
            e.mem.set_u32(vt + 0x514, 0x00fe_9718);
            e.mem.set_u8(loc, c.word(0) as u8);
            if c.word(1) == 1 {
                e.mem.set_u32(loc + 8, 0x2000);
                e.mem.set_u32(process + 4, 0x3000);
                e.mem.set_u32(actor + 4, 0x4000);
            }
            e.register(0x00fe_9718, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(0x0056_9b80, |e, a| {
                let value = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, value + 1);
                value.into_ret()
            });
            vec![
                loc,
                if c.word(1) == 2 && !matches!(c.word(0), 4 | 5) {
                    0
                } else {
                    actor
                },
            ]
        })
        .run()
        .assert_same();
}

#[path = "typed_forms/entry_point.rs"]
mod entry_point;

fn repair_override(e: &mut Engine, args: &[u32]) -> Option<u32> {
    e.mem.set_u32(args[0] + 0x184, args[1]);
    match e.mem.u32(args[0] + 0x180) {
        2 => None,
        3 => Some(0),
        _ => Some(args[1]),
    }
}

#[test]
fn repair_lists_perk_and_unique_item_hook() {
    use engine_core::extend::{Hook, Owner, SiteSlot};

    Diff::new(entry!(0x0047_bb50,shared_queries::repair_compatible(u32, u32)->bool))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::scripts::SCRIPTS)
        .local_at(0x005e_58f0, 2, 4)
        .inputs(&[
            Input::Of(&[0x18, 0x28]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        ])
        .max_cases(120)
        .setup(|e, c| {
            let kind = c.word(0);
            let hook = c.word(1);
            let case = c.word(2);
            e.map(0x0101_2000, 0x1000);
            e.map(0x011d_e000, 0x1000);
            let candidate = e.mem.alloc(0x190);
            let other = e.mem.alloc(0x190);
            e.mem
                .set_u8(candidate + 4, if case == 5 { 0x19 } else { kind as u8 });
            e.mem
                .set_u8(other + 4, if case == 11 { 0x12 } else { kind as u8 });
            let table = e.mem.alloc(0x98);
            e.mem.set_u32(candidate, table);
            e.mem.set_u32(table + 0x94, 0x00fe_9120);
            e.register_double(0x00fe_9120, move |_, _| (case == 6).into_ret());
            if case == 2 {
                let list = e.mem.alloc(0x20);
                e.mem
                    .set_u32(other + if kind == 0x18 { 0x160 } else { 0xc0 }, list);
                e.mem.set_u32(list + 0x18, candidate);
            }
            if case == 7 {
                e.mem.set_u8(candidate + 0x78, 0x40);
                e.mem.set_u8(candidate + 0x100, 0x80);
            }
            if case == 8 {
                e.mem.set_u8(candidate + 0x78, 0x80);
                e.mem.set_u32(candidate + 0x15c, 1);
            }
            if case == 9 {
                e.mem.set_u32(candidate + 0x158, 1);
                e.mem.set_u8(candidate + 0xf4, 1);
            }
            let player = entry_point::actor(e, 0x30, None, true, |e, a| {
                let output = e.mem.u32(a[3]);
                e.mem.set_u32(output, e.mem.u32(0x011d_ea40));
                Ret::default()
            });
            e.mem.set_u32(0x011d_ea3c, player);
            e.mem.set_f32(
                0x011d_ea40,
                match case {
                    3 => 0.0,
                    4 => f32::NAN,
                    _ => 1.0,
                },
            );
            e.mem.set_u32(candidate + 0x180, hook);
            if hook != 0 {
                e.add_hook_user(Hook::CheckUniqueItem, true);
            }
            if hook != 1 {
                e.on_site(SiteSlot::new(Owner::Jip, 0x0047_bbec), repair_override);
            }
            vec![
                match case {
                    0 => 0,
                    1 => other,
                    _ => candidate,
                },
                other,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn bucket_clear_unlinks_before_callbacks_and_reloads_the_array() {
    Diff::new(entry!(0x0043_8af0, shared_queries::clear_buckets(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 4]), Input::Flag])
        .max_cases(18)
        .setup(|e, c| {
            let table = e.mem.alloc(24);
            let vt = e.mem.alloc(0x1c);
            e.mem.set_u32(table, vt);
            e.mem.set_u32(vt + 0x10, 0x00fe_9740);
            e.mem.set_u32(vt + 0x18, 0x00fe_9744);
            let buckets = e.mem.alloc(12);
            let replacement = e.mem.alloc(12);
            e.mem.set_u32(table + 4, c.word(0));
            e.mem.set_u32(table + 8, buckets);
            e.mem.set_u32(table + 12, c.word(1));
            if c.word(2) != 0 {
                e.mem.set_u32(table + 16, replacement);
            }
            for i in 0..c.word(1) {
                let slot = buckets + 4 * (i % 2) * 2;
                let node = e.mem.alloc(16);
                e.mem.set_u32(node, e.mem.u32(slot));
                e.mem.set_u32(node + 4, slot - buckets);
                e.mem.set_u32(slot, node);
            }
            e.register(0x00fe_9740, |e, a| {
                let head = e.mem.u32(a[0] + 8) + e.mem.u32(a[1] + 4);
                assert_eq!(e.mem.u32(head), e.mem.u32(a[1]));
                e.mem.set_u32(a[1] + 8, 1);
                Ret::default()
            });
            e.register(0x00fe_9744, |e, a| {
                assert_eq!(e.mem.u32(a[1] + 8), 1);
                e.mem.set_u32(a[1] + 8, 2);
                let new = e.mem.u32(a[0] + 16);
                if new != 0 {
                    let old = e.mem.u32(a[0] + 8);
                    for i in [0, 4, 8] {
                        e.mem.set_u32(new + i, e.mem.u32(old + i));
                        e.mem.set_u32(old + i, 0);
                    }
                    e.mem.set_u32(a[0] + 8, new);
                    e.mem.set_u32(a[0] + 16, 0);
                }
                Ret::default()
            });
            vec![table]
        })
        .run()
        .assert_same();
}
