//! Inertia tensor scaling in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpinertiatensorcomputer_numeric;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00ce_bdf0,
            hkpinertiatensorcomputer_numeric::rows_are_copied_and_scaled_by_the_mass_ratio(
                Ptr, f32, Ptr
            )
        ),
        entry!(
            0x00ce_bfd0,
            hkpinertiatensorcomputer_numeric::scaling_a_record_scales_its_mass_and_rows(Ptr, f32)
        ),
        entry!(
            0x00ce_cc90,
            hkpinertiatensorcomputer_numeric::a_record_is_given_a_new_mass_and_its_rows(Ptr, f32)
        ),
    ]
}
