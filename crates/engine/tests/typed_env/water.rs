//! Contact state and buoyancy calculations, including overlapping buffers.
use super::*;
use env::water;

const FLOATS: &[u32] = &[
    0,
    0x8000_0000,
    1,
    0x3f80_0001,
    0xff80_0000,
    0x7f80_1234,
    0xffc0_0005,
];

fn contact_state(e: &mut Engine, bits: u32) -> Vec<u32> {
    e.map(0x011c_7000, 4096);
    for offset in (0x38..0x64).step_by(4) {
        e.mem.set_u32(0x011c_7a00 + offset, 0xaaaa_aaaa);
    }
    vec![bits]
}

#[test]
fn set_water_form() {
    Diff::new(entry!(0x0062_f310, water::set_water_form(u32)))
        .inputs(&[Input::Of(&[0, 0x1234_5678, u32::MAX])])
        .setup(|e, c| contact_state(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn set_contact_flag() {
    Diff::new(entry!(0x0062_f8e0, water::set_contact_flag(bool)))
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x1ff])])
        .setup(|e, c| contact_state(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn set_contact_height() {
    Diff::new(entry!(0x0062_f8f0, water::set_contact_height(f32)))
        .inputs(&[Input::Of(FLOATS)])
        .setup(|e, c| contact_state(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn cell_level() {
    Diff::new(entry!(0x0063_0120, water::cell_level(Ptr, i32, i32) -> f32))
        .inputs(&[
            Input::Of(&[0, 2, 65536]),
            Input::Of(&[0, 1, 2, u32::MAX]),
            Input::Of(&[0, 1, 2, u32::MAX]),
        ])
        .setup(|e, c| {
            e.map(0x0101_5000, 4096);
            e.mem.set_u32(0x0101_5f5c, 0xff80_1111);
            let listener = e.mem.alloc(64);
            let levels = e.mem.alloc(16);
            e.mem.set_u32(listener + 0x20, levels);
            e.mem.set_u32(listener + 0x28, c.word(0));
            for (offset, word) in [
                (0, 0x8000_0000),
                (4, 1),
                (8, 0x7f80_1234),
                (12, 0x3f80_0000),
            ] {
                e.mem.set_u32(levels + offset, word);
            }
            vec![listener, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

fn vectors(e: &mut Engine, bits: u32, offset: u32) -> Vec<u32> {
    let a = e.mem.alloc(64);
    for (i, word) in [
        bits,
        0xbf80_0001,
        0x0000_0001,
        0x7f80_0000,
        0x4000_0000,
        0x3f80_0001,
        0x8000_0000,
        0x3f00_0000,
        0x3f80_0001,
        0x3f80_0002,
        0xbf80_0003,
        0x8000_0000,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(a + 4 * i as u32, word);
    }
    vec![a + offset, a, a + 16]
}

trait VectorCases {
    fn arithmetic(self) -> Diff;
}
impl VectorCases for Diff {
    fn arithmetic(self) -> Diff {
        self.inputs(&[Input::Of(FLOATS), Input::Of(&[0, 4, 16, 32])])
            .setup(|e, c| vectors(e, c.word(0), c.word(1)))
    }
}

#[test]
fn multiply() {
    Diff::new(entry!(0x0063_0ce0, water::multiply(u32, u32, u32)))
        .arithmetic()
        .run()
        .assert_same();
}
#[test]
fn accumulate() {
    Diff::new(entry!(0x0063_0d30, water::accumulate(u32, u32, u32)))
        .arithmetic()
        .run()
        .assert_same();
}
#[test]
fn cross() {
    Diff::new(entry!(0x0063_0df0, water::cross(u32, u32, u32)))
        .arithmetic()
        .run()
        .assert_same();
}
#[test]
fn offset_vector() {
    Diff::new(entry!(
        0x0063_0d90,
        water::offset_vector(u32, u32, u32, u32)
    ))
    .inputs(&[Input::Of(FLOATS), Input::Of(&[0, 4, 16, 32, 48])])
    .setup(|e, c| {
        let mut args = vectors(e, c.word(0), c.word(1));
        args.push(args[1] + 32);
        args
    })
    .run()
    .assert_same();
}

const LANES: &[u32] = &[0, 1, 2, 3, 4, u32::MAX];
#[test]
fn broadcast() {
    Diff::new(entry!(0x0063_0ed0, water::broadcast(u32, u32)))
        .inputs(&[Input::Of(LANES)])
        .setup(|e, c| vec![vectors(e, 0x7f80_1111, 0)[0], c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn broadcast_from() {
    Diff::new(entry!(0x0063_0fa0, water::broadcast_from(u32, u32, u32)))
        .inputs(&[Input::Of(LANES), Input::Of(&[0, 4, 16])])
        .setup(|e, c| {
            let args = vectors(e, 0x7f80_1111, c.word(1));
            vec![args[0], args[1], c.word(0)]
        })
        .run()
        .assert_same();
}

fn marked_block(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(64);
    for offset in (0..64).step_by(4) {
        e.mem.set_u32(base + offset, 0xdead_0000 + offset);
    }
    base
}
fn deleted(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + 28, 0xfeed_1234);
    Ret::default()
}
fn listener_args(e: &mut Engine, flags: u32, offset: u32) -> Vec<u32> {
    let base = marked_block(e);
    let table = marked_block(e);
    e.mem.set_u32(base + 0x18, 0);
    e.mem.set_u32(base + 0x34, 0);
    e.mem.set_u32(base + 0x0c, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.register_double(0x0063_1370, move |e, a| {
        assert_eq!(a, [base, 0, 0, 0]);
        assert_eq!(e.mem.u32(base), 0x0104_e450);
        assert_eq!(e.mem.u32(base + 0x14), 0x0104_e440);
        e.mem.set_u32(base + 0x20, table);
        Ret::default()
    });
    e.register_double(0x004e_e920, move |_, a| {
        assert_eq!(a, [base + 12]);
        Ret::default()
    });
    e.register_double(0x0040_1030, deleted);
    vec![base + offset, flags]
}

const FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_fffe];
#[test]
fn destroy_listener() {
    Diff::new(entry!(0x0062_e860, water::destroy_listener(Ptr)))
        .family(&env::ENV)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0040_1030, 0x004e_e920, 0x0063_1370])
        .setup(|e, _| vec![listener_args(e, 0, 0)[0]])
        .run()
        .assert_same();
}
#[test]
fn delete_listener() {
    Diff::new(entry!(0x0062_e750, water::delete_listener(Ptr,u32) -> Ptr))
        .family(&env::ENV)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0040_1030, 0x004e_e920, 0x0063_1370])
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, c| listener_args(e, c.word(0), 0))
        .run()
        .assert_same();
}
#[test]
fn delete_zone_listener() {
    Diff::new(entry!(0x0063_1840, water::delete_zone_listener(u32,u32) -> u32))
        .family(&env::ENV)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0040_1030, 0x004e_e920, 0x0063_1370])
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, c| listener_args(e, c.word(0), 0x14))
        .run()
        .assert_same();
}
#[test]
fn construct_collidables() {
    Diff::new(entry!(0x0063_1750, water::construct_collidables(Ptr) -> Ptr))
        .family(&engine_typed::pathing::PATHING)
        .setup(|e, _| vec![marked_block(e)])
        .run()
        .assert_same();
}

fn collidable_array(e: &mut Engine, populated: bool) -> u32 {
    let base = marked_block(e);
    let data = if populated { marked_block(e) } else { 0 };
    e.mem.set_u32(base + 4, data);
    e.mem.set_u32(base + 8, u32::from(populated));
    e.mem.set_u32(base + 12, 4);
    e.map(0x0104_e000, 4096);
    e.mem.set_u32(0x0104_e4bc + 8, 0x0f01_3120);
    e.register_double(0x0f01_3120, move |e, a| {
        assert_eq!(a, [base, data]);
        e.mem.set_u32(data, 0xfeed_4567);
        Ret::default()
    });
    e.register_double(0x0040_1030, deleted);
    base
}
#[test]
fn destroy_collidables() {
    Diff::new(entry!(0x0063_1780, water::destroy_collidables(Ptr)))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[0x0072_ba80])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![collidable_array(e, c.word(0) != 0)])
        .run()
        .assert_same();
}
#[test]
fn delete_collidables() {
    Diff::new(entry!(0x0063_17c0, water::delete_collidables(Ptr,u32) -> Ptr))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[0x0072_ba80, 0x0040_1030])
        .inputs(&[Input::Flag, Input::Of(FLAGS)])
        .setup(|e, c| vec![collidable_array(e, c.word(0) != 0), c.word(1)])
        .run()
        .assert_same();
}
#[test]
fn construct_link() {
    Diff::new(entry!(0x0063_17f0, water::construct_link(Ptr,u32) -> Ptr))
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let object = marked_block(e);
            let source = marked_block(e);
            e.register_double(0x00fd_f1c0, move |e, a| {
                assert_eq!(a, [object + 4]);
                let count = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], count);
                Ret {
                    eax: count,
                    ..Ret::default()
                }
            });
            e.mem
                .set_u32(source, if c.word(0) == 0 { 0 } else { object });
            vec![marked_block(e), source]
        })
        .run()
        .assert_same();
}

fn map_creation(e: &mut Engine, count: u32) -> Vec<u32> {
    let map = marked_block(e);
    e.register_double(0x00aa_1070, move |e, a| {
        assert_eq!(a, [count << 2]);
        if count == 7 {
            e.mem.set_u32(map + 4, 3);
        }
        marked_block(e).into_ret()
    });
    vec![map, count]
}
#[test]
fn construct_map_base() {
    Diff::new(entry!(0x0063_18b0, water::construct_map_base(Ptr,u32) -> Ptr))
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[0x00aa_1070])
        .inputs(&[Input::Of(&[0, 1, 7, 0x4000_0002])])
        .setup(|e, c| map_creation(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn construct_body_map() {
    Diff::new(entry!(0x0063_1850, water::construct_body_map(Ptr,u32) -> Ptr))
        .family(&env::ENV)
        .family(&engine_typed::crt::CRT)
        .goes_by_address(&[0x00aa_1070])
        .inputs(&[Input::Of(&[0, 1, 7, 0x4000_0002])])
        .setup(|e, c| map_creation(e, c.word(0)))
        .run()
        .assert_same();
}

fn body_map(e: &mut Engine, count: u32) -> u32 {
    let map = marked_block(e);
    let buckets = marked_block(e);
    e.mem.set_u32(map + 4, 2);
    e.mem.set_u32(map + 8, buckets);
    e.mem.set_u32(map + 12, count);
    let mut head = 0;
    for _ in 0..count {
        let node = marked_block(e);
        e.mem.set_u32(node, head);
        head = node;
    }
    e.mem.set_u32(buckets, 0);
    e.mem.set_u32(buckets + 4, head);
    e.map(0x0104_e000, 4096);
    for table in [0x0104_e4f0, 0x0104_e510] {
        e.mem.set_u32(table + 16, 0x0f01_3100);
        e.mem.set_u32(table + 24, 0x0f01_3110);
    }
    e.register(0x0f01_3100, |e, a| {
        e.mem.set_u32(a[1] + 4, e.mem.u32(a[0]));
        Ret::default()
    });
    e.register(0x0f01_3110, |e, a| {
        e.mem.set_u32(a[1] + 8, 0);
        Ret::default()
    });
    e.register_double(0x00aa_10f0, move |e, a| {
        assert_eq!(a, [buckets]);
        assert_eq!(e.mem.u32(map + 12), 0);
        e.mem.set_u32(buckets, 0xbaad_f00d);
        Ret::default()
    });
    e.register_double(0x0040_1030, deleted);
    map
}
#[test]
fn destroy_map_base() {
    Diff::new(entry!(0x0063_1980, water::destroy_map_base(Ptr)))
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x00aa_10f0])
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| vec![body_map(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn destroy_body_map() {
    Diff::new(entry!(0x0063_1920, water::destroy_body_map(Ptr)))
        .family(&env::ENV)
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x00aa_10f0])
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| vec![body_map(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn delete_body_map() {
    Diff::new(entry!(0x0063_1880, water::delete_body_map(Ptr,u32) -> Ptr))
        .family(&env::ENV)
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x00aa_10f0, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(FLAGS)])
        .setup(|e, c| vec![body_map(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
}
#[test]
fn delete_map_base() {
    Diff::new(entry!(0x0063_19b0, water::delete_map_base(Ptr,u32) -> Ptr))
        .family(&env::ENV)
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x00aa_10f0, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(FLAGS)])
        .setup(|e, c| vec![body_map(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
}

fn exp_input(e: &mut Engine, bits: u32) -> Vec<u32> {
    e.register_double(0x00ec_ae30, |_, a| {
        let input = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        Ret {
            st0: input.exp(),
            ..Ret::default()
        }
    });
    vec![bits]
}

#[test]
fn exp_single() {
    Diff::new(entry!(0x0063_0ac0, water::exp_single(f32) -> f32))
        .goes_by_address(&[0x00ec_ae30])
        .inputs(&[Input::F32])
        .setup(|e, c| exp_input(e, c.f32(0).to_bits()))
        .run()
        .assert_same();
}

#[test]
fn decay_factor() {
    Diff::new(entry!(0x0063_0aa0, water::decay_factor(f32) -> f32))
        .family(&env::ENV)
        .goes_by_address(&[0x00ec_ae30])
        .inputs(&[Input::F32])
        .setup(|e, c| exp_input(e, c.f32(0).to_bits()))
        .run()
        .assert_same();
}

#[test]
fn motion_position() {
    Diff::new(entry!(0x0063_10e0, water::motion_position(u32) -> u32))
        .family(&engine_typed::ai::AI)
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn body_position() {
    Diff::new(entry!(0x0063_10c0, water::body_position(u32) -> u32))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::ai::AI)
        .inputs(&[Input::Word])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();
}

fn force_args(e: &mut Engine, bits: u32, at_point: bool) -> Vec<u32> {
    let body = e.mem.alloc(0x200);
    let motion = body + 0xe0;
    let vtable = e.mem.alloc(0x60);
    let force = marked_block(e);
    let point = marked_block(e);
    e.mem.set_u32(motion, vtable);
    e.mem
        .set_u32(vtable + if at_point { 0x58 } else { 0x5c }, 0x0f01_3130);
    e.register_double(0x00c9_c1d0, move |e, a| {
        assert_eq!(a, [body]);
        e.mem.set_u32(body, 1);
        Ret::default()
    });
    e.register_double(0x0f01_3130, move |e, a| {
        assert_eq!(e.mem.u32(body), 1);
        assert_eq!(a[0], motion);
        for (i, &word) in a.iter().enumerate() {
            e.mem.set_u32(body + 4 * i as u32, word);
        }
        Ret::default()
    });
    let mut args = vec![body, bits, force];
    if at_point {
        args.push(point);
    }
    args
}

#[test]
fn apply_force() {
    Diff::new(entry!(0x0063_1100, water::apply_force(u32, f32, u32)))
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x00c9_c1d0])
        .inputs(&[Input::Of(FLOATS)])
        .setup(|e, c| force_args(e, c.word(0), false))
        .run()
        .assert_same();
}

#[test]
fn apply_force_at_point() {
    Diff::new(entry!(
        0x0063_1140,
        water::apply_force_at_point(u32, f32, u32, u32)
    ))
    .family(&engine_typed::dispatch::DISPATCH)
    .goes_by_address(&[0x00c9_c1d0])
    .inputs(&[Input::Of(FLOATS)])
    .setup(|e, c| force_args(e, c.word(0), true))
    .run()
    .assert_same();
}

fn holder_args(e: &mut Engine, path: u32) -> Vec<u32> {
    let reference = marked_block(e);
    let cell = marked_block(e);
    let world = marked_block(e);
    let holder = marked_block(e);
    // The cell pointer is at +0x40, so reserve the full reference separately.
    let object = e.mem.alloc(0x48);
    e.mem
        .set_u32(object + 0x40, if path < 2 { 0 } else { cell });
    e.register_double(0x0045_43c0, move |_, args| {
        assert_eq!(args, [cell]);
        Ret {
            eax: if path == 2 { 0 } else { world },
            ..Ret::default()
        }
    });
    e.register(0x0059_bb30, |e, args| Ret {
        eax: e.mem.u32(args[0]),
        ..Ret::default()
    });
    e.mem.set_u32(world, if path == 3 { 0 } else { holder });
    e.register_double(0x0057_6830, move |_, args| {
        assert_eq!(args, [holder + 0x14, object]);
        Ret {
            eax: reference,
            ..Ret::default()
        }
    });
    vec![if path == 0 { 0 } else { object }]
}

#[test]
fn water_holder() {
    Diff::new(entry!(0x0062_fec0, water::water_holder(u32) -> u32))
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .goes_by_address(&[0x0045_43c0])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| holder_args(e, c.word(0)))
        .goes_by_address(&[0x0059_bb30])
        .run()
        .assert_same();
}

#[test]
fn water_entry() {
    Diff::new(entry!(0x0062_fe80, water::water_entry(u32) -> u32))
        .family(&env::ENV)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .goes_by_address(&[0x0045_43c0, 0x0057_6830])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| holder_args(e, c.word(0)))
        .goes_by_address(&[0x0059_bb30])
        .run()
        .assert_same();
}

#[test]
fn scale_buoyancy() {
    Diff::new(entry!(0x0063_0ae0, water::scale_buoyancy(u32, u32, u32)))
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(FLOATS), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let vector = marked_block(e);
            let scalar = marked_block(e);
            e.mem.set_u32(scalar, c.word(0));
            for (i, x) in [0.37f32, -2.25, 0.0, 1.0].into_iter().enumerate() {
                e.mem.set_f32(vector + 4 * i as u32, x);
            }
            let out = match c.word(1) {
                0 => vector,
                1 => scalar,
                2 => vector + 4,
                _ => marked_block(e),
            };
            vec![out, scalar, vector]
        })
        .run()
        .assert_same();
}

#[test]
fn water_sign() {
    Diff::new(entry!(0x0063_1070, water::water_sign(f32) -> f32))
        .inputs(&[Input::Of(FLOATS), Input::Of(&[0xbf80_0000, 0xc020_0000])])
        .setup(|e, c| {
            e.map(0x0101_2000, 4096);
            e.mem.set_f64(0x0101_2060, 0.0);
            e.mem.set_u32(0x0101_2054, c.word(1));
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

fn length_args(e: &mut Engine, bits: u32, mode: u32) -> Vec<u32> {
    let vector = marked_block(e);
    let out = if mode == 0 { vector } else { marked_block(e) };
    let alternate = marked_block(e);
    e.register_double(0x0062_b0a0, move |e, a| {
        assert_eq!((a[0], a[2]), (vector, vector));
        let product = if mode == 2 { alternate } else { a[1] };
        for (i, word) in [bits, 0x8000_0000, 0x7f80_1234, 0x4080_0000]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(product + i as u32 * 4, word);
        }
        Ret {
            eax: product,
            ..Ret::default()
        }
    });
    vec![vector, out]
}

#[test]
fn squared_length() {
    Diff::new(entry!(0x0063_0100,water::squared_length(u32,u32)->u32))
        .goes_by_address(&[0x0062_b0a0])
        .inputs(&[Input::Of(FLOATS), Input::Of(&[0, 1, 2])])
        .setup(|e, c| length_args(e, c.word(0), c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn vector_length() {
    Diff::new(entry!(0x0063_0b40,water::vector_length(u32,u32)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0062_b0a0])
        .inputs(&[Input::Of(FLOATS), Input::Of(&[0, 1, 2])])
        .setup(|e, c| length_args(e, c.word(0), c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn rotate_buoyancy() {
    Diff::new(entry!(0x0063_0bb0, water::rotate_buoyancy(u32, u32, u32)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&env::ENV)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(FLOATS), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let rotation = marked_block(e);
            let vector = marked_block(e);
            let out = match c.word(1) {
                0 => rotation,
                1 => vector,
                _ => marked_block(e),
            };
            e.map(0x010c_7000, 4096);
            for (i, x) in [0.25f32, -0.5, 0.375, 0.75].into_iter().enumerate() {
                let offset = i as u32 * 4;
                e.mem.set_f32(0x010c_71e0 + offset, 0.5);
                e.mem.set_f32(rotation + offset, x);
                e.mem.set_f32(vector + offset, 2.0 - x);
            }
            e.mem.set_u32(vector + 4, c.word(0));
            e.register_double(0x0062_b0a0, move |e, a| {
                assert_eq!((a[0], a[2]), (rotation, vector));
                e.mem.set_f32(a[1], -0.625);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            vec![out, rotation, vector]
        })
        .run()
        .assert_same();
}

#[test]
fn listener_enabled() {
    Diff::new(entry!(0x0062_f2f0,water::listener_enabled(Ptr)->u8))
        .inputs(&[Input::Of(&[0, 1, 2, 0xff])])
        .setup(|e, c| {
            let listener = marked_block(e);
            e.mem.set_u8(listener + 8, c.word(0) as u8);
            vec![listener]
        })
        .run()
        .assert_same();
}

#[test]
fn water_body() {
    Diff::new(entry!(0x0062_f320,water::water_body(Ptr,Ptr)->u32))
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .goes_by_address(&[0x004b_5a80, 0x0065_3270, 0x0051_7630, 0x0043_b4f0])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 29, 30]),
        ])
        .setup(|e, c| {
            let entity = marked_block(e);
            let body = marked_block(e);
            let path = c.word(0);
            let object = if path == 0 { 0 } else { marked_block(e) };
            let layer = c.word(1);
            e.register_double(0x004b_5a80, move |_, a| {
                assert_eq!(a, [entity]);
                Ret {
                    eax: body,
                    ..Ret::default()
                }
            });
            e.register_double(0x0065_3270, move |_, a| {
                assert_eq!(a, [0x0126_81c0, body]);
                Ret {
                    eax: object,
                    ..Ret::default()
                }
            });
            e.register_double(0x0051_7630, move |_, a| {
                assert_eq!(a, [object]);
                Ret {
                    eax: if path == 1 { 5 } else { 4 },
                    ..Ret::default()
                }
            });
            e.register_double(0x0043_b4f0, move |e, a| {
                assert_eq!(path, 2);
                assert_eq!(a[0], object);
                e.mem.set_u32(a[1], 0xff00 | layer);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            vec![marked_block(e), entity]
        })
        .run()
        .assert_same();
}

fn entity_args(e: &mut Engine, present: u32, operation: u32) -> Vec<u32> {
    let listener = marked_block(e);
    let collidable = marked_block(e);
    let entity = if present == 0 {
        0
    } else {
        let ptr = marked_block(e);
        e.mem.set_u32(ptr + 4, 3);
        ptr
    };
    for (address, before, after) in [(0x00fd_f1c0, 3, 4), (0x00fd_f1c4, 4, 3)] {
        e.register_double(address, move |e, a| {
            assert_ne!(entity, 0);
            assert_eq!(a, [entity + 4]);
            assert_eq!(e.mem.u32(a[0]), before);
            e.mem.set_u32(a[0], after);
            Ret {
                eax: after,
                ..Ret::default()
            }
        });
    }
    e.register_double(0x004b_59f0, move |_, a| {
        assert_eq!(a, [collidable]);
        Ret {
            eax: entity,
            ..Ret::default()
        }
    });
    e.register_double(operation, move |e, a| {
        assert_eq!(a[0], listener + 12);
        assert_eq!(e.mem.u32(a[1]), entity);
        if entity != 0 {
            assert_eq!(e.mem.u32(entity + 4), 4);
        }
        e.mem.set_u32(a[0], entity);
        Ret::default()
    });
    vec![listener, collidable, 0x1234_abcd]
}

#[test]
fn enter_water() {
    Diff::new(entry!(0x0062_f5b0,water::enter_water(Ptr,Ptr,u32)->bool))
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x004b_59f0, 0x0063_1540])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| entity_args(e, c.word(0), 0x0063_1540))
        .run()
        .assert_same();
}

#[test]
fn leave_water() {
    Diff::new(entry!(0x0062_f630,water::leave_water(Ptr,Ptr,u32)->bool))
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x004b_59f0, 0x0063_1620])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| entity_args(e, c.word(0), 0x0063_1620))
        .run()
        .assert_same();
}

fn allocation_args(e: &mut Engine, width: u32, path: u32) -> Vec<u32> {
    e.map(0x011c_6000, 4096);
    e.map(0x011c_c000, 4096);
    e.mem.set_u32(0x011c_63d0, width);
    let listener = marked_block(e);
    let table = marked_block(e);
    let count = e.mem.alloc(4);
    e.mem.set_u32(count, 0);
    e.mem
        .set_u32(0x011c_c54c, if path == 1 { listener } else { 0 });
    e.register_double(0x0040_1000, move |e, a| {
        assert_ne!(path, 1);
        let n = e.mem.u32(count);
        e.mem.set_u32(count, n + 1);
        let eax = if path != 0 && n == 0 {
            assert_eq!(a, [64]);
            if path == 2 {
                0
            } else {
                listener
            }
        } else {
            assert_eq!(a, [width.wrapping_mul(width).saturating_mul(4)]);
            if path == 3 {
                0
            } else {
                table
            }
        };
        Ret {
            eax,
            ..Ret::default()
        }
    });
    if path == 0 {
        vec![listener]
    } else {
        vec![]
    }
}

#[test]
fn construct_listener() {
    Diff::new(entry!(0x0062_e780,water::construct_listener(Ptr)->Ptr))
        .family(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::multibound::MULTIBOUND)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 5, 0x8000, 0x10000, 0x10001])])
        .setup(|e, c| allocation_args(e, c.word(0), 0))
        .run()
        .assert_same();
}

#[test]
fn water_listener() {
    Diff::new(entry!(0x0062_f3d0,water::water_listener()->u32))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::multibound::MULTIBOUND)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[1, 2, 3, 4])])
        .setup(|e, c| allocation_args(e, 5, c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn refresh_levels() {
    Diff::new(entry!(0x0062_f460, water::refresh_levels()))
        .family(&env::ENV)
        .family(&engine_typed::game_update::GAME_UPDATE)
        // The typed grid readers load exterior data in place.
        .ignore_calls(&[0x0054_45d0])
        .family(&engine_typed::multibound::MULTIBOUND)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0054_71e0])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(FLOATS)])
        .setup(|e, c| {
            let path = c.word(0);
            let level = c.word(1);
            for page in [0x011c_c000, 0x0101_5000, 0x0102_4000, 0x011d_e000] {
                e.map(page, 4096);
            }
            let listener = marked_block(e);
            let table = marked_block(e);
            let tes = e.mem.alloc(0xc0);
            let grid = marked_block(e);
            let slots = marked_block(e);
            e.mem.set_u32(0x011c_c54c, listener);
            e.mem.set_f32(0x0101_5f5c, -f32::MAX);
            e.mem.set_f64(0x0102_41b0, f64::from(-f32::MAX));
            e.mem.set_u32(0x011d_ea10, tes);
            e.mem
                .set_u32(listener + 0x28, if path == 0 { 0 } else { 2 });
            e.mem.set_u32(listener + 0x20, table);
            e.mem.set_u8(listener + 8, 1);
            e.mem.set_u32(tes + 8, grid);
            e.mem.set_u32(tes + 0xb8, u32::from(path == 1));
            e.mem.set_u32(grid + 12, 2);
            e.mem.set_u32(grid + 16, slots);
            for i in 0..4 {
                let cell = e.mem.alloc(0x50);
                let data = marked_block(e);
                e.mem.set_u32(cell + 0x48, data);
                e.mem.set_i32(data, -3);
                e.mem.set_i32(data + 4, 8);
                e.mem
                    .set_u8(cell + 0x24, if path >= 3 && i != 1 { 2 } else { 0 });
                e.mem
                    .set_u32(cell, if i == 0 { level } else { 4.5f32.to_bits() });
                e.mem
                    .set_u32(slots + 4 * i, if path == 2 || i == 2 { 0 } else { cell });
            }
            e.register_double(0x0054_71e0, |e, a| Ret {
                st0: f64::from(e.mem.f32(a[0])),
                ..Ret::default()
            });
            e.map(0x011c_5000, 4096);
            e.mem.set_f32(0x011c_582c, 0.125);
            vec![]
        })
        .run()
        .assert_same();
}

fn zone_args(e: &mut Engine, path: u32) -> Vec<u32> {
    let zone = marked_block(e);
    let target = e.mem.alloc(0x60);
    let data = marked_block(e);
    let key = 0x100u32;
    let collidable = 0x9876u32;
    let size = match path {
        2 | 3 => 1,
        4 => 2,
        _ => 0,
    };
    e.mem
        .set_u32(zone + 0x14, if path == 0 || path == 5 { 0 } else { target });
    e.mem.set_u32(target + 0x54, data);
    e.mem.set_u32(target + 0x58, size);
    e.mem.set_u32(target + 0x5c, 4);
    e.mem
        .set_u32(data, if path == 3 { collidable } else { 0x2222 });
    e.mem.set_u32(data + 4, collidable);
    e.register_double(0x0057_b730, move |_, a| {
        assert_eq!(a, [zone, key]);
        Ret {
            eax: if path == 1 { 0 } else { target },
            ..Ret::default()
        }
    });
    let fresh = e.mem.alloc(0x60);
    e.register_double(0x0055_3300, move |_, a| {
        assert_eq!(a, [0x60]);
        Ret {
            eax: if path == 5 { 0 } else { fresh },
            ..Ret::default()
        }
    });
    e.register_double(0x007c_b2e0, move |e, a| {
        assert_eq!(e.mem.u32(a[1]), collidable);
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count + 1);
        Ret {
            eax: count,
            ..Ret::default()
        }
    });
    e.register_double(0x009a_4320, move |e, a| {
        assert_eq!(a, [target + 0x50, size - 1, 1]);
        e.mem.set_u32(target + 0x58, size - 1);
        Ret::default()
    });
    e.register_double(0x0061_ff30, move |e, a| {
        assert_eq!(a, [zone, target]);
        e.mem.set_u32(zone + 0x14, 0);
        Ret::default()
    });
    vec![zone, key, collidable]
}

#[test]
fn construct_target() {
    Diff::new(entry!(0x0062_e590,water::construct_target(Ptr,u32,u32)->Ptr))
        .family(&env::ENV)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .goes_by_address(&[0x007c_b2e0])
        .setup(|e, _| {
            let mut args = zone_args(e, 0);
            args[0] = e.mem.alloc(0x60);
            args
        })
        .run()
        .assert_same();
}

#[test]
fn add_water_target() {
    Diff::new(entry!(0x0062_e3d0,water::add_water_target(Ptr,u32,u32,u32)->u32))
        .family(&env::ENV)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::dispatch::DISPATCH)
        // array_find compares words in place for this comparator.
        .ignore_calls(&[0x009a_3830])
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::ai::AI)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .expect_stops(|c| c.word(0) == 5)
        .setup(|e, c| {
            let mut args = zone_args(e, c.word(0));
            args.push(0x90);
            args
        })
        .run()
        .assert_same();
}

#[test]
fn remove_water_target() {
    Diff::new(entry!(
        0x0062_e500,
        water::remove_water_target(Ptr, u32, u32)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&engine_typed::dispatch::DISPATCH)
    // array_find compares words in place for this comparator.
    .ignore_calls(&[0x009a_3830])
    .goes_by_address(&[0x0057_b730, 0x009a_4320, 0x0061_ff30])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 6])])
    .setup(|e, c| zone_args(e, c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn set_cell_level() {
    Diff::new(entry!(
        0x0062_e710,
        water::set_cell_level(Ptr, f32, u32, u32)
    ))
    .family(&engine_typed::dispatch::DISPATCH)
    .inputs(&[Input::Of(FLOATS), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let listener = marked_block(e);
        let table = marked_block(e);
        e.map(0x011c_5000, 4096);
        e.mem.set_f32(0x011c_582c, 0.125);
        e.mem.set_u32(listener + 0x20, table);
        e.mem.set_u32(listener + 0x28, 3);
        let (column, row) = match c.word(1) {
            0 => (1, 2),
            1 => (u32::MAX, 1),
            _ => (1, 0x4000_0000),
        };
        vec![listener, c.word(0), column, row]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_single_cell_listener() {
    Diff::new(entry!(0x0062_e630,water::construct_single_cell_listener(Ptr,f32)->Ptr))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::interface::INTERFACE)
        .family(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(FLOATS), Input::Of(&[0, 1])])
        .expect_stops(|c| c.word(1) == 0)
        .setup(|e, c| {
            e.map(0x011c_5000, 4096);
            e.mem.set_f32(0x011c_582c, 0.375);
            let table = if c.word(1) == 0 { 0 } else { marked_block(e) };
            e.register_double(0x0040_1000, move |_, a| {
                assert_eq!(a, [4]);
                Ret {
                    eax: table,
                    ..Ret::default()
                }
            });
            vec![marked_block(e), c.word(0)]
        })
        .run()
        .assert_same();
}
