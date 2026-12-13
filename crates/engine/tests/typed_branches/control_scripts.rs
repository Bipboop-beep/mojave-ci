use super::*;
use engine_typed::scripts::{control, SCRIPTS};

#[test]
fn conditions_from_005cedf0() {
    Diff::new(entry!(0x005c_edf0, control::open_race_sex_menu() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Bits(1)),
                    Set8(ThreadLocal(0x268), Zero),
                    Answer(0x0070_5870, &[Sample(2)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_ea3c), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Bits(1)),
                    Set8(ThreadLocal(0x268), Bits(1)),
                    Answer(0x0070_5870, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_9ff0, control::delete_coordinate_blocks(Ptr, u32) -> Ptr))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(3)]),
                    Region(0, 4),
                    Prefix(0, 4),
                    Answer(0x00ec_5fce, &[Sample(3)]),
                    Answer(0x0040_1030, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(1)]),
                    Answer(0x0044_9680, &[Sample(5)]),
                    Answer(0x0040_1030, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 4),
                    Prefix(0, 4),
                    Answer(0x00ec_5fce, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Zero]),
                    Answer(0x0044_9680, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_005dbf70() {
    Diff::new(entry!(
        0x005d_bf70,
        control::interpolate_vectors(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2), At(3)]),
            Region(3, WORD),
            Set32(Member(3, 0), Sample(3)),
            Region(2, 0x10),
            Region(1, 0x10),
            Region(0, 0x10),
            Set32(Global(0x010e_c7f0), Sample(5)),
            Set32(Global(0x010e_c7f4), Sample(9)),
            Set32(Global(0x010e_c7f8), Sample(13)),
            Set32(Global(0x010e_c7fc), Sample(17)),
        ]],
        true,
    )
    .goes_by_address(&[0x0056_1240])
    .run()
    .assert_same();
}

#[test]
fn queries_from_005dc460() {
    Diff::new(entry!(0x005d_c460, control::log_f32(f32) -> f32))
        .family(&SCRIPTS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00ec_a920, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn interpolation_reads_both_vectors_with_a_nonzero_weight() {
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    const LANES: u32 = 4;
    const WEIGHTS: &[u32] = &[0.25f32.to_bits(), 0.75f32.to_bits()];
    const VECTOR_BYTES: u32 = LANES * WORD;
    Diff::new(entry!(
        0x005d_bf70,
        control::interpolate_vectors(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&SCRIPTS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(WEIGHTS)])
    .setup(|e, c| {
        let output = e.mem.alloc(VECTOR_BYTES);
        let a = e.mem.alloc(VECTOR_BYTES);
        let b = e.mem.alloc(VECTOR_BYTES);
        let weight = e.mem.alloc(WORD);
        e.mem.set_u32(weight, c.word(0));
        e.map(VECTOR_ONES, VECTOR_BYTES);
        for (lane, value) in (0..LANES).zip([1.0f32, 3.0, -2.0, 4.0]) {
            let offset = WORD * lane;
            e.mem.set_f32(VECTOR_ONES + offset, 1.0);
            e.mem.set_f32(a + offset, value);
            e.mem.set_f32(b + offset, 10.0 - value);
        }
        vec![output, a, b, weight]
    })
    .goes_by_address(&[0x0056_1240])
    .run()
    .assert_same();
}

#[test]
fn log_rounds_an_inexact_double_to_a_float() {
    const LOG: u32 = 0x00ec_a920;
    const ARGUMENTS: &[u32] = &[0.5f32.to_bits(), 2.0f32.to_bits()];
    Diff::new(entry!(0x005d_c460, control::log_f32(f32) -> f32))
        .family(&SCRIPTS)
        .goes_by_address(&[LOG])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(ARGUMENTS)])
        .setup(|e, c| {
            let sign = if f32::from_bits(c.word(0)) < 1.0 {
                -1.0
            } else {
                1.0
            };
            let st0 = sign * (1.0 + 0.75 * f64::from(f32::EPSILON));
            e.register_double(LOG, move |_, _| Ret {
                st0,
                ..Ret::default()
            });
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn thread_local_slot_uses_the_mapped_object_and_tracks_its_word() {
    const SLOT: u32 = WORD;
    const OFFSET: u32 = 0x268;
    const ANSWER: u32 = 17;
    let mut e = Engine::new_untyped_for_test();
    let tls = e.tls();
    let steps = [SlotAt(ThreadLocal(OFFSET), 1, SLOT, &[Bits(ANSWER)])];
    assert_eq!(regions(&mut e, &steps, 0, tls), [(tls + OFFSET, WORD)]);
    world(&mut e, &steps, 0);
    assert_eq!(e.vcall(tls + OFFSET, SLOT, &[]).u32(), ANSWER);
}
