//! Havok streams and strings functions in FalloutNV.exe 1.4.0.525.
use self::formatting_text_replace::{append_six_strings, format_into_array, format_string_buffer};
use engine_core::prelude::*;
pub mod formatting_text_replace;
pub mod hkstopwatch_dispatch;
pub mod hkstopwatch_sdk;
pub mod hkstreamreader_sdk;
pub mod hkstreamstatisticscollector_scene;
pub mod hkstring_dispatch;
pub mod hkstring_geometry;
pub mod hkstring_sdk;
pub mod hkstringbuf_dispatch;
pub mod hkstringbuf_object;
pub mod hkstringbuf_record;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
(0x00cb_0f60, format_into_array as AbiFn),
entry!(0x00cb_0fa0,hkstring_dispatch::hk_string_str_cmp(Ptr, Ptr) -> i32),
entry!(0x00cb_0fe0,hkstring_sdk::hk_string_str_casecmp(u32, u32) -> i32),
entry!(0x00cb_10d0,hkstring_dispatch::hk_string_str_len(Ptr) -> i32),
entry!(0x00cb_1290,hkstring_geometry::hk_string_mem_cmp(Ptr, Ptr, u32) -> i32),
entry!(0x00cb_14f0,hkstreamreader_sdk::hk_stream_reader_skip(Ptr, i32) -> i32),
entry!(0x00cb_1550,hkstreamreader_sdk::answers_minus_one_when_nothing_was_read(Ptr) -> i32),
entry!(0x00d6_0550,hkstopwatch_sdk::hk_stopwatch_divide64(u64, u64) -> f32),
entry!(0x00d6_0570,hkstopwatch_sdk::hk_stopwatch_get_tick_counter() -> u64),
entry!(0x00d6_0580,hkstopwatch_dispatch::hk_stopwatch_get_ticks_per_second() -> u64),
entry!(0x00d6_1a50,hkstringbuf_record::hk_string_buf_hk_string_buf(Ptr<HkStringBuf>, Ptr) -> Ptr<HkStringBuf>),
entry!(0x00d6_1b80,hkstringbuf_record::copy_constructor_allocates_a_block_for_a_large_buffer(Ptr<HkStringBuf>, Ptr<HkStringBuf>) -> Ptr<HkStringBuf>),
entry!(0x00d6_1c10,hkstringbuf_dispatch::hk_string_buf_operator_assign(Ptr<HkStringBuf>, Ptr) -> Ptr<HkStringBuf>),
entry!(0x00d6_1cc0,hkstringbuf_object::reserves_one_byte_only_for_a_zero_capacity(Ptr<HkStringBuf>)),
(0x00d6_1d00, format_string_buffer as AbiFn),
(0x00d6_1e30, append_six_strings as AbiFn),
entry!(0x00dd_f070,hkstreamstatisticscollector_scene::new_node(Ptr, Ptr, Ptr, i32, i32) -> Ptr),
entry!(0x00dd_f170,hkstreamstatisticscollector_scene::hk_stream_statistics_collector_hk_stream_statistics_collector(Ptr<HkStreamStatisticsCollector>, u32, i32) -> Ptr<HkStreamStatisticsCollector>),
entry!(0x00dd_f2a0,hkstreamstatisticscollector_scene::copies_and_swaps_the_header_numbers(Ptr<HkStreamStatisticsCollector>, Ptr, i32, u8)),
entry!(0x00dd_f370,hkstreamstatisticscollector_scene::new_command(Ptr, i32) -> u32),
entry!(0x00dd_f420,hkstreamstatisticscollector_scene::hk_stream_statistics_collector_start_object(Ptr<HkStreamStatisticsCollector>, Ptr, u32, i32)),
entry!(0x00dd_f4d0,hkstreamstatisticscollector_scene::hk_stream_statistics_collector_add_chunk(Ptr<HkStreamStatisticsCollector>, u32, Ptr, u32, u32, i32)),
entry!(0x00dd_f5a0,hkstreamstatisticscollector_scene::hk_stream_statistics_collector_push_dir(Ptr<HkStreamStatisticsCollector>, Ptr)),
entry!(0x00dd_f680,hkstreamstatisticscollector_scene::sum_nodes(Ptr, Ptr)),
entry!(0x00dd_f740,hkstreamstatisticscollector_scene::hk_stream_statistics_collector_make_tree(Ptr<HkStreamStatisticsCollector>, Ptr, Ptr)),
entry!(0x00dd_f970,hkstreamstatisticscollector_scene::hk_stream_statistics_collector_write_statistics(Ptr<HkStreamStatisticsCollector>, u32, u32)),
entry!(0x00dd_fa10,hkstreamstatisticscollector_scene::hk_stream_statistics_collector_add_referenced_object(Ptr<HkStreamStatisticsCollector>, Ptr, Ptr, u8)),
entry!(0x00dd_fab0,hkstreamstatisticscollector_scene::hk_stream_statistics_collector_add_object(Ptr<HkStreamStatisticsCollector>, Ptr, Ptr, Ptr, u8)),
]
}

crate::image! {
    pub struct HkStreamStatisticsCollector / HkStreamStatisticsCollectorImage: 0x2c {
        0x0 reserved_0: [u8; 20],
        0x14 m_data: Ptr = u32,
        0x18 m_size: i32,
        0x1C m_capacityAndFlags: u32,
        0x20 m_mapElem: u32,
        0x24 m_mapNumElems: u32,
        0x28 m_mapHashMod: i32,
    }
}

crate::image! {
    pub struct HkStringBuf / HkStringBufImage: 0x8c {
        0x00 m_data: Ptr = u32,
        0x04 m_size: i32,
        0x08 m_capacityAndFlags: u32,
        0xc reserved_c: [u8; 128],
    }
}
