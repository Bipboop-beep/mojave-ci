//! The path manager's tasks and queued ray casts, a navmesh info filled from its navmesh and the
//! info map read from a plugin, and the debug drawing of a combat group's paths. The callees
//! outside are stand-ins, the arrays grow for real.
use super::answers::*;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::pathing::{
    debug_geometry, manager_tasks, navmesh_info_load, navmesh_info_rebuild, PATHING,
};

const SWEEP: usize = 24;

/// The callees outside the named families; those a case does not answer for run as translations.
const CALLEES: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1080,
    0x0040_1660,
    0x0040_1680,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_8d60,
    0x0040_fba0,
    0x0040_fbf0,
    0x0043_91c0,
    0x0043_9410,
    0x0043_d410,
    0x0044_0460,
    0x0045_34f0,
    0x0045_37b0,
    0x0045_cec0,
    0x0047_2660,
    0x0047_26b0,
    0x0047_26f0,
    0x0047_2890,
    0x0047_d0b0,
    0x0048_3710,
    0x0048_5110,
    0x0048_5d50,
    0x0049_41c0,
    0x0049_ed90,
    0x004b_0680,
    0x004b_6e90,
    0x004b_9ba0,
    0x0050_8050,
    0x0052_4cf0,
    0x0054_4c30,
    0x0054_4c60,
    0x0054_ddd0,
    0x0055_9a40,
    0x0057_5ca0,
    0x0058_7410,
    0x0059_bb30,
    0x005a_8040,
    0x005c_3420,
    0x005d_8550,
    0x005d_c980,
    0x005e_04c0,
    0x005e_04f0,
    0x0060_d4b0,
    0x0063_3c90,
    0x0066_b0d0,
    0x0069_3d50,
    0x0069_aee0,
    0x0069_af10,
    0x007c_b2e0,
    0x0084_4160,
    0x0084_4700,
    0x0084_54f0,
    0x0085_3130,
    0x0087_ac60,
    0x008b_e1b0,
    0x008c_7aa0,
    0x008d_6f30,
    0x0090_3600,
    0x0096_11e0,
    0x0098_5be0,
    0x0099_0890,
    0x0099_0a60,
    0x009a_4320,
    0x00a5_9c60,
    0x00a5_a040,
    0x00a5_ecb0,
    0x00aa_13e0,
    0x00b5_7e30,
    0x00c5_6680,
    0x00c5_8d30,
    0x00c5_8f00,
    0x00c5_a0f0,
];

/// The pathing family and the callees that go by address, under every rounding.
trait CalleesDiff {
    fn with_callees(self) -> Diff;
}

impl CalleesDiff for Diff {
    fn with_callees(self) -> Diff {
        self.family_with_doubles(&PATHING)
            .family_with_doubles(&EXTRA_DATA)
            .family(&leaf::LEAVES)
            .goes_by_address(CALLEES)
            .control_words(ROUNDING_BY_THREAD)
    }
}

/// Stand-ins that answer their first argument: constructors.
fn answer_this(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, a| ret(a[0]));
    }
}

/// Stand-ins that store their second argument, or the word it points to, in the first.
fn stores(e: &mut Engine, address: u32, through: bool) {
    e.register_double(address, move |e, a| {
        let word = if through { e.mem.u32(a[1]) } else { a[1] };
        e.mem.set_u32(a[0], word);
        ret(a[0])
    });
}

/// The word array's own members on a buffer of 16: cleared, added to, one word moved out.
fn word_arrays(e: &mut Engine) {
    e.register_double(0x0084_54f0, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        ret(0)
    });
    e.register_double(0x007c_b2e0, |e, a| {
        let index = e.mem.u32(a[0] + 8);
        assert!(index < 16, "the array is full");
        let word = e.mem.u32(a[1]);
        let buffer = e.mem.u32(a[0] + 4);
        e.mem.set_u32(buffer + 4 * index, word);
        e.mem.set_u32(a[0] + 8, index + 1);
        ret(index)
    });
    e.register_double(0x009a_4320, |e, a| {
        let (buffer, count) = (e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8));
        for k in a[1]..count - 1 {
            let word = e.mem.u32(buffer + 4 * k + 4);
            e.mem.set_u32(buffer + 4 * k, word);
        }
        e.mem.set_u32(a[0] + 8, count - 1);
        ret(0)
    });
}

/// Puts an array of `words` with room for 16 at `at`.
fn word_array(e: &mut Engine, at: u32, words: &[u32]) {
    let buffer = block(e, 0x40, words);
    for (k, word) in [0x0301_0000, buffer, words.len() as u32, 16]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(at + 4 * k as u32, word);
    }
}

/// The path manager and its queue, the scope and the messages.
fn manager_world(e: &mut Engine) {
    let category = block(e, 0x20, &[]);
    let manager = block(e, 0x20, &[category]);
    stand_ins(e, &[0x0047_d0b0], manager);
    stand_ins(e, &[0x0071_7e50], 0x0301_7e50);
    stand_ins(
        e,
        &[
            0x0040_4eb0,
            0x0040_4ee0,
            0x0048_3710,
            0x006e_a330,
            0x006e_b7b0,
            0x006e_b7f0,
            0x0080_0190,
            0x006e_bf90,
            0x0045_cec0,
        ],
        0,
    );
    answer_this(e, &[0x006e_7650]);
    stores(e, 0x0066_b0d0, false);
    stores(e, 0x0063_3c90, false);
    stores(e, 0x006e_bf30, true);
    stores(e, 0x0055_9a40, true);
    // The message constructors answer another place than the one they build at.
    let sent = block(e, 8, &[0x0301_9c00, 7]);
    let queued = block(e, 8, &[0x0301_0680, 9]);
    stand_ins(e, &[0x006e_9c00], sent);
    stand_ins(e, &[0x004b_0680], queued);
}

/// A request on a pathing thread: the manager's lock taken or not, the paths ready or not, solved
/// or not, cancelled meanwhile or not, with the solution's allocation failing too.
#[test]
fn pathing_task_processed() {
    Diff::new(entry!(
        0x006e_9fc0,
        manager_tasks::pathing_task_data_process(Ptr<_>)
    ))
    .with_callees()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 0x80]),
    ])
    .setup(|e, case| {
        manager_world(e);
        stand_ins(e, &[0x006e_b790, 0x006e_b7d0], case.word(0));
        if case.word(0) == 0 {
            stand_ins(e, &[0x006e_b7d0], case.word(1));
        }
        stand_ins(e, &[0x006e_a490], case.word(1));
        stand_ins(e, &[0x006d_0900], case.word(2));
        let solution = block(e, 0x44, &[]);
        let allocated = if case.word(4) == 2 { 0 } else { solution };
        stand_ins(e, &[0x00aa_13e0], allocated);
        let queue = block(e, 0x10, &[]);
        vtable(e, queue, 1, &[(4, 1)]);
        let this = block(e, 0x70, &[]);
        e.mem.set_u8(this + 4, case.word(5) as u8);
        e.mem.set_u32(this + 0x18, 0x0301_0018);
        e.mem.set_u32(this + 0x1c, 0x0301_001c);
        e.mem.set_u32(this + 0x60, queue);
        e.mem.set_u8(this + 0x64, case.word(3) as u8);
        vec![this]
    })
    .run()
    .assert_same();
}

/// A task with three earlier ray casts, and what the locations' comparison answers: `near` bit `k`
/// for the `k`-th call.
fn ray_task(e: &mut Engine, kinds: u32, answer: u32, near: u32) -> [u32; 4] {
    e.map(0x0101_e000, 0x1000);
    e.mem.set_f32(0x0101_e2bc, 0.1137);
    word_arrays(e);
    let near: Vec<u32> = (0..6).map(|k| near >> k & 1).collect();
    in_turn(e, 0x006d_eeb0, &near);
    stand_ins(
        e,
        &[
            0x0040_fba0,
            0x0040_fbf0,
            0x006d_cce0,
            0x006e_a330,
            0x006c_f940,
            0x006c_f8a0,
            0x0060_d4b0,
        ],
        0,
    );
    answer_this(e, &[0x006c_b3a0, 0x006c_b480]);
    e.register_double(0x0040_1000, |e, a| {
        let memory = block(e, a[0], &[]);
        ret(memory)
    });
    let this = block(e, 0x60, &[]);
    let mut requests = Vec::new();
    let mut paths = Vec::new();
    for k in 0..3 {
        requests.push(block(e, 0x68, &[k]));
        paths.push(block(e, 0x18, &[kinds >> (4 * k) & 0xf, answer]));
    }
    word_array(e, this + 0x40, &requests);
    word_array(e, this + 0x50, &paths);
    e.mem.set_u32(this + 0x18, 0x0301_0018);
    let (start, goal) = (floats(e, 0x28), floats(e, 0x28));
    [this, start, goal, 0x0301_0a00]
}

/// Which ray casts are of which kind (a digit each, the first the lowest).
const KINDS: Input = Input::Of(&[0x222, 0x021, 0x210, 0x102, 0x000, 0x111]);

/// A straight ray cast asked again: the first of its kind with both ends near answers, in its state
/// (a state past 2 answers 2); without one a new request and path go in.
#[test]
fn ray_cast_between_locations() {
    Diff::new(entry!(
        0x006e_a510,
        manager_tasks::fn_006ea510(Ptr<_>, Ptr<_>, Ptr<_>, u32) -> i32
    ))
    .with_callees()
    .inputs(&[
        KINDS,
        Input::Of(&[0, 1, 2, 3, 0x8000_0000]),
        Input::Of(&[0, 0b11, 0b110, 0b1101, 0b10_1010]),
    ])
    .setup(|e, case| ray_task(e, case.word(0), case.word(1), case.word(2)).to_vec())
    .run()
    .assert_same();
}

/// The cast over the navmesh or not, found by its goal alone.
#[test]
fn ray_cast_by_goal() {
    Diff::new(entry!(
        0x006e_a780,
        manager_tasks::fn_006ea780(Ptr<_>, Ptr<_>, Ptr<_>, u32, u8) -> i32
    ))
    .with_callees()
    .inputs(&[
        KINDS,
        Input::Of(&[0, 1, 2, 3, 0x8000_0000]),
        Input::Of(&[0, 1, 0b10, 0b100]),
        Input::Of(&[0, 1, 0x80]),
    ])
    .setup(|e, case| {
        let mut words = ray_task(e, case.word(0), case.word(1), case.word(2)).to_vec();
        words.push(case.word(3));
        words
    })
    .run()
    .assert_same();
}

/// A path asked for: a task with both gates open, else solved at once and told to the listener.
#[test]
fn path_built_or_queued() {
    Diff::new(entry!(
        0x006e_b9d0,
        manager_tasks::fn_006eb9d0(Ptr<_>, u32, u32, u8) -> bool
    ))
    .with_callees()
    .inputs(&[
        Input::Of(&[0, 1, 0x80]),
        Input::Of(&[0, 1, 0x80]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        manager_world(e);
        e.map(0x011d_7000, 0x1000);
        e.mem.set_u8(0x011d_77cc + 4, case.word(0) as u8);
        stand_ins(e, &[0x006e_ac70, 0x006d_0900], case.word(2));
        let solution = block(e, 0x44, &[]);
        stand_ins(e, &[0x00aa_13e0], case.word(3) * solution);
        let listener = block(e, 0x10, &[]);
        vtable(e, listener, 1, &[(4, 1)]);
        let this = block(e, 0x10, &[0x0301_0000]);
        vec![this, 0x0301_0004, listener, case.word(1)]
    })
    .run()
    .assert_same();
}

/// Triangle flags: an edge's bit says its link is an edge info, 0x40 which list it goes to.
const TRIANGLES: [u32; 7] = [0x1, 0x3, 0x47, 0x0, 0x46, 0x5, 0x40];
const LINKS: [[u16; 3]; 7] = [
    [0, 1, 2],
    [1, 0, 2],
    [0, 3, 4],
    [5, 5, 5],
    [9, 0, 5],
    [6, 9, 1],
    [0, 0, 0],
];

/// The info filled from a navmesh: the neighbours of its edges in the plain list or the one of the
/// flagged triangles (which takes a neighbour out of the plain one), without those whose navmesh is
/// missing or deleted; the doors, the cell's key, the middle of the vertices, the flagged share.
#[test]
fn info_rebuilt_from_its_navmesh() {
    Diff::new(entry!(
        0x006b_5560,
        navmesh_info_rebuild::fn_006b5560(Ptr<_>, Ptr<_>)
    ))
    .with_callees()
    .inputs(&[
        Input::Of(&[0, 1, 3, 6, 7]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 7]),
        Input::Of(&[0, 1, 2, 3]),
        Input::F32Swept(0x3f12_3456),
    ])
    .max_cases(256)
    .float_sweep(SWEEP)
    .setup(|e, case| {
        for page in [0x0101_2000_u32, 0x011f_4000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f64(0x0101_2070, 1.0);
        for k in 0..3 {
            e.mem.set_f32(0x011f_426c + 4 * k, 0.317 - 0.191 * k as f32);
        }
        word_arrays(e);
        let [triangles, doors, vertices, options] = [0, 1, 2, 3].map(|k| case.word(k));
        let mesh = block(e, 0x110, &[]);
        e.mem.set_u32(mesh + 8, (options & 1) * 0x800);
        e.mem.set_u32(mesh + 0xc, 0x0012_3456);
        let points = floats(e, 0x60);
        e.mem.set_u32(points, case.f32(4).to_bits());
        e.mem.set_u32(mesh + 0x28 + 4, points);
        e.mem.set_u32(mesh + 0x28 + 8, vertices);
        let records = block(e, 0x80, &[]);
        for (k, (flags, links)) in TRIANGLES.iter().zip(LINKS).enumerate() {
            let record = records + 0x10 * k as u32;
            for (edge, link) in links.into_iter().enumerate() {
                e.mem.set_u16(record + 6 + 2 * edge as u32, link);
            }
            e.mem.set_u32(record + 0xc, *flags);
        }
        e.mem.set_u32(mesh + 0x38 + 4, records);
        e.mem.set_u32(mesh + 0x38 + 8, triangles);
        // Neighbours 1 to 7: 3 has no navmesh, 4 a deleted one, 5 no triangle; 9 is unset.
        let infos = block(e, 0x80, &[]);
        for k in 0..10_u32 {
            let target = if k == 9 { 0 } else { 0x0301_0001 + k };
            e.mem.set_u32(infos + 0xc * k + 4, target);
            e.mem
                .set_u16(infos + 0xc * k + 8, if k == 5 { 0xffff } else { 7 });
        }
        e.mem.set_u32(mesh + 0x48 + 4, infos);
        e.mem.set_u32(mesh + 0x48 + 8, 10);
        let portals = floats(e, 0x40);
        e.mem.set_u32(mesh + 0x58 + 4, portals);
        e.mem.set_u32(mesh + 0x58 + 8, doors);

        let live = block(e, 0x20, &[0, 0, 0]);
        let deleted = block(e, 0x20, &[0, 0, 0x20]);
        e.register_double(0x0069_0860, move |e, a| {
            let object = if a[0] == 0x0301_0005 { deleted } else { live };
            e.mem.set_u32(a[1], object);
            ret(u32::from(a[0] != 0x0301_0004))
        });
        writes(e, 0x0042_fb00, 0, &[0], 0);
        stand_ins(e, &[0x0042_fa40, 0x006b_4850, 0x0045_34f0], 0);
        let first = block(e, 0x10, &[0, 0, 0, 0x0001_1111]);
        let second = block(e, 0x10, &[0, 0, 0, 0x0002_2222]);
        in_turn(e, 0x0068_ef70, &[first, second]);
        stand_ins(e, &[0x0054_ddd0], options >> 1);
        stand_ins(e, &[0x0054_4c30], 0xffff_fff9);
        stand_ins(e, &[0x0054_4c60], 0x13);
        stand_ins(e, &[0x0058_7410], 0x7f13_fff9);

        let this = floats(e, 0x60);
        for array in [0x24, 0x34, 0x44] {
            word_array(e, this + array, &[0x0301_0001, 0x0301_0002]);
        }
        e.mem.set_u32(this + 0x58, (options >> 1) * 0x0301_0058);
        vec![this, mesh]
    })
    .run()
    .assert_same();
}

const NVCI: u32 = 0x4943_564e;
const EDID: u32 = 0x4449_4445;
const OBND: u32 = 0x444e_424f;
const NVMI: u32 = 0x494d_564e;
const NVER: u32 = 0x5245_564e;

/// The chunks of a file, one row a case.
const CHUNKS: [&[u32]; 5] = [
    &[NVER, EDID, OBND, NVMI, NVMI, NVCI],
    &[NVMI, NVCI, 0x4141_4141, NVCI],
    &[EDID, NVER, NVCI, NVMI],
    &[0x4141_4141],
    &[NVCI, NVER, NVCI],
];

/// The info map read chunk by chunk, at the versions around 5, in both byte orders, with chunks
/// larger than the buffer, infos new or known already, and infos a chunk names but the map lacks.
#[test]
fn info_map_read_from_a_plugin() {
    Diff::new(entry!(
        0x006b_5d80,
        navmesh_info_load::fn_006b5d80(Ptr<_>, Ptr<_>) -> bool
    ))
    .with_callees()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[4, 5, 11, 0xffff_fffe]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(720)
    .setup(|e, case| {
        let [chunks, version, options, sizes, other] = [0, 1, 2, 3, 4].map(|k| case.word(k));
        let chunks = CHUNKS[chunks as usize];
        stand_ins(
            e,
            &[
                0x0040_4eb0,
                0x0040_4ee0,
                0x0040_1030,
                0x0048_5110,
                0x006b_51a0,
                0x006e_5330,
                0x006b_5ab0,
                0x005a_8040,
                0x006b_6390,
                0x005e_04f0,
                0x0069_af10,
                0x0042_fa40,
                0x0084_4700,
            ],
            0,
        );
        answer_this(e, &[0x0069_aee0, 0x005e_04c0, 0x006b_46a0]);
        writes(e, 0x0042_fb00, 0, &[0], 0);
        e.register_double(0x0040_1000, |e, a| {
            let memory = block(e, a[0], &[]);
            ret(memory)
        });
        stand_ins(e, &[0x0047_2660], if other == 2 { 0x37 } else { 0x38 });
        in_turn(e, 0x0047_26b0, chunks);
        let mut next = vec![0x101; chunks.len()];
        *next.last_mut().unwrap() = 0x100;
        in_turn(e, 0x0047_26f0, &next);
        let sizes: &[u32] = match sizes {
            0 => &[0x40],
            1 => &[0x9b0, 0x9b1, 0x40, 0xa00],
            // Signed: a chunk this large is not larger than the buffer.
            _ => &[0x20, 0xb00, 0xc00, 0x30],
        };
        in_turn(e, 0x0040_1660, sizes);
        // The version is read with size 0, the other chunks into a buffer.
        let mut read = 0x0112_0000_u32;
        e.register_double(0x0047_2890, move |e, a| {
            read += 1;
            e.mem.set_u32(a[1], if a[2] == 0 { version } else { read });
            ret(1)
        });
        stand_ins(e, &[0x0040_1680], options & 1);
        e.register_double(0x0040_1080, |e, a| {
            let word = e.mem.u32(a[0]);
            // The version stays on its side of 5.
            e.mem.set_u32(a[0], word ^ 0x0800_0000);
            ret(0)
        });
        e.register_double(0x0048_5d50, |e, a| {
            let word = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], word | 0x0500_0000);
            ret(0)
        });
        e.register_double(0x006b_4b50, |e, a| {
            let key = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], key ^ 0x55);
            ret(0)
        });
        writes(e, 0x0085_3130, 2, &[0x0301_3130], u32::from(other != 1));
        let known = floats(e, 0x5c);
        in_turn(e, 0x0069_3d70, &[known * (options >> 1), 0, known]);
        in_turn(e, 0x0069_0860, &[1, 0]);

        // Two infos in the map, with two forms and none in their arrays.
        let forms = [1, 2].map(|k| block(e, 0x10, &[0, 0, 0, 0x0007_0000 + k]));
        let full = block(e, 0x5c, &[]);
        word_array(e, full + 0x44, &forms);
        let empty = block(e, 0x5c, &[]);
        word_array(e, empty + 0x44, &[]);
        stand_ins(
            e,
            &[0x004b_9ba0],
            if sizes.len() == 1 { 0 } else { 0x0301_0001 },
        );
        let mut steps = 0;
        e.register_double(0x006b_7f20, move |e, a| {
            e.mem
                .set_u32(a[1], if steps == 0 { 0x0301_0002 } else { 0 });
            e.mem.set_u32(a[2], 0x0009_0000 + steps);
            e.mem.set_u32(a[3], if steps == 0 { full } else { empty });
            steps += 1;
            ret(0)
        });
        let this = block(e, 0x60, &[0, 0, 0, 0x0000_1234]);
        vtable(e, this, 1, &[(0x134, 0), (0xe0, 0)]);
        e.mem.set_u8(this + 0x18, 0);
        e.mem.set_u8(this + 0x3c, (options >> 1) as u8);
        vec![this, 0x0301_f11e]
    })
    .run()
    .assert_same();
}

/// An object whose vtable answers its position (slot 0x1f4) with a point of its own.
fn placed(e: &mut Engine, kind: u32, size: u32) -> u32 {
    let object = block(e, size, &[]);
    let point = block(
        e,
        0xc,
        &[
            (3.217 * kind as f32).to_bits(),
            (-7.193 + kind as f32).to_bits(),
            (0.831 * kind as f32).to_bits(),
        ],
    );
    vtable(e, object, kind, &[(0x1f4, point)]);
    object
}

/// The debug drawing of a combat group, each part switched by its setting: arrows from the members
/// standing on a target and its rings, a cylinder per actor, the places searched and the doors by
/// their state, the line of sight map drawn again when it is due.
#[test]
fn debug_geometry_drawn() {
    Diff::new(entry!(0x0098_78b0, debug_geometry::fn_009878b0(Ptr<_>, u8)))
        .with_callees()
        .inputs(&[
            // Bits: the first, second and third part's settings, the switch that stops the first.
            Input::Of(&[0b0111, 0b0001, 0b0010, 0b0100, 0b1111, 0]),
            // What keeps it from drawing, or the old root's end.
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            // Bits: the line of sight target, due, in the space; the allocations fail.
            Input::Of(&[0b0111, 0b0011, 0b0101, 0b0110, 0b1111]),
            Input::F32Swept(0x4123_4567),
            Input::F32Swept(0xc2f1_2345),
            Input::F32Swept(0x3f12_3456),
        ])
        .max_cases(240)
        .float_sweep(SWEEP)
        .setup(|e, case| {
            for page in [
                0x0101_6000_u32,
                0x0101_e000,
                0x0103_1000,
                0x0103_2000,
                0x0104_f000,
                0x011a_4000,
                0x011d_e000,
                0x011f_1000,
            ] {
                e.map(page, 0x1000);
            }
            for (k, address) in [
                0x0101_6248_u32,
                0x0101_e570,
                0x0101_e57c,
                0x0103_11a8,
                0x011a_4d2c,
                0x0101_e340,
                0x0103_2adc,
            ]
            .into_iter()
            .enumerate()
            {
                e.mem.set_f32(address, 0.513 + 1.237 * k as f32);
            }
            e.mem.set_f64(0x0104_f2f0, 10.013_7);
            e.mem.set_f64(0x0101_6ff0, 0.700_013);
            let [parts, state, sight] = [0, 1, 2].map(|k| case.word(k));
            let [x, y, z] = [3, 4, 5].map(|k| case.f32(k).to_bits());
            for (k, setting) in [0x011f_1824_u32, 0x011f_1858, 0x011f_1814]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u8(setting + 4, (parts >> k & 1) as u8);
            }
            e.mem.set_u8(0x011a_4d34, (parts >> 3 & 1) as u8);

            const SPACE: u32 = 0x0301_5ca0;
            let this = block(e, 0x160, &[0x0301_0000]);
            // Members' records: on the first target in the space, on it elsewhere, on the second.
            let here = placed(e, 2, 0x40);
            let elsewhere = placed(e, 3, 0x40);
            let targets = [block(e, 0x10, &[x, y, z]), floats(e, 0x10), floats(e, 0x10)];
            let members = [
                block(e, 0x14, &[here, 0, 0, 0, targets[0]]),
                block(e, 0x14, &[elsewhere, 0, 0, 0, targets[0]]),
                block(e, 0x14, &[elsewhere, 0, 0, 0, targets[1]]),
                block(e, 0x14, &[here, 0, 0, 0, targets[0]]),
            ];
            word_array(e, this + 0x138, &targets);
            e.mem.set_u32(this + 0x20, 4);
            e.register_double(0x0098_8790, move |_, a| ret(members[a[1] as usize]));
            e.register_double(0x0090_3600, move |_, a| {
                ret(if a[1] % 3 == 0 { here } else { elsewhere })
            });
            let player = block(e, 0x50, &[]);
            let selected = block(e, 0x10, &[]);
            let group = if state == 6 { 0x0301_0099 } else { this };
            vtable(
                e,
                selected,
                4,
                &[(0x100, u32::from(state != 5)), (0x3f8, group)],
            );
            let sight_seen = sight >> 2 & 1 != 0;
            e.register_double(0x0057_5ca0, move |_, a| {
                let near = a[0] == here || a[0] == player || a[0] == selected && sight_seen;
                ret(if near { SPACE } else { SPACE + 1 })
            });
            e.mem.set_u32(0x011d_ea3c, player);
            e.mem
                .set_u32(0x011d_ea24, if state == 7 { 0 } else { selected });
            e.mem
                .set_u32(player + 0x40, if state == 3 { 0 } else { 0x0301_0040 });
            let node = block(e, 0x20, &[]);
            vtable(e, node, 5, &[(0xdc, 0), (0xe8, 0)]);
            stand_ins(e, &[0x0052_4cf0], if state == 4 { 0 } else { node });

            // Records of places searched: one in the space, one not.
            e.register_double(0x0098_8770, move |e, a| {
                let space = SPACE + a[1] % 2;
                let record = block(e, 0x20, &[x, y, z, space]);
                ret(record)
            });
            stand_ins(e, &[0x0098_8750], 3);
            // Doors: by either side, with either flag, and one with no side in the space.
            let doors = block(e, 0x48, &[]);
            for (k, (one, two, first, second)) in [
                (here, 0, 1, 1),
                (elsewhere, here, 0, 1),
                (0, here, 0, 0),
                (elsewhere, 0, 1, 0),
                (0, 0, 1, 0),
            ]
            .into_iter()
            .enumerate()
            {
                let door = doors + 0xc * k as u32;
                e.mem.set_u32(door, one);
                e.mem.set_u32(door + 4, two);
                e.mem.set_u8(door + 9, first);
                e.mem.set_u8(door + 0xa, second);
            }
            e.mem.set_u32(this + 0x120 + 4, doors);
            e.mem.set_u32(this + 0x120 + 8, 5);
            let sight_target = floats(e, 0x50);
            e.mem.set_u32(sight_target + 0x44, y);
            e.mem.set_u32(this + 0xd4, (sight & 1) * sight_target);
            e.mem.set_u8(this + 0x134, (sight >> 1 & 1) as u8);
            e.mem.set_u32(this + 0x130, (sight & 1) * 0x0301_0130);

            // The nodes drawn, and the root.
            let old_root = block(e, 0xac, &[]);
            vtable(e, old_root, 6, &[(0xdc, 0)]);
            e.mem
                .set_u32(old_root + 0x18, if state == 1 { 0 } else { node });
            e.mem
                .set_u32(this + 0x158, if state == 2 { 0 } else { old_root });
            stand_ins(e, &[0x008c_7aa0], u32::from(parts == 1));
            stand_ins(e, &[0x0045_37b0], 0x0301_37b0);
            let fails = sight >> 3 & 1 != 0;
            e.register_double(0x00aa_13e0, move |e, a| {
                // The root's own block is needed to go on.
                let memory = if fails && a[0] != 0xac {
                    0
                } else {
                    block(e, a[0], &[])
                };
                ret(memory)
            });
            e.register_double(0x00a5_ecb0, |e, a| {
                vtable(e, a[0], 6, &[(0xdc, 0)]);
                ret(a[0])
            });
            answer_this(e, &[0x006e_1370, 0x0043_91c0]);
            stores(e, 0x0066_b0d0, false);
            stores(e, 0x0063_3c90, false);
            stand_ins(
                e,
                &[
                    0x0087_ac60,
                    0x004b_c1f0,
                    0x006e_07a0,
                    0x0045_cec0,
                    0x0049_ed90,
                    0x0043_9410,
                    0x004b_6e90,
                    0x00b5_7e30,
                    0x00a5_a040,
                ],
                0,
            );
            // The shapes, with the places and colours they are given.
            keeps(
                e,
                0x00c5_a0f0,
                &[(0, 3), (1, 3), (4, 4), (5, 4)],
                0x0302_0000,
            );
            keeps(e, 0x00c5_8f00, &[(2, 4)], 0x0302_0001);
            keeps(e, 0x00c5_8d30, &[(5, 4)], 0x0302_0002);
            keeps(e, 0x00c5_6680, &[(3, 4)], 0x0302_0003);
            stand_ins(e, &[0x006e_1800], 0x0302_0004);
            keeps(e, 0x0044_0460, &[(1, 3)], 0);
            keeps(e, 0x00a5_9c60, &[(1, 2)], 0);
            writes(
                e,
                0x0098_5be0,
                1,
                &[0x3e12_3456, 0x3f12_3456, 0x3f00_0001, 0x3f65_4321],
                0,
            );
            let colours = floats(e, 0x10);
            stand_ins(e, &[0x005d_8550], colours);
            let radius = f64::from(f32::from_bits(x) * 1.000_1);
            floats_in_turn(e, 0x008b_e1b0, &[radius, f64::from(17.319_f32)]);
            vec![this, u32::from(state == 2 && parts == 7)]
        })
        .run()
        .assert_same();
}
