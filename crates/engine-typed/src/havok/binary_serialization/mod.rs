//! Havok binary serialization in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkbasesystem_group;
pub mod hkbasetypes_geometry;
pub mod hkbinarypackfilewriter_dispatch;
pub mod hkbinarypackfilewriter_group;
pub mod hkbinarypackfilewriter_link;
pub mod hkbinarypackfilewriter_sdk;
pub mod hkbinarytagfilereader_geometry;
pub mod hkbinarytagfilereader_link;
pub mod hkbinarytagfilereader_numeric;
pub mod hkbinarytagfilereader_query;
pub mod hkbinarytagfilewriter_agent;
pub mod hkbinarytagfilewriter_callback;
pub mod hkbinarytagfilewriter_dispatch;
pub mod hkbinarytagfilewriter_geometry;
pub mod hkbinarytagfilewriter_link;
pub mod hkbinarytagfilewriter_monitoring;
pub mod hkbinarytagfilewriter_streaming;
pub mod hkbinarytagfilewriter_traversal;
pub mod hkbsdsocket_link;
pub mod hkbsdsocket_sdk;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00ca_9360,hkbasetypes_geometry::hk_ufloat8_operator_assign(u32, u32) -> u32),
entry!(0x00cb_b960,hkbasesystem_group::processors(u32)),
entry!(0x00cb_b9f0,hkbasesystem_group::creating_the_singletons_retries_the_failed_ones_and_relinks_them_at_the_end()),
entry!(0x00cb_bbd0,hkbasesystem_group::releasing_the_singletons_walks_the_nodes_from_the_last_and_clears_the_slots()),
entry!(0x00cb_bcb0,hkbasesystem_group::shutdown_does_nothing_unless_started() -> u32),
entry!(0x00cb_bd20,hkbasesystem_group::hk_native_file_system_list_directory(u32, u32, u32) -> u32),
entry!(0x00cb_bd80,hkbasesystem_group::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(u32) -> u32),
entry!(0x00cb_bde0,hkbasesystem_group::hk_native_file_system_open_reader(u32, u32) -> u32),
entry!(0x00cb_bee0,hkbasesystem_group::hk_native_file_system_open_writer(u32, u32) -> u32),
entry!(0x00da_2ec0,hkbsdsocket_link::hk_bsd_socket_connect(Ptr, u32, u32) -> u32),
entry!(0x00da_2ff0,hkbsdsocket_sdk::hk_bsd_network_init()),
entry!(0x00da_3230,hkbsdsocket_link::hk_bsd_socket_poll_for_new_client(Ptr) -> Ptr),
entry!(0x00db_c7a0,hkbinarypackfilewriter_link::fill_section_tags(Ptr, u32)),
entry!(0x00db_c860,hkbinarypackfilewriter_group::save_file_header(u32, u32, u32, u32)),
entry!(0x00db_c960,hkbinarypackfilewriter_link::do_deferred_writes(Ptr, u32, u32)),
entry!(0x00db_cdd0,hkbinarypackfilewriter_link::pad_up(u32, u32)),
entry!(0x00db_cea0,hkbinarypackfilewriter_link::write_all_objects(Ptr, u32)),
entry!(0x00db_d620,hkbinarypackfilewriter_link::save(Ptr, u32, u32) -> u32),
entry!(0x00db_d820,hkbinarypackfilewriter_link::add_local(Ptr, u32, u32)),
entry!(0x00db_d870,hkbinarypackfilewriter_sdk::relocation_info_construct(Ptr) -> Ptr),
entry!(0x00db_d910,hkbinarypackfilewriter_dispatch::save_context_destructor(Ptr)),
entry!(0x00db_e790,hkbinarytagfilewriter_callback::varint_bytes(Ptr, u32, i32)),
entry!(0x00db_e810,hkbinarytagfilewriter_link::insert_grows_the_empty_table_and_replaces_equal_keys(Ptr<HkMapBase>, Ptr, u32, u32, u32)),
entry!(0x00db_e8c0,hkbinarytagfilewriter_dispatch::hk_map_base_get_with_default(Ptr<HkMapBase>, u32, u32, u32) -> u32),
entry!(0x00db_e920,hkbinarytagfilewriter_dispatch::clear_empties_every_slot_and_keeps_the_not_owned_flag(Ptr<HkMapBase>)),
entry!(0x00db_e980,hkbinarytagfilewriter_streaming::writer_worth_writing_data_object_value(Ptr, Ptr) -> u32),
entry!(0x00db_eab0,hkbinarytagfilewriter_streaming::writer_worth_writing_data_array_value(Ptr, Ptr) -> u32),
entry!(0x00db_ec60,hkbinarytagfilewriter_link::resize_moves_every_element_and_frees_the_old_table(Ptr<HkMapBase>, Ptr, i32)),
entry!(0x00db_ef20,hkbinarytagfilewriter_dispatch::writer_member_write_flags_constructor(Ptr<HkArrayBase>, i32) -> Ptr<HkArrayBase>),
entry!(0x00db_efc0,hkbinarytagfilewriter_dispatch::writer_member_write_flags_from_bytes(Ptr<HkArrayBase>, u32, i32)),
entry!(0x00db_f1a0,hkbinarytagfilewriter_agent::writer_write_class(Ptr<TagfileWriter>, Ptr) -> i32),
entry!(0x00db_f450,hkbinarytagfilewriter_agent::an_object_met_twice_is_numbered_and_then_referred_to(Ptr<TagfileWriter>, Ptr, u32)),
entry!(0x00db_f930,hkbinarytagfilewriter_monitoring::writer_write_array_items(Ptr<TagfileWriter>, Ptr, i32)),
entry!(0x00db_fef0,hkbinarytagfilewriter_geometry::writer_write_binary_value(Ptr<TagfileWriter>, Ptr, Ptr<MemberInfo>)),
entry!(0x00dc_00b0,hkbinarytagfilewriter_agent::writer_write_object(Ptr<TagfileWriter>, Ptr)),
entry!(0x00dc_03d0,hkbinarytagfilewriter_traversal::writer_listener_cache_destructor(Ptr<ListenerCache>)),
entry!(0x00dc_5bd0,hkbinarytagfilereader_query::read_int_32(u32) -> u32),
entry!(0x00dc_5c80,hkbinarytagfilereader_geometry::read_int_64(u32) -> u64),
entry!(0x00dc_5e10,hkbinarytagfilereader_link::read_bitfield(u32, i32, u32)),
entry!(0x00dc_5f30,hkbinarytagfilereader_link::reader_construct(u32, u32, u32) -> u32),
entry!(0x00dc_6020,hkbinarytagfilereader_link::reader_destruct(u32)),
entry!(0x00dc_6100,hkbinarytagfilereader_link::read_array_items(u32, u32, i32)),
entry!(0x00dc_6720,hkbinarytagfilereader_link::read_binary_value(u32, u32, u32, u32)),
entry!(0x00dc_6970,hkbinarytagfilereader_link::read_object(u32, u32, i32) -> u32),
entry!(0x00dc_6c90,hkbinarytagfilereader_link::read_class(u32) -> u32),
entry!(0x00dc_6e50,hkbinarytagfilereader_numeric::read_object_tree(u32, u32) -> u32),
]
}

crate::image! {
    pub struct StringMap / StringMapImage: 0x10 {
        0x0 reserved_0: [u8; 16],
    }
}

crate::image! {
    pub struct HkArrayBase / HkArrayBaseImage: 0xC {
        0x00 m_data: Ptr = u32,
        0x04 m_size: i32,
        0x08 m_capacityAndFlags: u32,
    }
}

crate::image! {
    pub struct HkMapBase / HkMapBaseImage: 0xC {
        0x00 m_elem: u32,
        0x04 m_numElems: u32,
        0x08 m_hashMod: i32,
    }
}

crate::image! {
    pub struct ListenerCache / ListenerCacheImage: 0x1c {
        0x00 listener: Ptr = u32,
        0x04 handles: Inline<HkMapBase> = [u8; 12],
        0x10 objects: Inline<HkArrayBase> = [u8; 12],
    }
}

crate::image! {
    pub struct MemberInfo / MemberInfoImage: 0x14 {
        0x00 name: u32,
        0x4 reserved_4: [u8; 4],
        0x08 type_word: u32,
        0x0c class: u32,
        0x10 tuple_size: u32,
    }
}

crate::image! {
    pub struct ObjectRecord / ObjectRecordImage: 0x18 {
        0x00 written: u32,
        0x04 number: i32,
        0x08 flags_offset: u32,
        0x0c references: u32,
        0x10 handle_low: u32,
        0x14 handle_high: u32,
    }
}

crate::image! {
    pub struct TagfileWriter / TagfileWriterImage: 0x74 {
        0x0 reserved_0: [u8; 16],
        0x10 strings: Inline<StringMap> = [u8; 16],
        0x20 classes: Inline<StringMap> = [u8; 16],
        0x30 next_object_number: u32,
        0x34 object_indices: Inline<HkMapBase> = [u8; 12],
        0x40 flag_bytes: Inline<HkArrayBase> = [u8; 12],
        0x4c records: Inline<HkArrayBase> = [u8; 12],
        0x58 cache: Inline<ListenerCache> = [u8; 28],
    }
}
