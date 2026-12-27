use super::guest_writes::{answer, compare};
use engine_typed::interface::INTERFACE;

fn fade(e: &mut engine_core::Engine, increasing: bool) -> (Vec<u32>, u32, u32) {
    for page in [0x011d_8000, 0x0101_2000, 0x011f_6000, 0x011a_c000] {
        e.map(page, 4096);
    }
    e.set_global(0x0101_2070, 1.0f64);
    e.set_global(0x011f_63a0, 1.0f32);
    e.set_global(0x011a_c3a0, 2.0f32);
    let slot = 0x011d_8828 + 28;
    e.set_global(slot + 12, 1.0f32);
    e.mem.set_u32(slot + 16, 0x4561);
    e.mem.set_u8(slot + 8, u8::from(increasing));
    e.set_global(slot + 20, if increasing { 0.875f32 } else { 0.125f32 });
    answer(e, 0x0040_4eb0, 0);
    answer(e, 0x0040_4ee0, 0);
    (vec![0, 0], slot + 20, 4)
}

#[test]
fn update_stores_opacity_before_clamping() {
    for increasing in [false, true] {
        // Check the instruction sequence independently of agreement between the two entries.
        let mut e = engine_core::Engine::new_untyped_for_test();
        let (args, opacity, size) = fade(&mut e, increasing);
        e.mem.watch(opacity, size, false);
        e.call(0x0070_11d0, &args);
        let writes = e.mem.take_watch_hits();
        let expected = if increasing {
            [1.375f32, 1.0]
        } else {
            [-0.375, 0.0]
        };
        assert_eq!(
            writes.iter().map(|hit| hit.new).collect::<Vec<_>>(),
            expected.map(|value| u64::from(value.to_bits()))
        );
        compare(&INTERFACE, 0x0070_11d0, |e| fade(e, increasing));
    }
}
