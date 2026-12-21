//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00802bf0
pub fn debugtextmanager_destruct(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_VTABLE: u32 = 0x0107_9170;
    e.mem.set_u32(this.addr(), NI_T_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0080_2c50,
        crate::main_unit::lifecycle::ni_t_map_base_destruct(e, crate::word_as(this))
    );
}

// Typed from 0082ee80
pub fn falloutaudio_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const SOUND_HANDLE_MAP_VTABLE: u32 = 0x0107_ca44;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_eee0,
        crate::main_unit::methods::falloutaudio_construct(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), SOUND_HANDLE_MAP_VTABLE);
    this
}

// Typed from 0082ef50
pub fn falloutaudio_destruct(e: &mut Engine, this: Ptr) {
    const SOUND_HANDLE_MAP_VTABLE: u32 = 0x0107_ca44;
    e.mem.set_u32(this.addr(), SOUND_HANDLE_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_efb0,
        crate::main_unit::lifecycle::falloutaudio_destruct(e, crate::word_as(this))
    );
}

// Typed from 0082f520
pub fn construct(e: &mut Engine, this: Ptr, section: u32) -> Ptr {
    e.mem.set_u32(this.addr(), section);
    let section = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1b0,
        crate::main_unit::lifecycle::invoke_enter_critical_section(
            e,
            crate::word_as(Ptr::<()>::new(section))
        )
    );
    this
}

// Typed from 0082f550
pub fn destruct(e: &mut Engine, this: Ptr) {
    let section = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(
            e,
            crate::word_as(Ptr::<()>::new(section))
        )
    );
}

// Typed from 00831fe0
pub fn query_step(e: &mut Engine, interface: Ptr, first: u32, second: u32) -> u32 {
    const STEP: u32 = 4;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0083_1eb0,
        crate::main_unit::resource_management::invoke_stream_operation(
            e,
            crate::word_as(Ptr::<()>::new(interface.addr().wrapping_sub(STEP))),
            crate::word_as(first),
            crate::word_as(second)
        )
    ))
    .u32()
}

// Typed from 00831ff0
pub fn query_step_2(e: &mut Engine, interface: Ptr) -> u32 {
    const STEP: u32 = 4;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0083_1f10,
        crate::main_unit::resource_management::forward_stream_slot_eight(
            e,
            crate::word_as(Ptr::<()>::new(interface.addr().wrapping_sub(STEP)))
        )
    ))
    .u32()
}

// Typed from 00832000
pub fn query_step_3(e: &mut Engine, interface: Ptr) -> u32 {
    const STEP: u32 = 4;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0083_1ee0,
        crate::main_unit::resource_management::forward_stream_slot_four(
            e,
            crate::word_as(Ptr::<()>::new(interface.addr().wrapping_sub(STEP)))
        )
    ))
    .u32()
}

// Typed from 0083b6b0
pub fn impactmixer_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_d9c4;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0083_b710,
        crate::main_unit::lifecycle::impactmixer_destruct(e, crate::word_as(this))
    );
}

// Typed from 00841190
pub fn bgs_reconstruct_forms_map_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const BUCKET_COUNT: u32 = 0x25;
    const FORMS_MAP_VTABLE: u32 = 0x0107_e930;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4040,
        crate::main_unit::operations::bgsreconstructformsinallfilesmap_construct(
            e,
            crate::word_as(this),
            crate::word_as(BUCKET_COUNT)
        )
    );
    e.mem.set_u32(this.addr(), FORMS_MAP_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_10, 0);
    this
}

// Typed from 00841340
pub fn bgs_reconstruct_cells_map_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BUCKET_COUNT: u32 = 0x25;
    const CELLS_MAP_VTABLE: u32 = 0x0107_e950;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4070,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_construct(
            e,
            crate::word_as(this),
            crate::word_as(BUCKET_COUNT)
        )
    );
    e.mem.set_u32(this.addr(), CELLS_MAP_VTABLE);
    this
}

// Typed from 008416c0
pub fn bgs_reconstruct_cell_sub_blocks_map_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BUCKET_COUNT: u32 = 0x25;
    const SUB_BLOCKS_MAP_VTABLE: u32 = 0x0107_e970;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_40a0,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(BUCKET_COUNT)
        )
    );
    e.mem.set_u32(this.addr(), SUB_BLOCKS_MAP_VTABLE);
    this
}

// Typed from 008419f0
pub fn bgs_reconstruct_cell_blocks_map_constructor(e: &mut Engine, this: Ptr, exterior: u8) -> Ptr {
    const BUCKET_COUNT: u32 = 0x25;
    const CELL_BLOCKS_MAP_VTABLE: u32 = 0x0107_e990;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_40d0,
        crate::main_unit::operations::bgsreconstructformsinallfilesmap_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(BUCKET_COUNT)
        )
    );
    e.mem.set_u32(this.addr(), CELL_BLOCKS_MAP_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_10, 0);
    e.mem.set_u8(this.addr() + FIELD_14, exterior);
    this
}

// Typed from 00841ea0
pub fn bgs_reconstruct_world_spaces_map_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BUCKET_COUNT: u32 = 0x25;
    const WORLD_SPACES_MAP_VTABLE: u32 = 0x0107_e9b0;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4100,
        crate::main_unit::operations::bgsreconstructformsinallfilesmap_construct_3(
            e,
            crate::word_as(this),
            crate::word_as(BUCKET_COUNT)
        )
    );
    e.mem.set_u32(this.addr(), WORLD_SPACES_MAP_VTABLE);
    this
}

// Typed from 00842180
pub fn bgs_reconstruct_forms_in_file_map_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const BUCKET_COUNT: u32 = 0x25;
    const FORMS_IN_FILE_MAP_VTABLE: u32 = 0x0107_e9d0;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4070,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_construct(
            e,
            crate::word_as(this),
            crate::word_as(BUCKET_COUNT)
        )
    );
    let t = this.addr();
    e.mem.set_u32(t, FORMS_IN_FILE_MAP_VTABLE);
    e.mem.set_u32(t + FIELD_10, 0);
    e.mem.set_u32(t + FIELD_14, 0);
    e.mem.set_u32(t + FIELD_18, 0);
    this
}

// Typed from 00843190
pub fn bgs_offset_data_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 0x20;
    const OFFSET_DATA_ARRAY_VTABLE: u32 = 0x0107_ea60;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4f00,
        crate::main_unit::resource_management::construct_scrap_array(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this.addr(), OFFSET_DATA_ARRAY_VTABLE);
    this
}

// Typed from 00843240
pub fn bgsreconstructformsinallfilesmap_call_member_offset(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4ae0,
        crate::main_unit::resource_management::resize_form_array(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(1u8)
        )
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4ae0,
        crate::main_unit::resource_management::resize_form_array(
            e,
            crate::word_as(this.byte_add(FIELD_10)),
            crate::word_as(0u32),
            crate::word_as(1u8)
        )
    );
}

// Typed from 00843270
pub fn bgsreconstructformsinallfilesmap_query_form_type(
    e: &mut Engine,
    this: Ptr,
    entry: u32,
) -> u32 {
    const SLOT: u32 = 0xf0;
    const LIMIT: u32 = 0x39;
    const LIMIT_2: u32 = 0x41;
    const FIELD_10: u32 = 0x10;
    let form = e.mem.u32(entry);
    let second = (e.vcall(form, SLOT, &args![]).bool()
        || (u32::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(e.mem.u32(entry)))
        )) == LIMIT))
        || (u32::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(e.mem.u32(entry)))
        )) == LIMIT_2);
    if second {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4eb0,
            crate::main_unit::components::bgsreconstructformsinallfilesmap_update_array_next_index(
                e,
                crate::word_as(this.byte_add(FIELD_10)),
                crate::word_as(entry)
            )
        )
    } else {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4eb0,
            crate::main_unit::components::bgsreconstructformsinallfilesmap_update_array_next_index(
                e,
                crate::word_as(this),
                crate::word_as(entry)
            )
        )
    }
}

// Typed from 008432e0
pub fn bgsreconstructformsinallfilesmap_query_offset(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if index < count {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        )
    } else {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(this.byte_add(FIELD_10)),
                crate::word_as(index.wrapping_sub(count))
            )
        )
    }
}

// Typed from 008433d0
pub fn bgsreconstructformsinallfilesmap_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const BUCKET_COUNT: u32 = 0x25;
    const RECORD: u32 = 0x0107_ea74;
    const FIELD_10: u32 = 0x10;
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4130,
        crate::main_unit::operations::bgsreconstructformsinallfilesmap_construct_4(
            e,
            crate::word_as(this),
            crate::word_as(BUCKET_COUNT)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3470,
        crate::main_unit::operations::bgsreconstructformsinallfilesmap_query_offset_2(
            e,
            crate::word_as(this.byte_add(FIELD_10))
        )
    );
    e.mem.set_u32(this.addr() + FIELD_30, 0);
    this
}

// Typed from 00843470
pub fn bgsreconstructformsinallfilesmap_query_offset_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4a90,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_construct_3(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4a90,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_construct_3(
            e,
            crate::word_as(this.byte_add(FIELD_10))
        )
    );
    this
}

// Typed from 008434d0
pub fn bgs_reconstruct_forms_in_all_files_map_destructor(e: &mut Engine, this: Ptr) {
    const ALL_FILES_MAP_VTABLE: u32 = 0x0107_ea74;
    const FIELD_10: u32 = 0x10;
    e.mem.set_u32(this.addr(), ALL_FILES_MAP_VTABLE);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_35a0,
        crate::main_unit::resource_management::delete_file_maps(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3540,
        crate::main_unit::operations::bgsreconstructformsinallfilesmap_call_member_offset_2(
            e,
            crate::word_as(this.byte_add(FIELD_10))
        )
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4e20,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_destruct_4(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00843540
pub fn bgsreconstructformsinallfilesmap_call_member_offset_2(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4ac0,
        crate::main_unit::lifecycle::bs_simple_array_destruct(
            e,
            crate::word_as(this.byte_add(FIELD_10))
        )
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4ac0,
        crate::main_unit::lifecycle::bs_simple_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 00843be0
pub fn bgsreconstructformsinallfilesmap_call_member_offset_3(e: &mut Engine, this: Ptr, size: u32) {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4c20,
        crate::main_unit::methods::bgsreconstructformsinallfilesmap_update_array_destroy(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4c20,
        crate::main_unit::methods::bgsreconstructformsinallfilesmap_update_array_destroy(
            e,
            crate::word_as(this.byte_add(FIELD_10)),
            crate::word_as(size)
        )
    );
}

// Typed from 00844040
pub fn bgsreconstructformsinallfilesmap_construct(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const FORM_DATA_NITMAP_VTABLE: u32 = 0x0107_eba8;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_42a0,
        crate::main_unit::components::bgsreconstructformsinallfilesmap_construct(
            e,
            crate::word_as(this),
            crate::word_as(bucket_count)
        )
    );
    e.mem.set_u32(this.addr(), FORM_DATA_NITMAP_VTABLE);
    this
}

// Typed from 008440d0
pub fn bgsreconstructformsinallfilesmap_construct_2(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const SUB_BLOCKS_MAP_NITMAP_VTABLE: u32 = 0x0107_ec08;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4870,
        crate::main_unit::components::bgsreconstructformsinallfilesmap_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(bucket_count)
        )
    );
    e.mem.set_u32(this.addr(), SUB_BLOCKS_MAP_NITMAP_VTABLE);
    this
}

// Typed from 00844100
pub fn bgsreconstructformsinallfilesmap_construct_3(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const CELL_BLOCKS_MAP_NITMAP_VTABLE: u32 = 0x0107_ec28;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4970,
        crate::main_unit::components::bgsreconstructformsinallfilesmap_construct_3(
            e,
            crate::word_as(this),
            crate::word_as(bucket_count)
        )
    );
    e.mem.set_u32(this.addr(), CELL_BLOCKS_MAP_NITMAP_VTABLE);
    this
}

// Typed from 00844130
pub fn bgsreconstructformsinallfilesmap_construct_4(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const RECORD: u32 = 0x0107_ec48;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4db0,
        crate::main_unit::methods::bgsreconstructformsinallfilesmap_construct(
            e,
            crate::word_as(this),
            crate::word_as(bucket_count)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 0087a730
pub fn test_queue_is_processing(e: &mut Engine, this: Ptr) -> bool {
    let queue = Ptr::<()>::new(e.mem.u32(this.addr()));
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0087_a770,
        crate::dispatch::forward::forward_word_at_0xc_is_zero(e, crate::word_as(queue))
    ) {
        return false;
    }
    !(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_3c30,
        crate::cell_refs::records::get_tes_object_cell_c_cell_flags(e, crate::word_as(queue))
    ) != 0)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_2bf0, debugtextmanager_destruct(Ptr)),
        entry!(0x0082_ee80, falloutaudio_construct(Ptr, u32) -> Ptr),
        entry!(0x0082_ef50, falloutaudio_destruct(Ptr)),
        entry!(0x0082_f520, construct(Ptr, u32) -> Ptr),
        entry!(0x0082_f550, destruct(Ptr)),
        entry!(0x0083_1fe0, query_step(Ptr, u32, u32) -> u32),
        entry!(0x0083_1ff0, query_step_2(Ptr) -> u32),
        entry!(0x0083_2000, query_step_3(Ptr) -> u32),
        entry!(0x0083_b6b0, impactmixer_destruct(Ptr)),
        entry!(0x0084_1190, bgs_reconstruct_forms_map_constructor(Ptr) -> Ptr),
        entry!(0x0084_1340, bgs_reconstruct_cells_map_construct(Ptr) -> Ptr),
        entry!(0x0084_16c0, bgs_reconstruct_cell_sub_blocks_map_construct(Ptr) -> Ptr),
        entry!(0x0084_19f0, bgs_reconstruct_cell_blocks_map_constructor(Ptr, u8) -> Ptr),
        entry!(0x0084_1ea0, bgs_reconstruct_world_spaces_map_construct(Ptr) -> Ptr),
        entry!(0x0084_2180, bgs_reconstruct_forms_in_file_map_constructor(Ptr) -> Ptr),
        entry!(0x0084_3190, bgs_offset_data_array_construct(Ptr) -> Ptr),
        entry!(
            0x0084_3240,
            bgsreconstructformsinallfilesmap_call_member_offset(Ptr)
        ),
        entry!(0x0084_3270, bgsreconstructformsinallfilesmap_query_form_type(Ptr, u32) -> u32),
        entry!(0x0084_32e0, bgsreconstructformsinallfilesmap_query_offset(Ptr, u32) -> u32),
        entry!(0x0084_33d0, bgsreconstructformsinallfilesmap_constructor(Ptr) -> Ptr),
        entry!(0x0084_3470, bgsreconstructformsinallfilesmap_query_offset_2(Ptr) -> Ptr),
        entry!(
            0x0084_34d0,
            bgs_reconstruct_forms_in_all_files_map_destructor(Ptr)
        ),
        entry!(
            0x0084_3540,
            bgsreconstructformsinallfilesmap_call_member_offset_2(Ptr)
        ),
        entry!(
            0x0084_3be0,
            bgsreconstructformsinallfilesmap_call_member_offset_3(Ptr, u32)
        ),
        entry!(0x0084_4040, bgsreconstructformsinallfilesmap_construct(Ptr, u32) -> Ptr),
        entry!(0x0084_40d0, bgsreconstructformsinallfilesmap_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0084_4100, bgsreconstructformsinallfilesmap_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0084_4130, bgsreconstructformsinallfilesmap_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0087_a730, test_queue_is_processing(Ptr) -> bool),
    ]
}
