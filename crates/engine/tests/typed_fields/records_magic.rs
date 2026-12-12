use super::check_object;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::magic::{records, MAGIC};

#[test]
fn object_from_004039a0() {
    check_object(
        Diff::new(entry!(0x0040_39a0, records::get_bs_string_t_s_max_len(Ptr) -> u32))
            .family(&MAGIC),
        1,
        0,
        6,
        false,
    );
    check_object(
        Diff::new(entry!(0x0040_4d30, records::get_setting_collection_map_p_handle(Ptr) -> bool))
            .family(&MAGIC),
        1,
        0,
        0x108,
        false,
    );
    check_object(
        Diff::new(entry!(0x0068_2810, records::bs_temp_effect_initialize(Ptr))).family(&MAGIC),
        1,
        0,
        0x14,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0081_bc50,
            records::magic_hit_effect_clear_target(Ptr)
        ))
        .family(&MAGIC),
        1,
        0,
        0x1c,
        false,
    );
}
