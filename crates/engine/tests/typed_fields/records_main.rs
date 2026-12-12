use super::check_object;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::main_unit::{records, MAIN};

#[test]
fn object_from_0070c3b0() {
    check_object(
        Diff::new(entry!(0x0070_c3b0, records::get_player_character_f_eye_height(Ptr) -> f32))
            .family(&MAIN),
        1,
        0,
        0x698,
        true,
    );
    check_object(
        Diff::new(entry!(0x0082_d660, records::get_tes_sound_i_min(Ptr) -> u8)).family(&MAIN),
        1,
        0,
        0x44,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_d680, records::get_tes_sound_i_attenuation(Ptr) -> u16))
            .family(&MAIN),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_d6c0, records::get_tes_sound_i_reverb_attenuation(Ptr) -> u16))
            .family(&MAIN),
        1,
        0,
        0x5a,
        false,
    );
}
