use super::guest_writes::{answer, compare};
use engine_typed::process::PROCESS;

#[test]
fn set_system_time_clock_stores_value_before_rollover() {
    compare(&PROCESS, 0x0096_d4b0, |e| {
        super::stand_ins(e);
        super::update_stand_ins(e);
        answer(e, 0x00ec_75b1, 0);
        answer(e, 0x00ec_7595, 1);
        e.mem.set_f32(super::CLOCK, 100_000.0);
        (
            vec![0, (100_000.0f32 + 0.015625).to_bits()],
            super::CLOCK,
            4,
        )
    });
}
