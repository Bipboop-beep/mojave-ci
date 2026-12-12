use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::main_unit::{records, MAIN};

#[test]
fn object_from_0070c3b0() {
    Diff::new(entry!(0x0070_c3b0, records::get_player_character_f_eye_height(Ptr) -> f32))
        .family(&MAIN)
        .with_object(1, 0, 0x698, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_d660, records::get_tes_sound_i_min(Ptr) -> u8))
        .family(&MAIN)
        .with_object(1, 0, 0x44, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_d680, records::get_tes_sound_i_attenuation(Ptr) -> u16))
        .family(&MAIN)
        .with_object(1, 0, 0x4c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_d6c0, records::get_tes_sound_i_reverb_attenuation(Ptr) -> u16))
        .family(&MAIN)
        .with_object(1, 0, 0x5a, false)
        .run()
        .assert_same();
}
