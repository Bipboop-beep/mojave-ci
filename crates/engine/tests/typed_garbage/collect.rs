//! Queueing an object of each kind, the piece of work done each frame, and the clearing of
//! everything. The guard, the arrays' own helpers and the moves between twins run for real; what
//! destroys an object is a stand-in that, as the game's destructors do, takes a reference out of
//! its array.
use super::answers::*;
use super::{world, ACTIVE_KINDS};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::garbage::{collect, GARBAGE};

const TLS_THREAD_FLAG: u32 = 0x298;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const FLAGGED_OBJECT: u32 = 0x011d_df38;
const CLEARING_ALL: u32 = 0x011d_e958;

/// The `NiTArray`s: anims, bipeds, 3D objects and references, then the effects; flag-set first.
const ANIMS: u32 = 0x011d_e808;
const BIPEDS: [u32; 2] = [0x011d_e910, 0x011d_e838];
const OBJECTS_3D: [u32; 2] = [0x011d_e888, 0x011d_e848];
const REFERENCES: [u32; 2] = [0x011d_e874, 0x011d_e8bc];
const EFFECTS: [u32; 2] = [0x011d_e828, 0x011d_e858];
/// The `BSSimpleArray`s of navmeshes.
const NAVMESHES: [u32; 2] = [0x011d_e924, 0x011d_e898];

/// Every callee outside the family.
const CALLEES: &[u32] = &[
    0x0040_1030,
    0x0040_1970,
    0x0040_f6e0,
    0x0040_fba0,
    0x0040_fbf0,
    0x0041_8d20,
    0x0042_0ba0,
    0x0042_ce10,
    0x0044_5430,
    0x0044_5570,
    0x0044_6ef0,
    0x0045_2530,
    0x0045_8b50,
    0x0045_cec0,
    0x0048_39c0,
    0x0048_3c70,
    0x0048_fef0,
    0x0048_ff50,
    0x0049_6940,
    0x004a_ae50,
    0x004a_af10,
    0x004a_fc50,
    0x0052_aa80,
    0x0054_9580,
    0x0055_85e0,
    0x0055_9a40,
    0x0056_4d80,
    0x0056_fcb0,
    0x0057_5d70,
    0x0058_6170,
    0x005d_e0a0,
    0x005e_03d0,
    0x0063_3c90,
    0x0065_8930,
    0x006a_7ad0,
    0x006b_f8f0,
    0x006e_5cc0,
    0x006f_cf30,
    0x0078_d1f0,
    0x0078_d200,
    0x007c_b2e0,
    0x0084_54f0,
    0x0086_93c0,
    0x0086_93f0,
    0x0087_8360,
    0x009e_98d0,
    0x00a5_c480,
    0x00a5_c570,
];

/// The garbage collector's family and the callees that go by address.
trait GarbageDiff {
    fn garbage(self) -> Diff;
}

impl GarbageDiff for Diff {
    fn garbage(self) -> Diff {
        self.family(&GARBAGE)
            .family(&leaf::LEAVES)
            .goes_by_address(CALLEES)
    }
}

/// The world with an empty array of every kind, the thread flag as given, and the model loader's
/// lock free or taken.
fn collector(e: &mut Engine, thread_flag: u32, lock_free: bool) {
    world(e);
    for array in [ANIMS]
        .into_iter()
        .chain(BIPEDS)
        .chain(OBJECTS_3D)
        .chain(REFERENCES)
        .chain(EFFECTS)
    {
        queued(e, array, &[]);
    }
    for array in NAVMESHES {
        queued_navmeshes(e, array, &[]);
    }
    let tls = e.tls();
    e.mem.set_u8(tls + TLS_THREAD_FLAG, thread_flag as u8);
    let loader = block(e, 0x40, &[0x0301_a0a0]);
    e.mem.set_u32(MODEL_LOADER, loader);
    // The try-lock behind 00868250, and ClearAll's own.
    stand_ins(e, &[0x0078_d200], 0xface_0000 | u32::from(lock_free));
    // Appends to an array: the next free slot.
    for append in [0x0086_93c0, 0x0086_93f0, 0x004a_fc50] {
        e.register_double(append, |e, a| {
            let count = e.mem.u16(a[0] + 0xa);
            let slot = e.mem.u32(a[0] + 4) + 4 * u32::from(count);
            let value = e.mem.u32(a[1]);
            e.mem.set_u32(slot, value);
            e.mem.set_u16(a[0] + 0xa, count + 1);
            ret(u32::from(count))
        });
    }
    e.register_double(0x007c_b2e0, |e, a| {
        let count = e.mem.u32(a[0] + 8);
        let value = e.mem.u32(a[1]);
        let buffer = e.mem.u32(a[0] + 4);
        e.mem.set_u32(buffer + 4 * count, value);
        e.mem.set_u32(a[0] + 8, count + 1);
        ret(0)
    });
    // A held pointer set, copied and let go.
    for init in [0x0063_3c90, 0x006e_5cc0] {
        e.register_double(init, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
    }
    e.register_double(0x0055_9a40, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret(a[0])
    });
    e.register_double(0x0045_cec0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register_double(0x0052_aa80, |e, a| {
        ret(0xface_0000 | u32::from(e.mem.u32(a[0]) != a[1]))
    });
    e.register_double(0x0065_8930, |e, a| ret(u32::from(e.mem.u16(a[0] + 0xa))));
    e.register_double(0x006a_7ad0, |e, a| ret(e.mem.u32(a[0] + 4) + 4 * a[1]));
    // An array's last element taken out (009e98d0), and the first one (006bf8f0).
    e.register_double(0x009e_98d0, |e, a| {
        e.mem.set_u16(a[0] + 0xa, a[1] as u16);
        ret(0)
    });
    e.register_double(0x006b_f8f0, |e, a| {
        remove_first(e, a[0], 8);
        ret(0)
    });
    e.register_double(0x0084_54f0, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        ret(0)
    });
}

/// Takes element 0 out of the array at `array`, whose count (a word, or a half) is at `count_at`.
fn remove_first(e: &mut Engine, array: u32, count_at: u32) {
    let count = u32::from(e.mem.u16(array + count_at));
    let buffer = e.mem.u32(array + 4);
    for k in 1..count {
        let value = e.mem.u32(buffer + 4 * k);
        e.mem.set_u32(buffer + 4 * (k - 1), value);
    }
    e.mem.set_u16(array + count_at, count as u16 - 1);
}

/// An `NiTArray` holding `values`, with room for as many again.
fn queued(e: &mut Engine, array: u32, values: &[u32]) {
    let buffer = e.mem.alloc(0x200);
    for (k, value) in values.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * k as u32, *value);
    }
    e.mem.set_u32(array + 4, buffer);
    e.mem.set_u16(array + 8, 0x80);
    e.mem.set_u16(array + 0xa, values.len() as u16);
    e.mem.set_u16(array + 0xc, values.len() as u16);
    e.mem.set_u16(array + 0xe, 1);
}

fn queued_navmeshes(e: &mut Engine, array: u32, values: &[u32]) {
    let buffer = e.mem.alloc(0x200);
    for (k, value) in values.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * k as u32, *value);
    }
    e.mem.set_u32(array + 4, buffer);
    e.mem.set_u32(array + 8, values.len() as u32);
    e.mem.set_u32(array + 0xc, 0x80);
}

/// `count` references, whose destructor takes the first one out of the flag-set array.
fn references(e: &mut Engine, count: u32, answers_100: u32) -> Vec<u32> {
    let made: Vec<u32> = (0..count)
        .map(|_| {
            let reference = block(e, 0x40, &[]);
            vtable(e, reference, 1, &[(0x10, 0), (0x100, answers_100)]);
            reference
        })
        .collect();
    e.register_double(slot_address(1, 0x10), |e, _| {
        remove_first(e, REFERENCES[0], 0xa);
        ret(0)
    });
    made
}

/// 3D objects and other things that are only passed on.
fn things(e: &mut Engine, count: u32) -> Vec<u32> {
    (0..count)
        .map(|k| block(e, 0x100, &[0x0301_0000 + k]))
        .collect()
}

/// The thread flag, the lock, the object whose flag allows a destruction on the spot, that flag,
/// and the kinds being added already.
const ADD: [Input; 5] = [
    Input::Flag,
    Input::Flag,
    Input::Flag,
    Input::Flag,
    Input::Of(&[0, 0x3f]),
];

fn add_world(e: &mut Engine, c: &engine_core::typed::diff::Case) {
    collector(e, c.word(0), c.word(1) != 0);
    e.mem.set_u32(FLAGGED_OBJECT, c.word(2) * 0x0301_f1a6);
    stand_ins(e, &[0x0042_ce10], 0xface_0000 | c.word(3));
    e.mem.set_u32(ACTIVE_KINDS, c.word(4));
}

/// The reference found under its own id or not, null, and each optional step of its removal.
#[test]
fn a_reference_leaves_the_world_and_is_queued_or_destroyed() {
    let mut inputs = ADD.to_vec();
    inputs.push(Input::Of(&[0, 1, 2]));
    inputs.push(Input::Of(&[7, 0, 1, 2, 3, 4, 5, 6, 0xf]));
    Diff::new(entry!(0x0086_7f90, collect::garbage_collector_add(Ptr)))
        .garbage()
        .inputs(&inputs)
        .max_cases(400)
        .expect_stops(|c| c.word(5) == 2)
        .setup(|e, c| {
            add_world(e, c);
            let steps = c.word(6);
            let reference = block(e, 0x40, &[]);
            e.mem.set_u32(reference + 0xc, 0x0301_0c0c);
            e.mem.set_u32(reference + 0x20, 0x0301_2020);
            vtable(
                e,
                reference,
                2,
                &[
                    (0x10, 0),
                    (0xc4, 0),
                    (0x100, 0xface_0000 | (steps & 1)),
                    (0x434, 0),
                    (0x224, 0xface_0000 | (steps >> 1 & 1)),
                    (0x228, 0),
                ],
            );
            stand_ins(e, &[0x0054_9580], 0xface_0000 | (steps >> 2 & 1));
            stand_ins(
                e,
                &[0x0057_5d70],
                if steps == 0xf { 0 } else { 0x0301_5d70 },
            );
            in_turn(
                e,
                0x0058_6170,
                if steps == 6 {
                    &[0]
                } else {
                    &[0x0301_6170, 0x0301_6171]
                },
            );
            let found = [reference, 0x0301_9999, 0x0301_9999][c.word(5) as usize];
            stand_ins(e, &[0x0048_39c0], found);
            // A null reference reads its id at address 0xc, which stops.
            vec![if c.word(5) == 2 { 0 } else { reference }]
        })
        .run()
        .assert_same();
}

#[test]
fn an_animation_is_shut_down_and_queued_or_destroyed() {
    let mut inputs = ADD.to_vec();
    inputs.push(Input::Flag);
    inputs.push(Input::Of(&[0, 1, 2, 3]));
    Diff::new(entry!(0x0086_8330, collect::garbage_collector_add_ov2(Ptr)))
        .garbage()
        .inputs(&inputs)
        .setup(|e, c| {
            add_world(e, c);
            stand_ins(e, &[0x0049_6940], c.word(5) * 0x0301_6940);
            let kind = c.word(6);
            stand_ins(e, &[0x0055_85e0], if kind == 0 { 0 } else { 0x0301_85e0 });
            in_turn(
                e,
                0x00a5_c570,
                [&[0, 0], &[0x0301_c570, 0], &[0, 0x0301_c571], &[1, 2]][kind as usize],
            );
            vec![0x0301_8330]
        })
        .run()
        .assert_same();
}

/// An effect, a biped (null too), a 3D object (null too) and a navmesh.
#[test]
fn the_other_kinds_are_queued_or_destroyed() {
    Diff::new(entry!(0x0086_8490, collect::garbage_collector_add_ov3(Ptr)))
        .garbage()
        .inputs(&ADD)
        .setup(|e, c| {
            add_world(e, c);
            vec![0x0301_8490]
        })
        .run()
        .assert_same();
    let mut inputs = ADD.to_vec();
    inputs.push(Input::Flag);
    Diff::new(entry!(0x0086_8560, collect::garbage_collector_add_ov4(Ptr)))
        .garbage()
        .inputs(&inputs)
        .setup(|e, c| {
            add_world(e, c);
            vec![c.word(5) * things(e, 1)[0]]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_8660, collect::garbage_collector_add_ov5(Ptr)))
        .garbage()
        .inputs(&inputs)
        .setup(|e, c| {
            add_world(e, c);
            vec![c.word(5) * things(e, 1)[0]]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_8790, collect::garbage_collector_add_ov6(Ptr)))
        .garbage()
        .inputs(&ADD)
        .setup(|e, c| {
            add_world(e, c);
            stand_ins(e, &[0x0045_8b50], 0x0301_8b50);
            vec![block(e, 8, &[0x0301_8790])]
        })
        .run()
        .assert_same();
}

/// Which array holds something: the update takes the first that does. The counts are below, at and
/// above the batch, which doubles on a slow frame.
#[test]
fn a_frame_does_the_first_piece_of_work_that_applies() {
    Diff::new(entry!(0x0086_8850, collect::garbage_collector_update()))
        .garbage()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[3, 1, 13, 25, 41]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .max_cases(400)
        .setup(|e, c| {
            collector(e, 0, c.word(2) != 0);
            stand_ins(e, &[0x0044_6ef0], 0x0301_6ef0);
            stand_ins(e, &[0x0087_8360], 0xface_0000 | c.word(3));
            stand_ins(e, &[0x0056_4d80], 0xface_0000 | u32::from(c.word(4) == 1));
            let count = c.word(1);
            let mut queue = things(e, count);
            // A null among them.
            queue[count as usize / 2] = 0;
            match c.word(0) {
                0 => queued(e, ANIMS, &queue),
                1 => queued(e, BIPEDS[0], &queue),
                2 => queued(e, BIPEDS[1], &queue),
                3 => queued(e, OBJECTS_3D[0], &queue),
                4 => queued(e, OBJECTS_3D[1], &queue),
                5 => {
                    let slot_100 = 0xface_0000 | u32::from(c.word(4) == 2);
                    let queue = references(e, count, slot_100);
                    queued(e, REFERENCES[0], &queue);
                }
                6 => queued(e, REFERENCES[1], &queue),
                7 => queued_navmeshes(e, NAVMESHES[0], &queue),
                8 => queued_navmeshes(e, NAVMESHES[1], &queue),
                _ => {}
            }
            vec![]
        })
        .run()
        .assert_same();
}

/// Everything queued, for each kind being added at the moment, tried or taken, with the thread flag
/// set (the twins move) or clear, and while a clear already runs.
#[test]
fn clearing_everything_skips_the_kinds_being_added() {
    Diff::new(entry!(
        0x0086_8d70,
        collect::garbage_collector_clear_all(u8)
    ))
    .garbage()
    .inputs(&[
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[0, 1, 2, 4, 8, 0x10, 0x20, 0x3f]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1]),
    ])
    .max_cases(400)
    .setup(|e, c| {
        collector(e, c.word(2), c.word(3) != 0);
        e.mem.set_u32(ACTIVE_KINDS, c.word(1));
        e.mem.set_u8(CLEARING_ALL, c.word(5) as u8);
        stand_ins(e, &[0x0078_d1f0], 0xface_0000 | c.word(4));
        let mut queue = things(e, 4);
        queue[1] = 0;
        for array in [ANIMS]
            .into_iter()
            .chain(BIPEDS)
            .chain(OBJECTS_3D)
            .chain(EFFECTS)
            .chain([REFERENCES[1]])
        {
            queued(e, array, &queue);
        }
        let held = references(e, 3, 0);
        queued(e, REFERENCES[0], &held);
        for array in NAVMESHES {
            queued_navmeshes(e, array, &queue);
        }
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn a_whole_array_moves_into_its_twin() {
    Diff::new(entry!(0x0086_9510, collect::fn_00869510(u32, u32)))
        .garbage()
        .inputs(&[Input::Of(&[3, 0, 1])])
        .setup(|e, c| {
            collector(e, 0, true);
            let mut queue = things(e, 4);
            queue[1] = 0;
            queued_navmeshes(e, NAVMESHES[0], &[0x0301_7777]);
            queued_navmeshes(e, NAVMESHES[1], &queue[..c.word(0) as usize]);
            vec![NAVMESHES[1], NAVMESHES[0]]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_9560, collect::fn_00869560(u32, u32)))
        .garbage()
        .inputs(&[Input::Of(&[3, 0, 1])])
        .setup(|e, c| {
            collector(e, 0, true);
            let mut queue = things(e, 4);
            queue[1] = 0;
            queued(e, EFFECTS[0], &[0x0301_7777]);
            queued(e, EFFECTS[1], &queue[..c.word(0) as usize]);
            vec![EFFECTS[1], EFFECTS[0]]
        })
        .run()
        .assert_same();
}
