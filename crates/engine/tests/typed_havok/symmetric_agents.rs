use super::{block, hk_router, log, ret, words, world, ONE, SIGN};
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{entry, Engine, Ptr};
use engine_typed::havok::symmetric_agents;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const WORD: u32 = 4;
const VECTOR: u32 = 4 * WORD;
const PATH: u32 = 0x50;
const CONTACT_SIZE: u32 = 3 * VECTOR;
const IMPACT_NORMAL: u32 = 0x3020;
const IMPACT_TIME: u32 = 0x3030;
const FEATURES: u32 = 0x3040;
const FEATURE_LENGTHS: u32 = 8;
const LARGE_FLOAT: u32 = 0x0104_da48;
const NEGATE_XYZ: u32 = 0x010c_4c00;
const LIMITS: &[u32] = &[0x7f7f_ffff, 0x7f80_1234];
const STEPS: &[u32] = &[0, 1, 2];
const PATH_VALUES: &[u32] = &[0x3f80_0001, 0x8000_0000, 0x7fc0_9876];
const LOWER_CALL: u32 = 0x0350_0100;
const SPHERE_BUFFER: u32 = 0x0350_0104;
const SPHERE_BUFFER_SLOT: u32 = 0x30;
const VTABLE_SIZE: u32 = 0x44;
const SHAPE_SIZE: u32 = 0x100;
const MOTION_SIZE: u32 = 0x200;
const CHILD_BOUND: u32 = 0x10;
const CHILD_TRANSFORM: u32 = 0x14;
const CHILD_SHAPE: u32 = 0x18;
const AGENT_SIZE: u32 = 0x200;
const DISPATCH_TABLE: u32 = 0x9a0;
const DISPATCH_STRIDE: u32 = 0x14;
const DISPATCH_SIZE: u32 = DISPATCH_TABLE + DISPATCH_STRIDE;
const CHILD_METHODS: &[u32] = &[
    0x00cb_22f0,
    0x00c6_6320,
    0x00cb_2240,
    0x00d4_31b0,
    0x00cd_8160,
    0x00cd_7160,
    0x00cd_7850,
    0x00ca_ad60,
    0x00d2_30e0,
];

#[derive(Clone, Copy)]
enum Operation {
    Points,
    Penetrations,
    Cast,
    Process,
}
#[derive(Clone, Copy)]
enum Shape {
    Simple,
    BoundingVolume,
    MultiSphere,
    Transform,
}

fn child_object(e: &mut Engine, size: u32) -> u32 {
    let vtable = block(e, VTABLE_SIZE, &[LOWER_CALL; (VTABLE_SIZE / WORD) as usize]);
    e.mem.set_u32(vtable + SPHERE_BUFFER_SLOT, SPHERE_BUFFER);
    block(e, size, &[vtable])
}
fn collision_body(e: &mut Engine, kind: Shape, position: u32) -> u32 {
    let shape = child_object(e, SHAPE_SIZE);
    match kind {
        Shape::BoundingVolume => {
            let bounds = child_object(e, SHAPE_SIZE);
            let child = child_object(e, SHAPE_SIZE);
            e.mem.set_u32(shape + CHILD_BOUND, bounds);
            e.mem.set_u32(shape + CHILD_SHAPE, child);
        }
        Shape::Transform => {
            let child = child_object(e, SHAPE_SIZE);
            e.mem.set_u32(shape + CHILD_TRANSFORM, child);
        }
        Shape::Simple | Shape::MultiSphere => {}
    }
    let motion = block(
        e,
        MOTION_SIZE,
        &[
            ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, ONE, 0, position, 0, 0, ONE,
        ],
    );
    block(e, VECTOR, &[shape, u32::MAX, motion, 0])
}

fn contact_output(e: &mut Engine, count: u32) -> u32 {
    const BUFFER: u32 = FEATURES + 2 * VECTOR;
    let begin = e.mem.alloc(2 * CONTACT_SIZE);
    for index in 0..2 {
        words(
            e,
            begin + index * CONTACT_SIZE,
            &[
                index,
                ONE,
                ONE,
                SIGN,
                0x3f80_0001,
                ONE,
                0xbf00_0000,
                0x3f40_0001,
            ],
        );
    }
    let out = block(e, BUFFER, &[begin]);
    words(e, out + IMPACT_NORMAL, &[ONE, SIGN, 0xbf00_0000, ONE, ONE]);
    words(e, out + FEATURES, &[0x2222_1111, 0x4444_3333]);
    let sizes = out + FEATURES + FEATURE_LENGTHS;
    e.mem.set_u8(sizes, if count == 1 { 1 } else { 2 });
    e.mem.set_u8(sizes + 1, 2);
    e.mem.set_u8(sizes + 2, 0xa7);
    out
}

fn trace_vector(e: &mut Engine, tag: u32, p: u32) {
    for lane in 0..4 {
        log(e, tag, e.mem.u32(p + lane * WORD));
    }
}
fn observe_child(e: &mut Engine, target: u32, kind: Operation, count: u32) {
    const BODY_ARGUMENT: u32 = 0x10;
    const VTABLE: u32 = 0x20;
    const LIMIT: u32 = 0x21;
    const DESTINATION: u32 = 0x22;
    const ORIGINAL: u32 = 0x23;
    const FLIPPED: u32 = 0x24;
    e.register_double(target, move |e, a| {
        let last = a.len() - 1;
        let inputs = match kind {
            Operation::Cast => last - 2,
            _ => last,
        };
        for &arg in &a[..inputs] {
            log(e, BODY_ARGUMENT, arg);
        }
        match kind {
            Operation::Process => {
                let out = a[last];
                let begin = e.mem.u32(out);
                e.mem.set_u32(out, begin + count * CONTACT_SIZE);
                if count != 0 {
                    e.mem.set_u32(out + IMPACT_TIME, 0x3f00_0000);
                }
            }
            Operation::Cast => {
                trace_vector(e, FLIPPED, a[inputs] + PATH);
                for &record in &a[last - 1..] {
                    log(e, VTABLE, u32::from(record != 0));
                    if record != 0 {
                        log(e, VTABLE, e.mem.u32(record));
                        log(e, LIMIT, e.mem.u32(record + WORD));
                        trace_vector(e, ORIGINAL, record + VECTOR);
                        log(e, DESTINATION, e.mem.u32(record + 2 * VECTOR));
                    }
                }
            }
            Operation::Points | Operation::Penetrations => {
                let record = a[last];
                log(e, VTABLE, e.mem.u32(record));
                let limit = match kind {
                    Operation::Points => e.mem.u32(record + WORD),
                    _ => u32::from(e.mem.u8(record + WORD)),
                };
                log(e, LIMIT, limit);
                log(e, DESTINATION, e.mem.u32(record + 2 * WORD));
            }
        }
        ret(0)
    });
}

fn flipped_setup(
    e: &mut Engine,
    c: &Case,
    kind: Operation,
    shape: Shape,
    instance: bool,
    observer: Option<u32>,
) -> Vec<u32> {
    const DISPATCH_INPUT: u32 = 0x90;
    const REAL_STACK: u32 = 0x4000;
    const PAGE: u32 = 0x1000;
    const LIMIT_PAGE: u32 = LARGE_FLOAT & !(PAGE - 1);
    const CONTACT_MANAGER: u32 = 8;
    const CHILD_AGENT: u32 = 0x0c;
    const SECOND_AGENT: u32 = 0x10;
    world(e);
    let router = hk_router(e);
    let stack = e.mem.alloc(REAL_STACK);
    e.mem.set_u32(router, stack);
    e.map(LIMIT_PAGE, PAGE);
    e.mem.set_u32(LARGE_FLOAT, c.word(0));
    words(e, NEGATE_XYZ, &[SIGN, SIGN, SIGN, 0]);
    e.register(LOWER_CALL, |e, a| {
        for &arg in a {
            log(e, LOWER_CALL, arg);
        }
        ret(0)
    });
    e.register(SPHERE_BUFFER, |_, a| ret(a[1]));
    for &function in CHILD_METHODS {
        e.register_double(function, |_, _| ret(0));
    }
    let count = c.word(1);
    if let Some(target) = observer {
        observe_child(e, target, kind, count);
    }
    let mut args = Vec::new();
    if instance {
        let agent = child_object(e, AGENT_SIZE);
        let manager = child_object(e, AGENT_SIZE);
        e.mem.set_u32(agent + CONTACT_MANAGER, manager);
        match shape {
            Shape::Simple => e.mem.set_u32(agent + CHILD_AGENT, u32::MAX),
            Shape::BoundingVolume | Shape::Transform => {
                let child = child_object(e, AGENT_SIZE);
                e.mem.set_u32(agent + CHILD_AGENT, child);
                e.mem.set_u32(agent + SECOND_AGENT, child);
            }
            Shape::MultiSphere => {}
        }
        args.push(agent);
    }
    args.push(collision_body(e, Shape::Simple, ONE));
    args.push(collision_body(e, shape, 0));
    let dispatcher = e.mem.alloc(DISPATCH_SIZE);
    words(
        e,
        dispatcher + DISPATCH_TABLE,
        &[LOWER_CALL; (DISPATCH_STRIDE / WORD) as usize],
    );
    let input = block(e, DISPATCH_INPUT, &[dispatcher, ONE, 0, ONE]);
    words(e, input + PATH, &[ONE, 0xbf00_0000, c.word(2), SIGN]);
    args.push(input);
    match kind {
        Operation::Process => args.push(contact_output(e, count)),
        Operation::Cast => {
            args.push(child_object(e, VTABLE_SIZE));
            args.push(if count == 0 {
                0
            } else {
                child_object(e, VTABLE_SIZE)
            });
        }
        Operation::Points | Operation::Penetrations => args.push(child_object(e, VTABLE_SIZE)),
    }
    args
}

#[test]
fn flips_bv_tree_stream_static_penetrations() {
    Diff::new(entry!(
        0x00d2_e970,
        symmetric_agents::bv_tree_stream_static_penetrations(Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d3_12f0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::Simple,
            false,
            Some(0x00d3_12f0),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bv_tree_stream_static_closest_points() {
    Diff::new(entry!(
        0x00d2_e9b0,
        symmetric_agents::bv_tree_stream_static_closest_points(Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d3_1110])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Points,
            Shape::Simple,
            false,
            Some(0x00d3_1110),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bv_tree_stream_static_linear_cast() {
    Diff::new(entry!(
        0x00d2_e9f0,
        symmetric_agents::bv_tree_stream_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
    ))
    .goes_by_address(&[0x00d3_0f50])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Cast,
            Shape::Simple,
            false,
            Some(0x00d3_0f50),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bv_tree_stream_penetrations() {
    Diff::new(entry!(
        0x00d2_ebb0,
        symmetric_agents::bv_tree_stream_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d2_dd30])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::Simple,
            true,
            Some(0x00d2_dd30),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bv_tree_stream_closest_points() {
    Diff::new(entry!(
        0x00d2_ebf0,
        symmetric_agents::bv_tree_stream_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d2_dd50])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Points,
            Shape::Simple,
            true,
            Some(0x00d2_dd50),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bv_tree_stream_process_collision() {
    Diff::new(entry!(
        0x00d2_ec50,
        symmetric_agents::bv_tree_stream_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00d2_df90])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Process,
            Shape::Simple,
            true,
            Some(0x00d2_df90),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_shape_collection_penetrations() {
    Diff::new(entry!(
        0x00d2_ed90,
        symmetric_agents::shape_collection_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d4_3cd0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::Simple,
            true,
            Some(0x00d4_3cd0),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_shape_collection_closest_points() {
    Diff::new(entry!(
        0x00d2_edd0,
        symmetric_agents::shape_collection_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d4_3880])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Points,
            Shape::Simple,
            true,
            Some(0x00d4_3880),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_shape_collection_process_collision() {
    Diff::new(entry!(
        0x00d2_ee10,
        symmetric_agents::shape_collection_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00d4_37a0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Process,
            Shape::Simple,
            true,
            Some(0x00d4_37a0),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bv_tree_stream_linear_cast() {
    Diff::new(entry!(
        0x00d2_ef30,
        symmetric_agents::bv_tree_stream_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
    ))
    .goes_by_address(&[0x00d2_dd70])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Cast,
            Shape::Simple,
            true,
            Some(0x00d2_dd70),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_shape_collection_linear_cast() {
    Diff::new(entry!(
        0x00d2_f000,
        symmetric_agents::shape_collection_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
    ))
    .goes_by_address(&[0x00d4_3aa0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Cast,
            Shape::Simple,
            true,
            Some(0x00d4_3aa0),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_height_field_static_penetrations() {
    Diff::new(entry!(
        0x00d3_2370,
        symmetric_agents::height_field_static_penetrations(Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_17d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Penetrations, Shape::Simple, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_height_field_static_closest_points() {
    Diff::new(entry!(
        0x00d3_23b0,
        symmetric_agents::height_field_static_closest_points(Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_19e0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::Simple, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_height_field_static_linear_cast() {
    Diff::new(entry!(
        0x00d3_23f0,
        symmetric_agents::height_field_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
    ))
    .translation_calls_plainly(&[0x00d3_1d30])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Cast, Shape::Simple, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_height_field_process_collision() {
    Diff::new(entry!(
        0x00d3_2850,
        symmetric_agents::height_field_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .translation_calls_plainly(&[0x00d3_24e0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Process, Shape::Simple, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_height_field_penetrations() {
    Diff::new(entry!(
        0x00d3_2970,
        symmetric_agents::height_field_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d3_2150])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::Simple,
            true,
            Some(0x00d3_2150),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_height_field_closest_points() {
    Diff::new(entry!(
        0x00d3_29b0,
        symmetric_agents::height_field_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d3_2170])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Points,
            Shape::Simple,
            true,
            Some(0x00d3_2170),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_height_field_linear_cast() {
    Diff::new(entry!(
        0x00d3_29f0,
        symmetric_agents::height_field_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
    ))
    .goes_by_address(&[0x00d3_2030])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Cast,
            Shape::Simple,
            true,
            Some(0x00d3_2030),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_multi_sphere_triangle_penetrations() {
    Diff::new(entry!(
        0x00d3_8a80,
        symmetric_agents::multi_sphere_triangle_penetrations(Ptr, u32, u32, u32, u32)
    ))
    .translation_calls_plainly(&[0x00d3_7ed0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::MultiSphere,
            true,
            None,
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_multi_sphere_triangle_static_penetrations() {
    Diff::new(entry!(
        0x00d3_8ac0,
        symmetric_agents::multi_sphere_triangle_static_penetrations(u32, u32, u32, u32)
    ))
    .translation_calls_plainly(&[0x00d3_8130])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::MultiSphere,
            false,
            None,
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_multi_sphere_triangle_closest_points() {
    Diff::new(entry!(
        0x00d3_8e90,
        symmetric_agents::multi_sphere_triangle_closest_points(Ptr, u32, u32, u32, u32)
    ))
    .translation_calls_plainly(&[0x00d3_8390])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::MultiSphere, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_multi_sphere_triangle_static_closest_points() {
    Diff::new(entry!(
        0x00d3_8ed0,
        symmetric_agents::multi_sphere_triangle_static_closest_points(u32, u32, u32, u32)
    ))
    .translation_calls_plainly(&[0x00d3_86c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::MultiSphere, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_triangle_penetrations() {
    Diff::new(entry!(
        0x00d3_dd10,
        symmetric_agents::sphere_triangle_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_d2a0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Penetrations, Shape::Simple, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_triangle_static_penetrations() {
    Diff::new(entry!(
        0x00d3_dd50,
        symmetric_agents::sphere_triangle_static_penetrations(Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_d3e0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Penetrations, Shape::Simple, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_triangle_closest_points() {
    Diff::new(entry!(
        0x00d3_e0d0,
        symmetric_agents::sphere_triangle_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_d6b0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::Simple, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_triangle_static_closest_points() {
    Diff::new(entry!(
        0x00d3_e110,
        symmetric_agents::sphere_triangle_static_closest_points(Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_d8c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::Simple, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_triangle_process_collision() {
    Diff::new(entry!(
        0x00d3_e150,
        symmetric_agents::sphere_triangle_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .translation_calls_plainly(&[0x00d3_dd90])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Process, Shape::Simple, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_capsule_penetrations() {
    Diff::new(entry!(
        0x00d3_f000,
        symmetric_agents::sphere_capsule_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d3_e510])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::Simple,
            true,
            Some(0x00d3_e510),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_capsule_static_penetrations() {
    Diff::new(entry!(
        0x00d3_f040,
        symmetric_agents::sphere_capsule_static_penetrations(Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_e330])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Penetrations, Shape::Simple, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_capsule_closest_points() {
    Diff::new(entry!(
        0x00d3_f480,
        symmetric_agents::sphere_capsule_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_e850])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::Simple, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_capsule_static_closest_points() {
    Diff::new(entry!(
        0x00d3_f4c0,
        symmetric_agents::sphere_capsule_static_closest_points(Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d3_ebe0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::Simple, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_sphere_capsule_process_collision() {
    Diff::new(entry!(
        0x00d3_f500,
        symmetric_agents::sphere_capsule_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .translation_calls_plainly(&[0x00d3_f080])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Process, Shape::Simple, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_transform_static_penetrations() {
    Diff::new(entry!(
        0x00d4_32f0,
        symmetric_agents::transform_static_penetrations(Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d4_2f40])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Penetrations, Shape::Transform, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_transform_static_closest_points() {
    Diff::new(entry!(
        0x00d4_3330,
        symmetric_agents::transform_static_closest_points(Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d4_2e50])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::Transform, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_transform_static_linear_cast() {
    Diff::new(entry!(
        0x00d4_3370,
        symmetric_agents::transform_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
    ))
    .translation_calls_plainly(&[0x00d4_2d60])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Cast, Shape::Transform, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_transform_penetrations() {
    Diff::new(entry!(
        0x00d4_3460,
        symmetric_agents::transform_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d4_2ed0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Penetrations, Shape::Transform, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_transform_closest_points() {
    Diff::new(entry!(
        0x00d4_34a0,
        symmetric_agents::transform_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .translation_calls_plainly(&[0x00d4_2de0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::Transform, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_transform_process_collision() {
    Diff::new(entry!(
        0x00d4_34e0,
        symmetric_agents::transform_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .translation_calls_plainly(&[0x00d4_2b50])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Process, Shape::Transform, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_transform_linear_cast() {
    Diff::new(entry!(
        0x00d4_3620,
        symmetric_agents::transform_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Cast, Shape::Transform, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_multi_sphere_static_penetrations() {
    Diff::new(entry!(
        0x00d4_4de0,
        symmetric_agents::multi_sphere_static_penetrations(u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00d4_49f0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::MultiSphere,
            false,
            None,
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_multi_sphere_static_closest_points() {
    Diff::new(entry!(
        0x00d4_4e20,
        symmetric_agents::multi_sphere_static_closest_points(u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00d4_45e0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::MultiSphere, false, None))
    .run()
    .assert_same();
}

#[test]
fn flips_multi_sphere_penetrations() {
    Diff::new(entry!(
        0x00d4_4f50,
        symmetric_agents::multi_sphere_penetrations(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00d4_4900])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::MultiSphere,
            true,
            None,
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_multi_sphere_closest_points() {
    Diff::new(entry!(
        0x00d4_4f90,
        symmetric_agents::multi_sphere_closest_points(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00d4_44f0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| flipped_setup(e, c, Operation::Points, Shape::MultiSphere, true, None))
    .run()
    .assert_same();
}

#[test]
fn flips_bounding_volume_static_penetrations() {
    Diff::new(entry!(
        0x00d4_6010,
        symmetric_agents::bounding_volume_static_penetrations(Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d4_5dd0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::BoundingVolume,
            false,
            Some(0x00d4_5dd0),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bounding_volume_static_closest_points() {
    Diff::new(entry!(
        0x00d4_6050,
        symmetric_agents::bounding_volume_static_closest_points(Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d4_5af0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Points,
            Shape::BoundingVolume,
            false,
            Some(0x00d4_5af0),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bounding_volume_static_linear_cast() {
    Diff::new(entry!(
        0x00d4_6090,
        symmetric_agents::bounding_volume_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
    ))
    .goes_by_address(&[0x00d4_5800])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Cast,
            Shape::BoundingVolume,
            false,
            Some(0x00d4_5800),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bounding_volume_penetrations() {
    Diff::new(entry!(
        0x00d4_61a0,
        symmetric_agents::bounding_volume_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d4_5c50])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Penetrations,
            Shape::BoundingVolume,
            true,
            Some(0x00d4_5c50),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bounding_volume_closest_points() {
    Diff::new(entry!(
        0x00d4_61e0,
        symmetric_agents::bounding_volume_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d4_5970])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Points,
            Shape::BoundingVolume,
            true,
            Some(0x00d4_5970),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bounding_volume_process_collision() {
    Diff::new(entry!(
        0x00d4_6220,
        symmetric_agents::bounding_volume_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00d4_54c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Process,
            Shape::BoundingVolume,
            true,
            Some(0x00d4_54c0),
        )
    })
    .run()
    .assert_same();
}

#[test]
fn flips_bounding_volume_linear_cast() {
    Diff::new(entry!(
        0x00d4_6340,
        symmetric_agents::bounding_volume_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
    ))
    .goes_by_address(&[0x00d4_5660])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(LIMITS), Input::Of(STEPS), Input::Of(PATH_VALUES)])
    .setup(|e, c| {
        flipped_setup(
            e,
            c,
            Operation::Cast,
            Shape::BoundingVolume,
            true,
            Some(0x00d4_5660),
        )
    })
    .run()
    .assert_same();
}
