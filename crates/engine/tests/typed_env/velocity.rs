use super::*;
use env::velocity;

// Exercise the actual child array, vector conversion, limit predicate and add.
// Only the vector writer and world-facing setters are simulated.
trait VelocityCases {
    fn velocity_cases(self, angular: bool) -> Diff;
}
impl VelocityCases for Diff {
    fn velocity_cases(self, angular: bool) -> Diff {
        self.family(&env::ENV)
            // Dispatch translations call the scale, RTTI cast and angular vector helper directly.
            .translation_calls_plainly(&[0x004a_3e90, 0x0065_3290, 0x0056_0e50])
            .family(&engine_typed::dispatch::DISPATCH)
            .family(&engine_typed::forms::FORMS)
            .family(&engine_typed::collision::COLLISION)
            .family(&engine_typed::cell_refs::CELL_REFS)
            .family(&engine_typed::distant_terrain::DISTANT_TERRAIN)
            .family(&engine_core::typed::leaf::LEAVES)
            .goes_by_address(&[0x00c8_cce0, 0x0056_1690, 0x0056_17c0])
            .inputs(&[
                Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
                Input::Flag,
                Input::Of(&[0x4000_0000, 0x8000_0000, 0x7f80_0123]),
            ])
            .setup(move |e, c| {
                let mode = c.word(0);
                e.map(0x011c_5000, 4096);
                e.mem.set_f32(0x011c_582c, 0.5);
                let vector = e.mem.alloc(16);
                e.mem.set_u32(vector, c.word(2));
                e.mem.set_f32(vector + 4, -3.);
                e.mem.set_f32(vector + 8, 4.);
                e.mem.set_f32(vector + 12, 42.);
                let root = e.mem.alloc(0xb0);
                let child = e.mem.alloc(0xb0);
                let table = e.mem.alloc(16);
                let slots = e.mem.alloc(8);
                e.mem.set_u32(root, table);
                e.mem.set_u32(child, table);
                e.mem.set_u32(table + 12, 0x0f01_5300);
                e.mem.set_u32(root + 0xa0, slots);
                e.mem.set_u16(root + 0xa6, 2);
                e.mem.set_u32(slots, 0);
                e.mem.set_u32(slots + 4, child);
                e.register_double(0x0f01_5300, move |_, a| {
                    (if mode >= 5 && a[0] == root { root } else { 0 }).into_ret()
                });
                let collision = e.mem.alloc(20);
                let body = e.mem.alloc(16);
                e.mem
                    .set_u32(collision + 16, if mode == 2 { 0 } else { body });
                let entity = e.mem.alloc(0x200);
                e.mem.set_u32(body + 8, entity);
                e.mem.set_u8(entity + 0xe8, if mode == 3 { 5 } else { 6 });
                e.mem.set_u32(collision, table);
                e.mem.set_u32(table + 8, 0x0f01_5304);
                e.register_double(0x0f01_5304, |_, _| 0x0120_43f8u32.into_ret());
                e.mem.set_u32(
                    root + 0x1c,
                    if mode == 1 || mode == 5 { 0 } else { collision },
                );
                e.mem.set_u32(child + 0x1c, collision);
                e.register_double(0x004b_4d50, |e, a| {
                    assert_eq!(a[4], 0);
                    for i in 0..4 {
                        e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
                    }
                    a[0].into_ret()
                });
                let previous = entity + if angular { 0x1c0 } else { 0x1b0 };
                for offset in [0, 4, 8, 12] {
                    e.mem.set_f32(previous + offset, 1.25);
                }
                let setter = if angular { 0x0056_17c0 } else { 0x0056_1690 };
                let replace = c.word(1);
                e.register_double(setter, move |e, a| {
                    assert_eq!(a[0], body);
                    assert!(angular || mode != 3);
                    for offset in [0, 4, 8, 12] {
                        let lane = e.mem.u32(a[1] + offset);
                        e.mem.set_u32(previous + offset, lane);
                    }
                    Ret::default()
                });
                vec![if mode == 0 { 0 } else { root }, vector, replace]
            })
    }
}

#[test]
fn change_linear() {
    Diff::new(entry!(0x0062_b8d0, velocity::change_linear(Ptr, Ptr, bool)))
        .velocity_cases(false)
        .goes_by_address(&[0x004b_4d50])
        .run()
        .assert_same();
}

#[test]
fn linear_tree() {
    Diff::new(entry!(0x0062_b930, velocity::linear_tree(Ptr, Ptr, bool)))
        .velocity_cases(false)
        .goes_by_address(&[0x004b_4d50])
        .run()
        .assert_same();
}

#[test]
fn change_angular() {
    Diff::new(entry!(
        0x0062_ba80,
        velocity::change_angular(Ptr, Ptr, bool)
    ))
    .velocity_cases(true)
    .goes_by_address(&[0x004b_4d50])
    .run()
    .assert_same();
}

#[test]
fn angular_tree() {
    Diff::new(entry!(0x0062_bae0, velocity::angular_tree(Ptr, Ptr, bool)))
        .velocity_cases(true)
        .goes_by_address(&[0x004b_4d50])
        .run()
        .assert_same();
}
