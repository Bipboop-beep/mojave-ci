//! Havok monitor analysis in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkmonitorstreamanalyzer_dispatch;
pub mod hkmonitorstreamanalyzer_geometry;
pub mod hkmonitorstreamanalyzer_monitoring;
pub mod hkmonitorstreamanalyzer_native_data;
pub mod hkmonitorstreamanalyzer_object;
pub mod hkmonitorstreamanalyzer_sdk;
pub mod hkmonitorstreamanalyzer_service;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00e0_c690,hkmonitorstreamanalyzer_dispatch::the_child_search_tries_the_hint_first_and_then_every_child(u32, u32, Ptr) -> bool),
entry!(0x00e0_cb80,hkmonitorstreamanalyzer_dispatch::the_named_child_lookup_can_fall_back_to_the_first_child(u32, u32, u8) -> u32),
entry!(0x00e0_cbe0,hkmonitorstreamanalyzer_dispatch::the_next_named_child_lookup_starts_after_the_given_child(u32, u32, u32) -> u32),
entry!(0x00e0_cc90,hkmonitorstreamanalyzer_sdk::the_color_table_finds_a_color_by_name_ignoring_case(Ptr, u32) -> u32),
entry!(0x00e0_ccf0,hkmonitorstreamanalyzer_dispatch::the_hint_clearer_zeroes_one_word_of_each_element_and_the_word_at_0x10(Ptr)),
entry!(0x00e0_cd20,hkmonitorstreamanalyzer_object::the_tag_collector_inserts_each_command_word_and_the_names_inside_commands(u32, u32, u32)),
entry!(0x00e0_d0a0,hkmonitorstreamanalyzer_dispatch::hk_monitor_stream_analyzer_node_destructor(Ptr)),
entry!(0x00e0_d100,hkmonitorstreamanalyzer_native_data::create_new_node(u32, u32, u32, u8) -> u32),
entry!(0x00e0_dd30,hkmonitorstreamanalyzer_monitoring::hk_monitor_stream_analyzer_get_timer_limits(u32, u32, u32, u32, u32)),
entry!(0x00e0_fec0,hkmonitorstreamanalyzer_geometry::hk_monitor_stream_analyzer_write_statistics_details(u32, Ptr, i32, i32, u32, u32, u8)),
entry!(0x00e1_0930,hkmonitorstreamanalyzer_service::hk_monitor_stream_analyzer_print_by_type_info_destructor(Ptr)),
]
}
