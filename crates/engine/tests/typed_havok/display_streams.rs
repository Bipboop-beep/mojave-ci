use super::{object, words};
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{entry, Engine, Ptr, Ret};
use engine_typed::havok::display_streams::{self, HkDebugDisplay};

const WORD: u32 = 4;
const PAGE: u32 = 0x1000;
const READ: u32 = 0x0361_0010;
const WRITE: u32 = 0x0361_0020;
const GET_INFO: u32 = 0x0361_0030;
const GET_TARGET: u32 = 0x0361_0040;
const GET_NODE: u32 = 0x0361_0050;
const INVOKE: u32 = 0x0361_0060;
const SERIALIZE: u32 = 0x0361_0070;
const HANDLER: u32 = 0x0361_0100;
const CALLBACKS: u32 = 0x011a_fe88;
const RECORD: u32 = 0x00c4_3490;
const MEMORY_COPY: u32 = 0x00cb_1260;
const FORMAT: u32 = 0x00cb_0f60;
const LOAD: u32 = 0x00cf_4af0;
const ARCHIVE_BLOCK: u32 = 0x200;
const HIGH_WORD: u32 = 0xc123_4567;
const DEPENDENCIES: &[u32] = &[
    0x00a6_45b0,
    0x00a7_b2c0,
    0x00c4_3490,
    0x00c8_4d00,
    0x00c8_a230,
    0x00c8_a280,
    0x00c8_a4b0,
    0x00c8_cdb0,
    0x00c9_05b0,
    0x00ca_9b40,
    0x00cb_0f60,
    0x00cb_1260,
    0x00cc_0080,
    0x00cc_c620,
    0x00cf_4af0,
    0x00cf_4bc0,
    0x00d2_1ce0,
    0x00fd_f05c,
    0x00fd_f100,
];
const INDIRECT: &[u32] = &[
    0x00a6_45b0,
    0x00a7_b2c0,
    0x00c4_3490,
    0x00c6_8900,
    0x00c8_4d00,
    0x00c8_a230,
    0x00c8_a280,
    0x00c8_a4b0,
    0x00c8_cdb0,
    0x00c9_05b0,
    0x00ca_9b40,
    0x00cb_0f60,
    0x00cb_1260,
    0x00cc_0080,
    0x00cc_c620,
    0x00cf_4af0,
    0x00cf_4bc0,
    0x00d2_1ce0,
    0x00d6_0600,
    0x00fd_f05c,
    0x00fd_f100,
];
const SCENARIOS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const SAMPLES: &[u32] = &[0, 0x3f80_0001, 0x8000_0000, 0x7f80_1234, 0xffff_ff81];
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn passed(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn dependencies(e: &mut Engine, seed: u32) {
    let target = e.mem.alloc(0x20);
    const FLAGS: u32 = 0xc;
    e.mem
        .set_u32(target + FLAGS, if seed & 2 == 0 { 0 } else { 2 });
    for &callee in DEPENDENCIES {
        e.register_double(callee, move |e, a| match callee {
            RECORD if seed == 1 => passed(0),
            RECORD | LOAD => passed(target),
            MEMORY_COPY => {
                for i in 0..a[2] {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                passed(a[0])
            }
            FORMAT => {
                let value = a[3];
                e.mem.set_u32(a[0], value);
                passed(WORD)
            }
            _ => Ret::default(),
        });
    }
}
fn request(e: &mut Engine, seed: u32) -> (u32, u32) {
    const HOLDER: u32 = 0x1c;
    const NODE_CHILDREN: u32 = 0xa0;
    const NODE_COUNT: u32 = 0xa6;
    const FLAGS: u32 = 0x30;
    const RECORD_BYTES: u32 = 0x40;
    const KIND_COUNT: u32 = 18;
    const RESULT: u32 = 0xc;
    let holder = object(e, WORD, &[(0x38, GET_TARGET)], &[]);
    let root = object(e, RECORD_BYTES, &[(0xc, GET_NODE)], &[]);
    let child = object(e, RECORD_BYTES, &[(0xc, GET_NODE)], &[]);
    e.mem
        .set_u32(root + HOLDER, if seed == 3 { 0 } else { holder });
    e.mem.set_u32(child + HOLDER, holder);
    e.mem.set_u32(root + FLAGS, 0x91);
    e.mem.set_u32(child + FLAGS, 0x20);
    let node = e.mem.alloc(0xb0);
    let children = e.mem.alloc(2 * WORD);
    words(e, children, &[child, 0]);
    e.mem.set_u32(node + NODE_CHILDREN, children);
    e.mem
        .set_u16(node + NODE_COUNT, if seed == 7 { 0 } else { 2 });
    let inputs = e.mem.alloc(0x1c);
    words(e, inputs, &[0, seed & 1, seed % 2, 0, HIGH_WORD]);
    e.map(CALLBACKS & !(PAGE - 1), PAGE);
    for kind in 0..KIND_COUNT {
        e.mem
            .set_u32(CALLBACKS + kind * WORD, if seed == 2 { 0 } else { INVOKE });
    }
    e.register_double(GET_NODE, move |_, a| {
        passed(if a[0] == root { node } else { 0 })
    });
    e.register_double(GET_TARGET, move |_, _| {
        passed(if seed == 4 { 0 } else { root })
    });
    e.register_double(INVOKE, move |e, a| {
        const CAPTURED: u32 = 0x34;
        let forwarded = e.mem.u32(a[1] + RESULT);
        e.mem.set_u32(a[0] + CAPTURED, forwarded);
        e.mem.set_u32(a[1] + RESULT, seed & 1);
        passed(1)
    });
    (if seed == 0 { 0 } else { root }, inputs)
}

fn handlers(e: &mut Engine, seed: u32) -> u32 {
    const COUNT: u32 = 0xc;
    const FIRST: u32 = 0xc;
    const LAST: u32 = 0x3c;
    let methods: Vec<_> = (FIRST..=LAST)
        .step_by(WORD as usize)
        .map(|s| (s, HANDLER + s))
        .collect();
    let first = object(e, WORD, &methods, &[]);
    let second = object(e, WORD, &methods, &[]);
    let list = e.mem.alloc(2 * WORD);
    words(e, list, &[first, second]);
    let display = e.mem.alloc(0x18);
    let lock = e.mem.alloc(0x18);
    words(e, display + 8, &[list, seed % 3, 2, lock]);
    for (_, f) in methods {
        e.register_double(f, move |e, _| {
            if seed == 5 {
                e.mem.set_u32(display + COUNT, 0);
            }
            Ret::default()
        });
    }
    display
}

fn streams(e: &mut Engine, seed: u32) -> (u32, u32) {
    const DATA_BYTES: u32 = 0x180;
    const INPUT: u32 = 0x24c;
    const OUTPUT: u32 = 0x250;
    const ORDER: u32 = 0x1e5;
    const MOTOR: u32 = 0xb0;
    const COUNT: u32 = 0x1c;
    const CHILDREN: u32 = 0x10;
    let data = e.mem.alloc(DATA_BYTES);
    for i in (0..DATA_BYTES).step_by(WORD as usize) {
        e.mem.set_u32(data + i, HIGH_WORD + i);
    }
    e.mem
        .set_u32(data + MOTOR, if seed & 1 == 0 { 0 } else { data });
    let stream = object(e, 0x280, &[(0x30, SERIALIZE)], &[]);
    let io = e.mem.alloc(0x10);
    words(e, io, &[0, u32::MAX - 1, READ, WRITE]);
    e.mem.set_u32(stream + INPUT, io);
    e.mem.set_u32(stream + OUTPUT, io);
    e.mem.set_u8(stream + ORDER, (seed % 3) as u8);
    let obj = object(e, 0x40, &[(0xb4, GET_INFO)], &[data, seed % 3, data]);
    let children = e.mem.alloc(2 * WORD);
    words(e, children, &[0, obj]);
    e.mem.set_u32(obj + COUNT, seed % 3);
    e.mem.set_u32(obj + CHILDREN, children);
    e.register_double(GET_INFO, move |_, _| passed(data));
    e.register_double(SERIALIZE, |_, _| Ret::default());
    for id in [READ, WRITE] {
        e.register_double(id, move |e, a| {
            if id == READ {
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, (i ^ seed) as u8);
                }
            }
            passed(a[2] - (seed & 1))
        });
    }
    (obj, stream)
}

fn archive(e: &mut Engine, seed: u32) -> (u32, u32, u32, u32) {
    const SIZES: [u32; 4] = [1, 2, 4, 8];
    let sink = object(e, WORD, &[(0x10, WRITE)], &[]);
    let stream = object(e, 0x10, &[], &[0, sink, u32::from(seed != 0)]);
    let copy = e.mem.alloc(ARCHIVE_BLOCK);
    e.register_double(WRITE, move |e, a| {
        for i in 0..a[2] {
            let value = e.mem.u8(a[1] + i);
            e.mem.set_u8(copy + i, value);
        }
        passed(a[2])
    });
    let position = e.mem.alloc(3 * ARCHIVE_BLOCK);
    for i in 0..3 * ARCHIVE_BLOCK {
        e.mem.set_u8(position + i, (i ^ seed) as u8);
    }
    let size = SIZES[(seed % 4) as usize];
    let count = match seed {
        1 => u32::MAX,
        2 => 0,
        3..=5 => ARCHIVE_BLOCK / size,
        6..=9 => 2 * ARCHIVE_BLOCK / size + 1,
        _ => 2,
    };
    (stream, position, size, count)
}

#[test]
fn display_streams_visit_request_targets() {
    Diff::new(entry!(
        0x00c6_8900,
        display_streams::visit_request_targets(Ptr, Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00c6_8900])
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (object, request) = request(e, seed);
        vec![object, request, INVOKE]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_bhk_world_remove_objects() {
    Diff::new(entry!(0x00c6_9ee0, display_streams::bhk_world_remove_objects(Ptr, u8, u8) -> u8))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);

            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_bhk_world_update_position() {
    Diff::new(entry!(0x00c6_9f50, display_streams::bhk_world_update_position(Ptr, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);

            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_bhk_world_adjust_force_add_count() {
    Diff::new(entry!(0x00c6_9fc0, display_streams::bhk_world_adjust_force_add_count(Ptr, u8, u8, u8) -> bool))
       .goes_by_address(INDIRECT)
       .translation_calls_plainly(&[0x00c6_8900])

       .inputs(&[Input::Of(SCENARIOS),Input::Of(SAMPLES)])
       .setup(|e,c:&Case|{
           let seed=c.word(0);
           let sample=c.word(1);
           dependencies(e,seed);
           let (object,_)=request(e,seed);
           vec![object,sample,seed&1,u32::from(seed>=4)]
       })
       .run().assert_same();
}

#[test]
fn display_streams_set_request_byte() {
    Diff::new(entry!(0x00c6_a040, display_streams::set_request_byte(Ptr, u8, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, sample, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_set_secondary_byte() {
    Diff::new(entry!(0x00c6_a0b0, display_streams::set_secondary_byte(Ptr, u8, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, sample, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_set_primary_float() {
    Diff::new(entry!(0x00c6_a120, display_streams::set_primary_float(Ptr, f32, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, sample, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_set_secondary_float() {
    Diff::new(entry!(0x00c6_a190, display_streams::set_secondary_float(Ptr, f32, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, sample, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_bhk_world_set_disabled() {
    Diff::new(
        entry!(0x00c6_a200, display_streams::bhk_world_set_disabled(Ptr, u8, u8, u8) -> bool),
    )
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00c6_8900])
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let (object, _) = request(e, seed);
        vec![object, sample, seed & 1, u32::from(seed >= 4)]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_bhk_world_activate() {
    Diff::new(entry!(0x00c6_a270, display_streams::bhk_world_activate(Ptr, u8, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, sample, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_bhk_world_kill_havok() {
    Diff::new(entry!(0x00c6_a2e0, display_streams::bhk_world_kill_havok(Ptr, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);

            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_bhk_world_set_motion() {
    Diff::new(
        entry!(0x00c6_a350, display_streams::bhk_world_set_motion(Ptr, u32, u8, u8, u8) -> bool),
    )
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00c6_8900])
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (object, _) = request(e, seed);
        vec![object, seed, seed & 1, u32::from(seed >= 4), seed ^ 1]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_set_request_word() {
    Diff::new(entry!(0x00c6_a3d0, display_streams::set_request_word(Ptr, u32, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, sample, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_query_request_state() {
    Diff::new(entry!(0x00c6_a440, display_streams::query_request_state(Ptr, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);

            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_send_word_pair() {
    Diff::new(entry!(0x00c6_a4c0, display_streams::send_word_pair(Ptr, u32, u32, u8, u8) -> bool))
        .goes_by_address(INDIRECT)
        .translation_calls_plainly(&[0x00c6_8900])
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (object, _) = request(e, seed);
            vec![object, sample, HIGH_WORD, seed & 1, u32::from(seed >= 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_hk_debug_display_set_geometry_color() {
    Diff::new(entry!(
        0x00c9_84a0,
        display_streams::hk_debug_display_set_geometry_color(Ptr<HkDebugDisplay>, u32, u32, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_update_geometry() {
    Diff::new(entry!(
        0x00c9_84f0,
        display_streams::hk_debug_display_update_geometry(Ptr<HkDebugDisplay>, u32, u32, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_remove_geometry() {
    Diff::new(entry!(
        0x00c9_8540,
        display_streams::hk_debug_display_remove_geometry(Ptr<HkDebugDisplay>, u32, u32, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_update_camera() {
    Diff::new(entry!(
        0x00c9_8590,
        display_streams::hk_debug_display_update_camera(
            Ptr<HkDebugDisplay>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(INDIRECT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
            sample.wrapping_add(5),
            sample.wrapping_add(6),
            sample.wrapping_add(7),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_update_behavior() {
    Diff::new(entry!(
        0x00c9_8600,
        display_streams::hk_debug_display_update_behavior(
            Ptr<HkDebugDisplay>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
            sample.wrapping_add(5),
            sample.wrapping_add(6),
            sample.wrapping_add(7),
            sample.wrapping_add(8),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_display_point() {
    Diff::new(entry!(
        0x00c9_8670,
        display_streams::hk_debug_display_display_point(Ptr<HkDebugDisplay>, u32, u32, u32, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_display_line() {
    Diff::new(entry!(
        0x00c9_86c0,
        display_streams::hk_debug_display_display_line(
            Ptr<HkDebugDisplay>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
            sample.wrapping_add(5),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_display_triangle() {
    Diff::new(entry!(
        0x00c9_8720,
        display_streams::hk_debug_display_display_triangle(
            Ptr<HkDebugDisplay>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
            sample.wrapping_add(5),
            sample.wrapping_add(6),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_display_text() {
    Diff::new(entry!(
        0x00c9_90b0,
        display_streams::hk_debug_display_display_text(Ptr<HkDebugDisplay>, u32, u32, u32, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_display_3d_text() {
    Diff::new(entry!(
        0x00c9_9100,
        display_streams::hk_debug_display_display_3d_text(
            Ptr<HkDebugDisplay>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
            sample.wrapping_add(5),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_display_geometry_with_tag() {
    Diff::new(entry!(
        0x00c9_9160,
        display_streams::hk_debug_display_display_geometry_with_tag(
            Ptr<HkDebugDisplay>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
            sample.wrapping_add(5),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_debug_display_display_geometry() {
    Diff::new(entry!(
        0x00c9_91c0,
        display_streams::hk_debug_display_display_geometry(Ptr<HkDebugDisplay>, u32, u32, u32, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let display = handlers(e, seed);
        vec![
            display,
            sample,
            sample.wrapping_add(1),
            sample.wrapping_add(2),
            sample.wrapping_add(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_bhk_extended_mesh_shape_load_binary() {
    Diff::new(entry!(
        0x00ca_5940,
        display_streams::bhk_extended_mesh_shape_load_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_malleable_constraint_cinfo_load_binary() {
    Diff::new(entry!(
        0x00ca_9ce0,
        display_streams::hk_malleable_constraint_cinfo_load_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_malleable_constraint_cinfo_save_binary() {
    Diff::new(entry!(
        0x00ca_9d50,
        display_streams::hk_malleable_constraint_cinfo_save_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_save_limited_hinge() {
    Diff::new(entry!(
        0x00ca_a840,
        display_streams::save_limited_hinge(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_hinge_constraint_cinfo_load_binary() {
    Diff::new(entry!(
        0x00cb_da30,
        display_streams::hk_hinge_constraint_cinfo_load_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_hinge_constraint_cinfo_save_binary() {
    Diff::new(entry!(
        0x00cb_df10,
        display_streams::hk_hinge_constraint_cinfo_save_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_insert_integer() {
    Diff::new(entry!(0x00cc_0120, display_streams::insert_integer(Ptr, u32) -> Ptr))
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (output, _, _, _) = archive(e, seed);
            vec![output, sample]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_insert_short() {
    Diff::new(entry!(0x00cc_01e0, display_streams::insert_short(Ptr, i16) -> Ptr))
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (output, _, _, _) = archive(e, seed);
            vec![output, sample]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_insert_unsigned_short() {
    Diff::new(entry!(0x00cc_0230, display_streams::insert_unsigned_short(Ptr, u16) -> Ptr))
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (output, _, _, _) = archive(e, seed);
            vec![output, sample]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_insert_signed_word() {
    Diff::new(entry!(0x00cc_0280, display_streams::insert_signed_word(Ptr, u32) -> Ptr))
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (output, _, _, _) = archive(e, seed);
            vec![output, sample]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_insert_unsigned_word() {
    Diff::new(entry!(0x00cc_02d0, display_streams::insert_unsigned_word(Ptr, u32) -> Ptr))
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (output, _, _, _) = archive(e, seed);
            vec![output, sample]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_insert_float() {
    Diff::new(entry!(0x00cc_0320, display_streams::insert_float(Ptr, u32) -> Ptr))
        .goes_by_address(INDIRECT)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (output, _, _, _) = archive(e, seed);
            vec![output, sample]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_insert_long_long() {
    Diff::new(entry!(0x00cc_0370, display_streams::insert_long_long(Ptr, u64) -> Ptr))
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (output, _, _, _) = archive(e, seed);
            vec![output, sample, HIGH_WORD]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_insert_unsigned_long_long() {
    Diff::new(entry!(0x00cc_03c0, display_streams::insert_unsigned_long_long(Ptr, u64) -> Ptr))
        .goes_by_address(INDIRECT)
        .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
        .setup(|e, c: &Case| {
            let seed = c.word(0);
            let sample = c.word(1);
            dependencies(e, seed);
            let (output, _, _, _) = archive(e, seed);
            vec![output, sample, HIGH_WORD]
        })
        .run()
        .assert_same();
}

#[test]
fn display_streams_bhk_extra_data_save_binary() {
    Diff::new(entry!(
        0x00cc_1ad0,
        display_streams::bhk_extra_data_save_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_stiff_spring_constraint_cinfo_load_binary() {
    Diff::new(entry!(
        0x00cc_5d40,
        display_streams::hk_stiff_spring_constraint_cinfo_load_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_stiff_spring_constraint_cinfo_save_binary() {
    Diff::new(entry!(
        0x00cc_5dd0,
        display_streams::hk_stiff_spring_constraint_cinfo_save_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_hinge_limits_constraint_cinfo_load_binary() {
    Diff::new(entry!(
        0x00cc_8950,
        display_streams::hk_hinge_limits_constraint_cinfo_load_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_hinge_limits_constraint_cinfo_save_binary() {
    Diff::new(entry!(
        0x00cc_8a10,
        display_streams::hk_hinge_limits_constraint_cinfo_save_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_bhk_extended_mesh_shape_data_save_binary() {
    Diff::new(entry!(
        0x00cc_c920,
        display_streams::bhk_extended_mesh_shape_data_save_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_oarchive_write_array_generic() {
    Diff::new(entry!(
        0x00d6_0600,
        display_streams::hk_oarchive_write_array_generic(Ptr, Ptr, i32, i32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (output, data, size, count) = archive(e, seed);
        vec![output, data, size, count]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_oarchive_write16() {
    Diff::new(entry!(
        0x00d6_0900,
        display_streams::hk_oarchive_write16(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00d6_0600])
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let (output, _, _, _) = archive(e, seed);
        vec![output, sample]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_oarchive_write16u() {
    Diff::new(entry!(
        0x00d6_0920,
        display_streams::hk_oarchive_write16u(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00d6_0600])
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let (output, _, _, _) = archive(e, seed);
        vec![output, sample]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_oarchive_write32() {
    Diff::new(entry!(
        0x00d6_0940,
        display_streams::hk_oarchive_write32(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00d6_0600])
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let (output, _, _, _) = archive(e, seed);
        vec![output, sample]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_oarchive_write32u() {
    Diff::new(entry!(
        0x00d6_0960,
        display_streams::hk_oarchive_write32u(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00d6_0600])
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let (output, _, _, _) = archive(e, seed);
        vec![output, sample]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_oarchive_write64u() {
    Diff::new(entry!(
        0x00d6_09a0,
        display_streams::hk_oarchive_write64u(Ptr, u64)
    ))
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00d6_0600])
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let (output, _, _, _) = archive(e, seed);
        vec![output, sample, HIGH_WORD]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_oarchive_write_float32() {
    Diff::new(entry!(
        0x00d6_09c0,
        display_streams::hk_oarchive_write_float32(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .translation_calls_plainly(&[0x00d6_0600])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(SCENARIOS), Input::Of(SAMPLES)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);
        let sample = c.word(1);
        dependencies(e, seed);
        let (output, _, _, _) = archive(e, seed);
        vec![output, sample]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_point_to_path_constraint_cinfo_load_binary() {
    Diff::new(entry!(
        0x00d8_6520,
        display_streams::hk_point_to_path_constraint_cinfo_load_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn display_streams_hk_point_to_path_constraint_cinfo_save_binary() {
    Diff::new(entry!(
        0x00d8_65d0,
        display_streams::hk_point_to_path_constraint_cinfo_save_binary(Ptr, u32)
    ))
    .goes_by_address(INDIRECT)
    .inputs(&[Input::Of(SCENARIOS)])
    .setup(|e, c: &Case| {
        let seed = c.word(0);

        dependencies(e, seed);
        let (value, stream) = streams(e, seed);
        vec![value, stream]
    })
    .run()
    .assert_same();
}
