//! Compare inertia tensor scaling and the mass passed to the matrix routine.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::inertia_tensor::hkpinertiatensorcomputer_numeric;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn record(e: &mut Engine, mass: f32) -> u32 {
    let at = e.mem.alloc(0x50);
    e.mem.set_f32(at + 4, mass);
    for lane in 0..16 {
        e.mem.set_f32(at + 0x10 + 4 * lane, lane as f32 - 5.5);
    }
    at
}
#[test]
fn rows_are_copied_and_scaled_by_the_mass_ratio() {
    Diff::new(entry!(
        0x00ce_bdf0,
        hkpinertiatensorcomputer_numeric::rows_are_copied_and_scaled_by_the_mass_ratio(
            Ptr, f32, Ptr
        )
    ))
    .control_words(ROUNDING_BY_THREAD)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[
        Input::F32,
        Input::Of(&[0x4000_0000, 0, 0xc040_0000, 0x406c_cccd]),
    ])
    .setup(|e, c| {
        let source = record(e, f32::from_bits(c.word(1)));
        let block = e.mem.alloc(0xa0);
        args![source, c.f32(0), block].to_vec()
    })
    .goes_by_address(&[0x00cd_4c70])
    .run()
    .assert_same();
}

#[test]
fn scaling_a_record_scales_its_mass_and_rows() {
    Diff::new(entry!(
        0x00ce_bfd0,
        hkpinertiatensorcomputer_numeric::scaling_a_record_scales_its_mass_and_rows(Ptr, f32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[
        Input::F32,
        Input::Of(&[0x4000_0000, 0, 0xc040_0000, 0x406c_cccd]),
    ])
    .setup(|e, c| {
        let record = record(e, f32::from_bits(c.word(1)));
        args![record, c.f32(0)].to_vec()
    })
    .goes_by_address(&[0x00cd_4c70])
    .run()
    .assert_same();
}

#[test]
fn a_record_is_given_a_new_mass_and_its_rows() {
    Diff::new(entry!(
        0x00ce_cc90,
        hkpinertiatensorcomputer_numeric::a_record_is_given_a_new_mass_and_its_rows(Ptr, f32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .allow_nan_payloads()
    .max_calls(2000)
    .inputs(&[
        Input::F32,
        Input::Of(&[0x4000_0000, 0, 0xc040_0000, 0x406c_cccd]),
    ])
    .setup(|e, c| {
        let record = record(e, f32::from_bits(c.word(1)));
        args![record, c.f32(0)].to_vec()
    })
    .goes_by_address(&[0x00cd_4c70])
    .run()
    .assert_same();
}
