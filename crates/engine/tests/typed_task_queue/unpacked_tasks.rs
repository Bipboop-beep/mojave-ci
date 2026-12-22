//! The unpacker of queued tasks: every tag with what it hands on, and the branches inside the tags
//! that have some.
use super::answers::*;
use engine_core::extend::jip_patches;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::task_queue::{unpack, TASK_QUEUE};

/// A signalling NaN: loading one and storing it quiets it.
const SIGNALLING: u32 = 0x7f81_2345;

/// All it calls but the two field getters.
const CALLEES: &[u32] = &[
    0x0040_1030,
    0x0040_1970,
    0x0040_8d60,
    0x0043_d410,
    0x0045_0b80,
    0x0045_3900,
    0x0045_43c0,
    0x0045_7070,
    0x0045_8b20,
    0x0047_aec0,
    0x0048_39c0,
    0x004a_b0c0,
    0x004b_9ba0,
    0x004e_5c80,
    0x004e_5df0,
    0x004e_8510,
    0x0052_3150,
    0x0054_a070,
    0x0055_2390,
    0x0055_26f0,
    0x0055_2790,
    0x0056_20e0,
    0x0056_f930,
    0x0057_1760,
    0x0057_1b50,
    0x005b_5e40,
    0x005c_0740,
    0x005c_0b10,
    0x005c_1c10,
    0x005c_cb20,
    0x005d_10f0,
    0x005d_3c20,
    0x005d_4c20,
    0x005d_9bc0,
    0x0062_eb50,
    0x006b_7f20,
    0x006c_0720,
    0x006c_0dc0,
    0x006c_0f10,
    0x0070_ec90,
    0x0080_fb00,
    0x0081_b8e0,
    0x0084_54f0,
    0x0087_ce50,
    0x0087_ce70,
    0x0087_ce80,
    0x0087_cea0,
    0x0087_cee0,
    0x0087_cf10,
    0x0087_d030,
    0x0087_d1b0,
    0x0087_d230,
    0x0088_7d00,
    0x0088_e8d0,
    0x0088_fb00,
    0x0089_2460,
    0x0089_9200,
    0x0089_a760,
    0x0089_d900,
    0x008a_1a70,
    0x008a_5f20,
    0x008a_7d50,
    0x008b_51b0,
    0x008b_52a0,
    0x008d_3fa0,
    0x008d_6f30,
    0x008f_e9e0,
    0x0093_06d0,
    0x0093_1850,
    0x0096_11e0,
    0x00a5_9c60,
    0x00a5_a040,
    0x00b5_53d0,
    0x00b5_b1c0,
    0x00c4_4c90,
    0x00c6_9ee0,
    0x00c6_9fc0,
    0x00c6_a270,
    0x00c6_a350,
    0x00c6_e030,
];

/// The objects' slots the unpacker calls, but +0x420, which answers in ST0.
const SLOTS: &[u32] = &[
    0, 0xd0, 0xdc, 0xe8, 0xf0, 0x100, 0x144, 0x148, 0x160, 0x1c0, 0x1c4, 0x1cc, 0x1f4, 0x1fc,
    0x220, 0x2a8, 0x304, 0x338, 0x418,
];

fn unpacker() -> Diff {
    Diff::new(entry!(
        0x0087_b990,
        unpack::task_queue_interface_task_unpack_func(Ptr)
    ))
    .family_with_doubles(&TASK_QUEUE)
    .family(&leaf::LEAVES)
    .goes_by_address(CALLEES)
    .control_words(ROUNDING_BY_THREAD)
}

/// An object of the `kind`: every slot answers `answer`, the process at +0x68 is another one.
fn object(e: &mut Engine, kind: u32, answer: u32) -> u32 {
    let object = block(e, 0x100, &[]);
    let slots: Vec<(u32, u32)> = SLOTS.iter().map(|&slot| (slot, answer)).collect();
    vtable(e, object, kind, &slots);
    let table = e.mem.u32(object);
    e.mem.set_u32(table + 0x420, slot_address(kind, 0x420));
    object
}

/// The globals and the stand-ins, which answer `answer` (a pointer or 0).
fn world(e: &mut Engine, answer: u32) {
    for page in [0x0101_2000_u32, 0x011d_e000, 0x011d_f000, 0x0120_2000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_u32(0x011d_ea3c, 0x0301_ea3c);
    e.mem.set_u32(0x011d_ea10, 0x0301_ea10);
    e.mem.set_u32(0x0120_2df4, 0x0301_2df4);
    stand_ins(e, CALLEES, answer);
    // What only a read through the pointer shows.
    keeps(e, 0x0040_8d60, &[], 0x011d_f1bc);
    keeps(e, 0x00b5_53d0, &[(1, 3)], 0);
    keeps(e, 0x00a5_9c60, &[(1, 3)], 0);
    writes(
        e,
        0x0043_d410,
        0,
        &[0x3f12_3456, 0x0301_d410, 0x0301_d411],
        0,
    );
    floats_in_turn(e, 0x0087_ce50, &[0.0]);
    // A map with one entry.
    writes(e, 0x006b_7f20, 1, &[0], 0);
    let process = object(e, 2, 0);
    for slot in [0x148_u32, 0x160, 0x418] {
        stand_ins(e, &[slot_address(2, slot)], answer);
    }
    e.mem.set_u32(0x011d_f000, process);
}

/// Every tag, those with no case among them, with an object or (where the tag asks) none, and
/// the callees that find something or nothing.
#[test]
fn every_tag() {
    unpacker()
        .inputs(&[
            Input::Of(&[
                0,
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                9,
                10,
                11,
                12,
                13,
                14,
                15,
                16,
                17,
                18,
                19,
                20,
                21,
                22,
                23,
                24,
                25,
                26,
                27,
                28,
                29,
                30,
                32,
                33,
                34,
                35,
                36,
                37,
                38,
                39,
                40,
                41,
                42,
                43,
                44,
                45,
                46,
                47,
                48,
                49,
                50,
                0xffff_ffff,
            ]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x3f9d_70a5, SIGNALLING]),
        ])
        .max_cases(1024)
        .setup(|e, case: &Case| {
            let tag = case.word(0);
            let found = object(e, 3, 0x0000_0001);
            world(e, case.word(2) * found);
            let process = e.mem.u32(0x011d_f000);
            let takes_none = matches!(
                tag,
                16 | 17 | 18 | 19 | 20 | 29 | 30 | 33 | 34 | 35 | 38 | 39 | 40 | 46
            );
            let this = if takes_none && case.word(1) == 0 {
                0
            } else {
                let this = object(e, 1, case.word(2));
                e.mem.set_u32(this + 0x68, case.word(1) * process);
                this
            };
            let value = case.word(3);
            let data = block(e, 0x20, &[case.word(1) * found, 0x0301_0004, 0x0301_0008]);
            e.mem.set_u32(data + 0x14, value);
            let words = match tag {
                0 => [value, 0x0301_0008, 0x0301_000c, 0x0301_0010, 0x0301_0014],
                2 | 16 | 33 | 36 | 37 => [
                    if matches!(tag, 36 | 37) { value } else { this },
                    0xc0a1_2345,
                    value,
                    0x4212_3457,
                    0x3f12_3459,
                ],
                7 => [this, found, 0x0301_0a01, 0x0301_0b00 | case.word(1), 0],
                11 | 17 => [this, data, 0, 0, 0],
                12 | 13 => [this, value, 0x0301_0a01, 0, 0],
                14 => {
                    let amount = block(e, 4, &[value]);
                    [this, amount, case.word(1) * data, 0, 0]
                }
                25 | 26 => [this, 0x0301_0008, value, 0, 0],
                _ => [this, 0x0301_0a08, 0x0301_0b0c, 0x0301_0c10, 0x0301_0d14],
            };
            let task = block(e, 0x20, &[tag]);
            for (k, word) in words.into_iter().enumerate() {
                e.mem.set_u32(task + 4 + 4 * k as u32, word);
            }
            vec![task]
        })
        .run()
        .assert_same();
}

/// Tag 4: the actors and the nodes in the queue's arrays, and the switch before the node updates.
#[test]
fn physics_results_applied() {
    unpacker()
        .inputs(&[
            Input::Of(&[0, 1, 7]),
            Input::Of(&[0, 1, 5]),
            Input::Of(&[0, 1, 0x100]),
        ])
        .setup(|e, case| {
            world(e, 0);
            e.mem.set_u32(0x011d_f244 + 8, case.word(0));
            e.mem.set_u32(0x011d_f1c4 + 8, case.word(1));
            e.mem.set_u32(0x011d_f1bc, case.word(2));
            // The array it makes, filled by the next call; the work split reads the descriptor.
            writes(e, 0x0087_d1b0, 0, &[0x0301_d1b0, 0, 0, 0, 0], 0);
            let filled = case.word(1) + 2;
            e.register_double(0x0087_d030, move |e, a| {
                e.mem.set_u32(a[0] + 8, filled);
                ret(0)
            });
            e.register_double(0x0087_cf10, |e, a| {
                for k in 0..3 {
                    e.mem.set_u32(a[0] + 4 * k, a[k as usize + 1] ^ 0x5a);
                }
                ret(a[0])
            });
            keeps(e, 0x00c4_4c90, &[(1, 1)], 0);
            vec![block(e, 0x20, &[4])]
        })
        .run()
        .assert_same();
}

/// Tag 5: geometry whose bound was zero and is not any more tells the cell.
#[test]
fn geometries_updated() {
    unpacker()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            world(e, 0x0301_0abc);
            let bounds: [f64; 2] = [
                [0.0, 0.0],
                [0.0, 0.0371],
                [0.0371, 3.1],
                [-0.0, 3.1],
                [f64::NAN, 3.1],
                [0.0, f64::NAN],
            ][case.word(0) as usize];
            floats_in_turn(e, 0x0087_ce50, &bounds);
            vec![block(e, 0x20, &[5, 0x0301_0004])]
        })
        .run()
        .assert_same();
}

/// Tags 12 and 13: the actor is looked for in the map, and gets its alpha one way or the other.
#[test]
fn actor_found_in_the_map() {
    unpacker()
        .inputs(&[
            Input::Of(&[12, 13]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0, 1, 0x100]),
            Input::F32,
        ])
        .setup(|e, case| {
            world(e, 0x0301_0abc);
            let this = object(e, 1, 0);
            stand_ins(e, &[slot_address(1, 0x220)], case.word(2));
            stand_ins(e, &[slot_address(1, 0x100)], case.word(3));
            // Empty map; found first, in the middle, at the end; not found.
            let position = case.word(1);
            stand_ins(e, &[0x004b_9ba0], u32::from(position != 0) * 0x0301_9ba0);
            let mut step = 0;
            e.register_double(0x006b_7f20, move |e, a| {
                step += 1;
                e.mem
                    .set_u32(a[1], if step == 3 { 0 } else { 0x0301_9ba0 + step });
                let here = if step == position {
                    this
                } else {
                    0x0301_0000 + step
                };
                e.mem.set_u32(a[2], here);
                e.mem.set_u32(a[3], 0x0302_0000 + step);
                ret(0)
            });
            let value = case.f32(4).to_bits();
            vec![block(e, 0x20, &[case.word(0), this, value, 0x0301_0c01])]
        })
        .run()
        .assert_same();
}

/// Tag 22: the weapon goes when the process holds that one, and the process may go with it.
#[test]
fn weapon_removed() {
    unpacker()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            world(e, 0);
            let this = object(e, 1, 0);
            let process = object(e, 2, 0);
            let step = case.word(0);
            e.mem.set_u32(this + 0x68, u32::from(step > 0) * process);
            let held = block(
                e,
                0x10,
                &[0, 0, if step > 2 { 0x0301_0777 } else { 0x0301_0778 }],
            );
            stand_ins(e, &[slot_address(2, 0x148)], u32::from(step > 1) * held);
            if step == 4 {
                e.register_double(0x0057_1b50, move |e, _| {
                    e.mem.set_u32(this + 0x68, 0);
                    ret(0)
                });
            }
            vec![block(e, 0x20, &[22, this, 0x0301_0777])]
        })
        .run()
        .assert_same();
}

/// Tag 31: the script commands put off, by opcode; moves of an actor in high process fade.
#[test]
fn script_commands_put_off() {
    unpacker()
        .inputs(&[
            Input::Of(&[
                0x1007, 0x1009, 0x113c, 0x1156, 0x116c, 0x109e, 0x124f, 0x11df, 0x1008, 0,
            ]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0x4212_3457, SIGNALLING]),
        ])
        .setup(|e, case| {
            world(e, 0);
            let state = case.word(1);
            let this = object(e, 1, 0);
            let target = 0x0301_7a67;
            in_turn(e, 0x0048_39c0, &[u32::from(state != 0) * this, target]);
            let process = e.mem.u32(0x011d_f000);
            stand_ins(
                e,
                &[slot_address(1, 0x100)],
                [1, 0x100][usize::from(state == 2)],
            );
            if state == 3 {
                e.mem.set_u32(0x011d_ea3c, this);
            }
            e.mem.set_u32(this + 0x68, u32::from(state != 4) * process);
            stand_ins(e, &[0x0093_1850], u32::from(state == 5));
            let alpha = match state {
                6 => 0.0,
                7 => f64::NAN,
                _ => 0.317,
            };
            floats_in_turn(e, slot_address(1, 0x420), &[alpha]);
            let value = case.word(2);
            let words = match case.word(0) {
                0x1007 | 0x1009 => [0x0301_0b59, value, 0, 0],
                0x113c | 0x1156 | 0x116c => [value, 0, 0, 0],
                _ => [0x0301_0b59, value, 0xc112_3457, 0x4312_3459],
            };
            let mut task = vec![31, case.word(0), 0x0301_0a08];
            task.extend(words);
            vec![block(e, 0x20, &task)]
        })
        .run()
        .assert_same();
}

/// Tag 43 is nothing in the game, and JIP LN NVSE's queued command call while that is installed.
#[test]
fn queued_command_call() {
    unpacker()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e, 0);
            if case.word(0) != 0 {
                e.set_jip_patches(jip_patches::INSTALLED);
            }
            e.on_site_for_test(0x0087_ce34, |e, a| {
                e.mem.set_u32(a[0] + 0x1c, 0x0301_ce34);
                None
            });
            vec![block(e, 0x20, &[43, 0x0301_0004])]
        })
        .run()
        .assert_same();
}
