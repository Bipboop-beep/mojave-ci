use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::magic::{records, MAGIC};

#[test]
fn object_from_004039a0() {
    Diff::new(entry!(0x0040_39a0, records::get_bs_string_t_s_max_len(Ptr) -> u32))
        .family(&MAGIC)
        .with_object(1, 0, 6, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4d30, records::get_setting_collection_map_p_handle(Ptr) -> bool))
        .family(&MAGIC)
        .with_object(1, 0, 0x108, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2810, records::bs_temp_effect_initialize(Ptr)))
        .family(&MAGIC)
        .with_object(1, 0, 0x14, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0081_bc50,
        records::magic_hit_effect_clear_target(Ptr)
    ))
    .family(&MAGIC)
    .with_object(1, 0, 0x1c, false)
    .run()
    .assert_same();
}
