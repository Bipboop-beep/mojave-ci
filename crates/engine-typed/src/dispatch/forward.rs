//! Single-hop call adapters. Some vtable entries receive a pointer to a secondary
//! base, others pass an embedded member to the callee or supply fixed argument words.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00402c40
pub fn forward_texture_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(e, crate::word_as(this))
    );
}

// Typed from 00403a40
pub fn magic_item_adjust_and_forward_set_flag_wrapper(e: &mut Engine, this: Ptr, flag: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x30;
    let adjusted = this.addr().wrapping_sub(BASE_ADJUSTMENT);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_29f0,
        crate::forms::unplaced_a_001::alchemy_item_set_auto_calc(
            e,
            Ptr::new(adjusted),
            crate::word_as(flag)
        );
        registers adjusted, flag
    )
    .u32()
}

// Typed from 00403a50
pub fn magic_item_adjust_and_forward_flag_clear_test(e: &mut Engine, this: Ptr) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_29b0,
        crate::forms::unplaced_a_001::alchemy_item_is_auto_calc(
            e,
            Ptr::new(this.addr().wrapping_sub(BASE_ADJUSTMENT))
        )
    )
}

// Typed from 00403a60
pub fn run_adjust_and_forward_deleting_destructor_shape(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x4c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2b10,
        crate::magic::alchemy_item::scalar_delete(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00403e60
pub fn effectitem_forward(e: &mut Engine, setting: Ptr, mask: u32) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_cba0,
        crate::forms::methods::hit_me_get_offset(e, crate::word_as(setting), crate::word_as(mask))
    )
}

// Typed from 004046f0
pub fn effectitem_forward_2(e: &mut Engine, destination: Ptr, source: Ptr) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6370,
        crate::crt::string::strcpy(e, crate::word_as(destination), crate::word_as(source))
    );
}

// Typed from 00407000
pub fn forward_vsprintf(e: &mut Engine, buffer: Ptr, format: Ptr, arguments: Ptr) -> u32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6cc4,
        crate::crt::printf::vsprintf(
            e,
            crate::word_as(buffer),
            crate::word_as(format),
            crate::word_as(arguments)
        )
    ))
    .u32()
}

// Typed from 00408b20
pub fn forward_strcmp(e: &mut Engine, first: u32, second: u32) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6da0,
        crate::crt::string::strcmp(e, crate::word_as(first), crate::word_as(second))
    )
}

// Typed from 00408b40
pub fn adjust_and_forward(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7200,
        crate::magic::destroy::scalar_deleting_destructor_3(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 004098d0
pub fn forward_to_member(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x34;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_6b10,
        crate::forms::actor_forms::tesloadscreen_call_member_swap_word_in_place(
            e,
            crate::word_as(this.byte_add(OFFSET))
        )
    );
}

// Typed from 0040a0f0
pub fn forward_to_member_2(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x9c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_3210,
        crate::forms::unplaced_a_004::ammo_swap_data(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 0040a110
pub fn ret_adjust_and_forward(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x30;
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_9a70, crate::magic::operations::invoke(e, crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)), crate::word_as(argument)); words this.addr().wrapping_sub(BASE_ADJUSTMENT), argument);
}

// Typed from 0040a120
pub fn adjust_and_forward_2(e: &mut Engine, this: Ptr) -> bool {
    const BASE_ADJUSTMENT: u32 = 0x30;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9a50,
        crate::magic::operations::flag_one_clear_at_a0(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT))
        )
    )
}

// Typed from 0040a130
pub fn adjust_and_forward_3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x4c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9b10,
        crate::magic::destroy::scalar_deleting_destructor_4(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0040a1c0
pub fn forward_to_member_3(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 0040ab30
pub fn magicitem_forward_crt_strrchr(e: &mut Engine, text: Ptr, character: u32) -> Ptr {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6e30,
        crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(text), crate::word_as(character))
    )
}

// Typed from 0040fca0
pub fn forward_sleep_import(e: &mut Engine, milliseconds: u32) {
    const FORWARD_SLEEP_IMPORT_TARGET: u32 = 0x00fd_f104;
    e.call(FORWARD_SLEEP_IMPORT_TARGET, &args![milliseconds]);
}

// Typed from 00438260
pub fn extra_securitron_face_set_personality(e: &mut Engine, this: Ptr, text: u32) {
    const OFFSET: u32 = 0xc;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(text)
        )
    );
}

// Typed from 00438280
pub fn extra_securitron_face_set_mood(e: &mut Engine, this: Ptr, text: u32) {
    const OFFSET: u32 = 0x14;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(text)
        )
    );
}

// Typed from 00438bf0
pub fn forward_remove_all(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(this))
    );
}

// Typed from 004392c0
pub fn ni_property_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c240, crate::nimain::object_net::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 004393c0
pub fn ni_alpha_property_set_flag_9(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT_3: u32 = 0x200;
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_3ba0,
        crate::sky::runs::set_flag_bits(
            e,
            crate::word_as(this),
            crate::word_as(value),
            crate::word_as(ARGUMENT_3)
        );
        words this, value, ARGUMENT_3
    );
}

// Typed from 0043b1b0
pub fn modelloader_forward(e: &mut Engine, pointer: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b1d0,
        crate::cell_refs::fields::modelloader_read_u32(e, crate::word_as(pointer))
    )
}

// Typed from 0043b350
pub fn modelloader_forward_2(e: &mut Engine, this: Ptr, set: u8) {
    const ARGUMENT_3: u32 = 0x80;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_b370,
        crate::scene::trees::set_flag(
            e,
            crate::word_as(this),
            crate::word_as(set),
            crate::word_as(ARGUMENT_3)
        );
        words this, set, ARGUMENT_3
    );
}

// Typed from 0043b9d0
pub fn modelloader_forward_strchr(e: &mut Engine, text: u32, character: i32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7690,
        crate::crt::string::strchr(e, crate::word_as(text), crate::word_as(character))
    ))
    .ptr()
}

// Typed from 0043baa0
pub fn ni_pointer_forward_to_member_ni_pointer_assign(
    e: &mut Engine,
    this: Ptr,
    group: Ptr,
) -> Ptr {
    const OFFSET: u32 = 0x74;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(OFFSET)),
            crate::word_as(group)
        )
    ))
    .ptr()
}

// Typed from 0043c610
pub fn modelloader_call_slot_28(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x28;
    e.vcall(this.addr(), SLOT, &args![]);
}

// Typed from 0043c6b0
pub fn queued_texture_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> bool {
    const TEXTURE_WORD: u32 = 0x0101_6884;
    const QUEUED_TEXTURE_GET_DESCRIPTION_TARGET: u32 = 0x00c3_d0e0;
    e.call(
        QUEUED_TEXTURE_GET_DESCRIPTION_TARGET,
        &args![this, buffer, size, TEXTURE_WORD],
    )
    .bool()
}

// Typed from 0043ca10
pub fn queued_model_generate_key(e: &mut Engine, this: Ptr) {
    const QUEUED_MODEL_GENERATE_KEY_TARGET: u32 = 0x00c3_d440;
    e.call(QUEUED_MODEL_GENERATE_KEY_TARGET, &args![this]);
}

// Typed from 0043d510
pub fn queued_model_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> bool {
    const MODEL_WORD: u32 = 0x0101_6980;
    const QUEUED_MODEL_GET_DESCRIPTION_TARGET: u32 = 0x00c3_d0e0;
    e.call(
        QUEUED_MODEL_GET_DESCRIPTION_TARGET,
        &args![this, buffer, size, MODEL_WORD],
    )
    .bool()
}

// Typed from 0043d730
pub fn queued_tree_billboard_post_process(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x30;
    e.vcall(this.addr(), SLOT, &args![]);
}

// Typed from 0043d820
pub fn queued_tree_billboard_get_description(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
) -> bool {
    const TREE_BILLBOARD_WORD: u32 = 0x0101_69c0;
    const QUEUED_TREE_BILLBOARD_GET_DESCRIPTION_TARGET: u32 = 0x00c3_d0e0;
    e.call(
        QUEUED_TREE_BILLBOARD_GET_DESCRIPTION_TARGET,
        &args![this, buffer, size, TREE_BILLBOARD_WORD],
    )
    .bool()
}

// Typed from 0043db00
pub fn queued_tree_model_get_description(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
) -> bool {
    const TREE_MODEL_WORD: u32 = 0x0101_6a08;
    const QUEUED_TREE_MODEL_GET_DESCRIPTION_TARGET: u32 = 0x00c3_d0e0;
    e.call(
        QUEUED_TREE_MODEL_GET_DESCRIPTION_TARGET,
        &args![this, buffer, size, TREE_MODEL_WORD],
    )
    .bool()
}

// Typed from 0043dc50
pub fn modelloader_forward_queued_file_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c620,
        crate::lockfree::queued_files::destroy(e, crate::word_as(this))
    );
}

// Typed from 0043e550
pub fn queued_kf_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> bool {
    const KF_WORD: u32 = 0x0101_6a78;
    const QUEUED_KF_GET_DESCRIPTION_TARGET: u32 = 0x00c3_d0e0;
    e.call(
        QUEUED_KF_GET_DESCRIPTION_TARGET,
        &args![this, buffer, size, KF_WORD],
    )
    .bool()
}

// Typed from 0043e880
pub fn queued_anim_idle_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> bool {
    const ANIM_IDLE_WORD: u32 = 0x0101_6ab0;
    const QUEUED_ANIM_IDLE_GET_DESCRIPTION_TARGET: u32 = 0x00c3_d0e0;
    e.call(
        QUEUED_ANIM_IDLE_GET_DESCRIPTION_TARGET,
        &args![this, buffer, size, ANIM_IDLE_WORD],
    )
    .bool()
}

// Typed from 0043ea00
pub fn queued_replacement_kf_get_description(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
) -> bool {
    const REPLACEMENT_KF_WORD: u32 = 0x0101_6af0;
    const QUEUED_REPLACEMENT_KF_GET_DESCRIPTION_TARGET: u32 = 0x00c3_d0e0;
    e.call(
        QUEUED_REPLACEMENT_KF_GET_DESCRIPTION_TARGET,
        &args![this, buffer, size, REPLACEMENT_KF_WORD],
    )
    .bool()
}

// Typed from 0043f060
pub fn modelloader_forward_task_pointer_construct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(e, crate::word_as(this), 0u32)
    );
}

// Typed from 00440640
pub fn modelloader_forward_io_task_base_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_90e0,
        crate::cell_refs::loader_members::task_drop(e, crate::word_as(this))
    );
}

// Typed from 004431d0
pub fn modelloader_forward_model_iterator_base_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_9940,
        crate::lockfree::instances::model_iterator_drop(e, crate::word_as(this))
    );
}

// Typed from 00443220
pub fn modelloader_forward_kf_iterator_base_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_99a0,
        crate::lockfree::instances::kf_iterator_drop(e, crate::word_as(this))
    );
}

// Typed from 00446a40
pub fn queued_replacement_kf_list_check_finished(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c930,
        crate::lockfree::queued_files::check_finished(e, crate::word_as(this))
    );
}

// Typed from 00447300
pub fn model_loader_build_file_list(
    e: &mut Engine,
    _this: Ptr,
    path: u32,
    name: u32,
    flag: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_e420,
        crate::archives::finder::build_file_list(
            e,
            crate::word_as(path),
            crate::word_as(name),
            1u32,
            crate::word_as(flag)
        )
    )
}

// Typed from 00449c30
pub fn modelloader_forward_3(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_9c50,
        crate::forms::lifecycle::clear_string_on_destruction(e, crate::word_as(this))
    );
}

// Typed from 00449d40
pub fn modelloader_forward_4(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_9d60,
        crate::forms::lifecycle::destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00449ea0
pub fn modelloader_forward_5(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_9ec0,
        crate::forms::lifecycle::destruct_3(e, crate::word_as(this))
    );
}

// Typed from 0044fb00
pub fn forward_delete_critical_section(e: &mut Engine, this: Ptr) {
    const FORWARD_DELETE_CRITICAL_SECTION_TARGET: u32 = 0x00fd_f058;
    e.call(FORWARD_DELETE_CRITICAL_SECTION_TARGET, &args![this]);
}

// Typed from 00451570
pub fn tes_forward(e: &mut Engine, value: u32) {
    const GLOBAL_1: u32 = 0x011f_95e8;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(GLOBAL_1), crate::word_as(value))
    );
}

// Typed from 0045d930
pub fn ni_t_primitive_array_forward_cell_array_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffd0,
        crate::scene::containers::cell_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 0045d950
pub fn tesdatahandler_forward_addon_node_array_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0070,
        crate::scene::containers::addon_node_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 00462ec0
pub fn bs_string_t_forward_to_member_summary_set(e: &mut Engine, this: Ptr, text: Ptr) -> Ptr {
    const OFFSET: u32 = 0x418;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(text)
        )
    ))
    .ptr()
}

// Typed from 00469880
pub fn tesdatahandler_forward_mbscmp(e: &mut Engine, first: u32, second: u32) -> i32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_8244,
        crate::dispatch::operations::mbscmp(e, crate::word_as(first), crate::word_as(second))
    )
}

// Typed from 0046e850
pub fn tesdatahandler_forward_make_path_s(
    e: &mut Engine,
    buffer: Ptr,
    size: u32,
    drive: Ptr,
    directory: Ptr,
    name: Ptr,
    extension: Ptr,
) -> i32 {
    (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_825b,
        crate::crt::unplaced_b_g5::makepath_s(
            e,
            crate::word_as(buffer),
            crate::word_as(size),
            crate::word_as(drive),
            crate::word_as(directory),
            crate::word_as(name),
            crate::word_as(extension)
        )
    )) as i32
}

// Typed from 0046fd30
pub fn tesdatahandler_forward_mbsicmp(e: &mut Engine, first: u32, second: u32) -> i32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_858a,
        crate::dispatch::operations::mbsicmp(e, crate::word_as(first), crate::word_as(second))
    )
}

// Typed from 00476b00
pub fn bgsdestructibleobjectform_forward(e: &mut Engine, this: Ptr, flag: u8) {
    const ARGUMENT_3: u32 = 0x4000;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_b370,
        crate::scene::trees::set_flag(
            e,
            crate::word_as(this),
            crate::word_as(flag),
            crate::word_as(ARGUMENT_3)
        );
        words this, flag, ARGUMENT_3
    );
}

// Typed from 00476be0
pub fn bgsdestructibleobjectform_forward_2(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_5230, crate::bs_core::bsrandom::bs_random_unsigned_int(e,crate::word_as(this),crate::word_as(u32::MAX)); registers this, u32::MAX)
    .u32()
}

// Typed from 00477410
pub fn bgsdestructibleobjectform_forward_map_remove_at(e: &mut Engine, reference: Ptr) {
    const DESTRUCTIBLE_OBJECTS: u32 = 0x011c_4104;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(
            e,
            crate::word_as(DESTRUCTIBLE_OBJECTS),
            crate::word_as(reference)
        )
    );
}

// Typed from 0047a300
pub fn bgsmessageicon_forward_to_member(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(this.byte_add(OFFSET))
        )
    )
}

// Typed from 0047a380
pub fn forward_to_member_4(e: &mut Engine, this: Ptr, text: u32) {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(text)
        )
    );
}

// Typed from 0047c540
pub fn formcomponentcollection_forward_memset(e: &mut Engine, this: Ptr) {
    const ARGUMENT_3: u32 = 0x98;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 00482d30
pub fn tesdescription_forward_string_length(e: &mut Engine, _this: Ptr) -> u32 {
    const DESCRIPTION_TEXT: u32 = 0x011c_5498;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(DESCRIPTION_TEXT))
    )
}

// Typed from 00483080
pub fn tesdescription_forward_string_set(e: &mut Engine, _this: Ptr, text: Ptr) {
    const DESCRIPTION_TEXT: u32 = 0x011c_5498;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(DESCRIPTION_TEXT),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00486a90
pub fn ni_t_pointer_map_unsigned_int_change_data_p_new_item(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xc;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(this.byte_add(OFFSET)))
    ))
    .ptr()
}

// Typed from 004890e0
pub fn tesmodel_forward_to_member(e: &mut Engine, this: Ptr) -> bool {
    const OFFSET: u32 = 0xc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9620,
        crate::forms::components::tesmodel_clear(e, crate::word_as(this.byte_add(OFFSET)))
    )
}

// Typed from 004898c0
pub fn tesmodel_forward_to_member_mask_test(e: &mut Engine, this: Ptr, mask: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_1be0,
        crate::ai::actor_p7::masked_word(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(mask)
        )
    )
}

// Typed from 0048a470
pub fn tes_model_texture_swap_initialize_data_component(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9040,
        crate::forms::methods::tes_model_initialize_data_component(e, crate::word_as(this))
    );
}

// Typed from 0048b2f0
pub fn tesmodeltextureswap_forward_to_member(e: &mut Engine, this: Ptr, texture_set: u32) {
    const OFFSET: u32 = 0xa4;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(texture_set)
        )
    );
}

// Typed from 0048baf0
pub fn tes_reaction_form_clear_data_component(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_bb10,
        crate::forms::inventory_updates::tes_reaction_form_free_reaction_list(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 0048d0d0
pub fn tes_spell_list_clear_data_component(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_d0f0,
        crate::forms::spell_lists::clear(e, this)
    );
}

// Typed from 0049ed90
pub fn bgsautowater_forward(e: &mut Engine, this: Ptr, value: u8) {
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_3ba0,
        crate::sky::runs::set_flag_bits(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(value)),
            crate::word_as(1u32)
        );
        words this, u32::from(value), 1u32
    );
}

// Typed from 0049edb0
pub fn bgsautowater_forward_2(e: &mut Engine, this: Ptr, value: u16) {
    const ARGUMENT_3: u32 = 0xf000;
    const ARGUMENT_4: u32 = 0xc;
    const BGSAUTOWATER_FORWARD_2_TARGET: u32 = 0x0043_9360;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9360,
        crate::cell_refs::multiboundmarkerdata::ni_alpha_property_update_flags(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(value)),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
}

// Typed from 0049ede0
pub fn bgsautowater_forward_3(e: &mut Engine, this: Ptr, value: u16) {
    const ARGUMENT_3: u32 = 0x380;
    const ARGUMENT_4: u32 = 7;
    const BGSAUTOWATER_FORWARD_3_TARGET: u32 = 0x0043_9360;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9360,
        crate::cell_refs::multiboundmarkerdata::ni_alpha_property_update_flags(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(value)),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
}

// Typed from 0049ee10
pub fn bgsautowater_forward_4(e: &mut Engine, this: Ptr, value: u16) {
    const ARGUMENT_3: u32 = 0x70;
    const ARGUMENT_4: u32 = 4;
    const BGSAUTOWATER_FORWARD_4_TARGET: u32 = 0x0043_9360;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9360,
        crate::cell_refs::multiboundmarkerdata::ni_alpha_property_update_flags(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(value)),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
}

// Typed from 0049ee30
pub fn bgsautowater_forward_5(e: &mut Engine, this: Ptr, value: u16) {
    const ARGUMENT_3: u32 = 0xc00;
    const ARGUMENT_4: u32 = 0xa;
    const BGSAUTOWATER_FORWARD_5_TARGET: u32 = 0x0043_9360;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9360,
        crate::cell_refs::multiboundmarkerdata::ni_alpha_property_update_flags(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(value)),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
}

// Typed from 0049ee80
pub fn bgsautowater_forward_6(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT_3: u32 = 0x8000;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_b370,
        crate::scene::trees::set_flag(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(value)),
            crate::word_as(ARGUMENT_3)
        );
        words this, u32::from(value), ARGUMENT_3
    );
}

// Typed from 0049f830
pub fn bgsautowater_forward_7(e: &mut Engine, first: u32, second: u32) -> bool {
    const BGSAUTOWATER_FORWARD_7_TARGET: u32 = 0x0043_90c0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(first),
            crate::word_as(second)
        )
    )
}

// Typed from 0049fa80
pub fn forward_to_member_allocate_node(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(this.addr().wrapping_add(OFFSET)))
    )
    .addr()
}

// Typed from 0049fe00
pub fn forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_44a0,
        crate::forms::operations::destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004a19f0
pub fn bgsdecalmanager_forward_setting_float_value(e: &mut Engine) -> f32 {
    const SETTING_GEOMETRY_DISTANCE: u32 = 0x011c_77a8;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(SETTING_GEOMETRY_DISTANCE)
        )
    )
}

// Typed from 004a1a00
pub fn bgsdecalmanager_forward_setting_float_value_2(e: &mut Engine) -> f32 {
    const SETTING_PROJECTED_DISTANCE: u32 = 0x011c_7588;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(SETTING_PROJECTED_DISTANCE)
        )
    )
}

// Typed from 004a1a10
pub fn bgsdecalmanager_forward_collision_call(e: &mut Engine, _this: Ptr, a: u32, b: u8) {
    const ARGUMENT_1: u32 = 0x27;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_27f0,
        crate::havok::collision_filter::fn_00c827f0(
            e,
            crate::word_as(ARGUMENT_1),
            crate::word_as(a),
            crate::word_as(b)
        );
        words ARGUMENT_1, a, b
    );
}

// Typed from 004a2c00
pub fn ni_pointer_forward_to_member_ni_pointer_assign_2(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0x34;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 004a4440
pub fn bgsdecalmanager_forward_hit_array_destructor(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_46d0,
        crate::forms::lifecycle::destruct_6(e, crate::word_as(this))
    );
}

// Typed from 004a4a10
pub fn call_slot_10(e: &mut Engine, this: Ptr, data: u32, count: u32) {
    const STRIDE: u32 = 0x60;
    const SLOT: u32 = 0x10;
    e.vcall(this.addr(), SLOT, &args![data, count.wrapping_mul(STRIDE)]);
}

// Typed from 004a7090
pub fn bgsprimitive_forward_ni_object_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 004a7220
pub fn bgsprimitive_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_4bd0,
        crate::forms::operations::bgs_primitive_destruct(e, crate::word_as(this))
    );
}

// Typed from 004a95b0
pub fn bgssceneinfo_forward_array_element_address(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_30e0,
        crate::pathing::smoother_pov::link_at(e, crate::word_as(this), crate::word_as(index))
    ))
    .ptr()
}

// Typed from 004aae30
pub fn bipedanim_forward_find_object_by_name(e: &mut Engine, node: Ptr, name: Ptr) -> Ptr {
    Ptr::new(engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_b310,
        crate::geometry::utilities::lookup_text(
            e,
            crate::word_as(node),
            crate::word_as(name),
            crate::word_as(1u32)
        );
        words node, name, 1u32
    ))
}

// Typed from 004add50
pub fn bipedanim_forward_to_member_strncpy_s(
    e: &mut Engine,
    destination: Ptr,
    source: Ptr,
    count: u32,
) -> u32 {
    const OFFSET: u32 = 1;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_8d5f,
        crate::crt::string::strncpy_s(
            e,
            crate::word_as(destination),
            crate::word_as(count.wrapping_add(OFFSET)),
            crate::word_as(source),
            crate::word_as(count)
        )
    )
}

// Typed from 004ade00
pub fn ni_fixed_string_forward_get_object_by_name(e: &mut Engine, root: Ptr, name: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_b470,
        crate::geometry::utilities::lookup_handle(
            e,
            crate::word_as(root),
            crate::word_as(name),
            crate::word_as(1u32)
        );
        words root, name, 1u32
    )
    .cast()
}

// Typed from 004afb00
pub fn bipedanim_forward_strlwr_s(e: &mut Engine, text: u32, size: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_8feb,
        crate::crt::stat::strlwr_s(e, crate::word_as(text), crate::word_as(size))
    )
}

// Typed from 004b71a0
pub fn globalfunc_forward(e: &mut Engine) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
}

// Typed from 004b7220
pub fn get_current_tex_language(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_2cb0,
        crate::dispatch::unplaced_b_g2::interface_language_index(e)
    ) as u32
}

// Typed from 004b7580
pub fn globalfunc_forward_crt_memcpy_s(
    e: &mut Engine,
    destination: Ptr,
    destination_size: u32,
    source: Ptr,
    count: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7c66,
        crate::crt::mem::memcpy_s(
            e,
            crate::word_as(destination),
            crate::word_as(destination_size),
            crate::word_as(source),
            crate::word_as(count)
        )
    )
}

// Typed from 004b9de0
pub fn globalfunc_forward_operator_new(e: &mut Engine, _this: Ptr) -> u32 {
    const ARGUMENT_1: u32 = 0x14;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_1))
    )
    .addr()
}

// Typed from 004c69f0
pub fn inventorychanges_forward_string_object_to_chars(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(this))
    )
}

// Typed from 004d8510
pub fn forward_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT_2: u32 = 0x42;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_aa00,
        crate::havok::actions::fn_00c8aa00(e, crate::word_as(this), crate::word_as(ARGUMENT_2))
    )
}

// Typed from 004d9190
pub fn forward_3(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_91b0,
        crate::forms::lifecycle::destruct_9(e, crate::word_as(this))
    );
}

// Typed from 004dcda0
pub fn renderer_forward_setting_bool_value(e: &mut Engine) -> u32 {
    const B_USE_SHADERS: u32 = 0x011c_726c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_4af0,
        crate::cell_refs::tes::fn_00454af0(
            e,
            crate::word_as(B_USE_SHADERS)
        );
        registers B_USE_SHADERS
    )
    .u32()
}

// Typed from 004dd130
pub fn renderer_forward_powf(e: &mut Engine, base: f32, exponent: f32) -> f32 {
    const RENDERER_FORWARD_POWF_TARGET: u32 = 0x004d_d150;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_d150,
        crate::cell_refs::cell_renderer::fn_004dd150(
            e,
            crate::word_as(engine_core::x87::x87_quiet(base)),
            crate::word_as(engine_core::x87::x87_quiet(exponent))
        )
    )
}

// Typed from 004dd240
pub fn renderer_forward(e: &mut Engine, size: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr()
}

// Typed from 004deb10
pub fn screensplatter_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, this)
    );
}

// Typed from 004ebb30
pub fn teswater_forward_effect_param_first_member_destruct(e: &mut Engine, this: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004e_dc60,
        crate::scene::unplaced_a_004::texture_type_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 004ebb50
pub fn teswater_forward_effect_param_second_member_destruct(e: &mut Engine, this: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004e_dcc0,
        crate::scene::unplaced_a_004::filter_mode_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 004ede70
pub fn forward_free(e: &mut Engine, block: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(block))
    );
}

// Typed from 004eeae0
pub fn forward_to_member_member_set(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0x5c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_ba10,
        crate::cell_refs::reference_lifecycle::modelloader_initialize(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 004f10b0
pub fn tesweatherlist_forward_to_member(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_27d0,
        crate::forms::weather_lists::choose_weather(e, this.byte_add(OFFSET))
    )
}

// Typed from 004f93a0
pub fn bgs_addon_node_deleting_destructor_thunk(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const BASE_ADJUSTMENT: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_8b90,
        crate::forms::unplaced_a_004::addon_node_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
}

// Typed from 004f9c90
pub fn ret_adjust_and_forward_2(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x74;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_b070,
        crate::forms::lifecycle::invoke_field_74(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 004f9ca0
pub fn ret_adjust_and_forward_3(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x74;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_b020,
        crate::forms::components::query_step_5(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 004f9cb0
pub fn adjust_and_forward_4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_9480,
        crate::forms::destroy::bgs_constructible_object_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 004f9cc0
pub fn ret_adjust_and_forward_4(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x74;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_b0a0,
        crate::forms::lifecycle::invoke_field_74_2(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 004f9ef0
pub fn forward_to_member_5(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8ff0,
        crate::forms::component_parts::counted_words_destruct(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 004fb9f0
pub fn adjust_and_forward_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_acf0,
        crate::forms::bgs_explosion::scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 004fc360
pub fn bgsplaceablewater_forward_set_flag_bits(e: &mut Engine, this: Ptr, value: u8) {
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), 1u32, crate::word_as(u32::from(value))); words this, 1u32, u32::from(value));
}

// Typed from 004fc380
pub fn bgsplaceablewater_forward_set_flag_bits_2(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT_2: u32 = 4;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(u32::from(value))); words this, ARGUMENT_2, u32::from(value));
}

// Typed from 004fc3a0
pub fn bgsplaceablewater_forward_set_flag_bits_3(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT_2: u32 = 8;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(u32::from(value))); words this, ARGUMENT_2, u32::from(value));
}

// Typed from 004fc3c0
pub fn bgsplaceablewater_forward_set_flag_bits_4(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT_2: u32 = 0x40;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(u32::from(value))); words this, ARGUMENT_2, u32::from(value));
}

// Typed from 004fc3e0
pub fn bgsplaceablewater_forward_set_flag_bits_5(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT_2: u32 = 0x200;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(u32::from(value))); words this, ARGUMENT_2, u32::from(value));
}

// Typed from 004fc400
pub fn bgsplaceablewater_forward_set_flag_bits_6(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT_2: u32 = 0x800;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(u32::from(value))); words this, ARGUMENT_2, u32::from(value));
}

// Typed from 004fc450
pub fn bgsplaceablewater_forward_set_flag_bits_7(e: &mut Engine, this: Ptr, value: u8) {
    const GLOBAL_2: u32 = 0x4000_0000;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(GLOBAL_2), crate::word_as(u32::from(value))); words this, GLOBAL_2, u32::from(value));
}

// Typed from 004fc470
pub fn bgsplaceablewater_forward_set_flag_bits_8(e: &mut Engine, this: Ptr, value: u8) {
    const GLOBAL_2: u32 = 0x2000_0000;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(GLOBAL_2), crate::word_as(u32::from(value))); words this, GLOBAL_2, u32::from(value));
}

// Typed from 004fc490
pub fn bgsplaceablewater_forward_set_flag_bits_9(e: &mut Engine, this: Ptr, value: u8) {
    const GLOBAL_2: u32 = 0x1000_0000;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(GLOBAL_2), crate::word_as(u32::from(value))); words this, GLOBAL_2, u32::from(value));
}

// Typed from 004fcbf0
pub fn adjust_and_forward_5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_c240,
        crate::forms::destroy::bgsplaceablewater_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 004fd360
pub fn forward_4(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 2;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(this), crate::word_as(ARGUMENT_2))
    )
}

// Typed from 004fdf20
pub fn bgsprojectile_forward_flags_test(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_0X20: u32 = 0x20;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(this), crate::word_as(FLAG_0X20))
    )
}

// Typed from 004fdf40
pub fn bgsprojectile_forward_flags_test_2(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_0X40: u32 = 0x40;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(this), crate::word_as(FLAG_0X40))
    )
}

// Typed from 004fe250
pub fn adjust_and_forward_6(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_cf50,
        crate::forms::destroy::bgsprojectile_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 004fe630
pub fn adjust_and_forward_7(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_e2e0,
        crate::forms::destroy::scalar_deleting_destructor_24(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 004ff190
pub fn bgs_talking_activator_clear_radio_station_list(e: &mut Engine) {
    const RADIO_STATION_LIST: u32 = 0x011c_8264;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(RADIO_STATION_LIST))
    );
}

// Typed from 004ffa90
pub fn adjust_and_forward_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_e6e0,
        crate::forms::destroy::scalar_deleting_destructor_25(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00501b90
pub fn forward_5(e: &mut Engine, this: Ptr, argument: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_1860,
        crate::forms::file_records::invoke_buffer(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
}

// Typed from 00501cc0
pub fn adjust_and_forward_9(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_fb70,
        crate::forms::destroy::scalar_deleting_destructor_26(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00503bb0
pub fn adjust_and_forward_second_base_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_2850,
        crate::forms::destroy::tes_ammo_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00503bc0
pub fn adjust_and_forward_third_base_destructor(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x78;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0050_39f0, crate::forms::components::tesammo_query_offset(e, crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)), crate::word_as(flags)); registers this.addr().wrapping_sub(BASE_ADJUSTMENT), flags)
    .u32()
}

// Typed from 00503e70
pub fn forward_to_member_set_string(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x94;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00504620
pub fn tescasinochips_forward_to_member_memset(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x1e8;
    const ARGUMENT_3: u32 = 0x38;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 00504fe0
pub fn ret_adjust_and_forward_5(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x78;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_4420,
        crate::forms::lifecycle::tescasinochips_load_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 00504ff0
pub fn adjust_and_forward_10(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_3d10,
        crate::forms::destroy::scalar_deleting_destructor_27(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00505000
pub fn tes_combat_style_forward_lookup_form(e: &mut Engine) -> u32 {
    const DEFAULT_COMBAT_STYLE_ID: u32 = 0x3d;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(DEFAULT_COMBAT_STYLE_ID))
    )
}

// Typed from 00507550
pub fn teseffectshader_forward_to_member_set_pointer(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0x118;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 00507810
pub fn tes_effect_shader_stop_particle_shader(e: &mut Engine, _this: Ptr, first: u32, second: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_6290,
        crate::shader::particle_programs::stop(e, crate::word_as(first), crate::word_as(second))
    );
}

// Typed from 00508db0
pub fn adjust_and_forward_11(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x48;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8dc0,
        crate::forms::destroy::scalar_deleting_destructor_29(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00508df0
pub fn adjust_and_forward_12(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0xc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8dc0,
        crate::forms::destroy::scalar_deleting_destructor_29(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 005094d0
pub fn tesfurniture_forward_to_member(e: &mut Engine, this: Ptr, argument: u32) -> Ptr {
    const OFFSET: u32 = 0xc;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0055_8dd0,
        crate::pathing::navmesh::triangle_at(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(argument)
        )
    ))
    .ptr()
}

// Typed from 00509a00
pub fn adjust_and_forward_13(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8eb0,
        crate::forms::destroy::scalar_deleting_destructor_30(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0050a590
pub fn adjust_and_forward_14(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_9c90,
        crate::forms::destroy::scalar_deleting_destructor_31(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0050a760
pub fn adjust_and_forward_15(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_a670,
        crate::forms::destroy::scalar_deleting_destructor_32(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0050ade0
pub fn adjust_and_forward_16(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x4c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_a820,
        crate::forms::destroy::scalar_deleting_destructor_33(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0050b3f0
pub fn adjust_and_forward_17(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x4c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_aea0,
        crate::forms::destroy::scalar_deleting_destructor_34(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0050e6a0
pub fn ret_adjust_and_forward_6(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e580,
        crate::forms::lifecycle::invoke_field_8c_2(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0050e6b0
pub fn ret_adjust_and_forward_7(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e550,
        crate::forms::lifecycle::invoke_field_8c(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 00510380
pub fn forward_node_previous(e: &mut Engine, _this: Ptr, node: u32) -> u32 {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(node))
    )
}

// Typed from 005104b0
pub fn forward_memcmp(e: &mut Engine, a: u32, b: u32, count: u32) -> u32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(count)
        )
    ))
    .u32()
}

// Typed from 00511840
pub fn forward_to_member_get_location_name(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    )
}

// Typed from 00511940
pub fn adjust_and_forward_18(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_05f0,
        crate::forms::destroy::scalar_deleting_destructor_38(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00511e30
pub fn adjust_and_forward_19(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_19e0,
        crate::forms::destroy::scalar_deleting_destructor_39(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00512010
pub fn forward_to_member_6(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x178;
    const ARGUMENT_3: u32 = 0xc;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 00512810
pub fn tesobjectarma_forward_swap_word16(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7a90,
        crate::magic::effect_setting::swap_half(e, crate::word_as(this), 0u32)
    );
}

// Typed from 005129c0
pub fn ret_adjust_and_forward_8(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_6640,
        crate::forms::lifecycle::tesreputation_load_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005129d0
pub fn ret_adjust_and_forward_9(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_adb0,
        crate::forms::lifecycle::tescaravan_invoke_forward_target(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 005129e0
pub fn ret_adjust_and_forward_10(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_7770,
        crate::forms::load_screen::one_term_sum(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 005144f0
pub fn ret_adjust_and_forward_11(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_4470,
        crate::forms::components::query_step_2(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 00515010
pub fn tesobjectbook_forward(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u8,
    fourth: u32,
    fifth: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f670,
        crate::forms::object::cast_and_call(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(u32::from(third)),
            crate::word_as(fourth),
            crate::word_as(fifth)
        );
        registers this, first, second, u32::from(third), fourth, fifth
    )
    .u32()
}

// Typed from 00515400
pub fn run_adjust_and_forward(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_46a0,
        crate::forms::destroy::scalar_deleting_destructor_42(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00515410
pub fn ret_adjust_and_forward_12(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x84;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_52e0,
        crate::forms::methods::invoke_offset_2(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 00515420
pub fn ret_adjust_and_forward_13(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x84;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_5290,
        crate::forms::methods::invoke_offset(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 00515430
pub fn ret_adjust_and_forward_14(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x84;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_5220,
        crate::forms::components::query_step_3(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 005156b0
pub fn run_forward_to_member(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x48;
    const ARGUMENT_2: u32 = 3;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(ARGUMENT_2)
        )
    );
}

// Typed from 005160d0
pub fn ret_adjust_and_forward_15(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_6070,
        crate::forms::lifecycle::invoke_field_58_3(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005160e0
pub fn ret_adjust_and_forward_16(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_6040,
        crate::forms::lifecycle::invoke_field_58_2(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 00517610
pub fn forward_6(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_9550,
        crate::forms::lifecycle::call_member_callee(e, crate::word_as(this))
    );
}

// Typed from 00517690
pub fn forward_to_member_package_target_get_targ_type(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_9b00,
        crate::forms::package_target::targ_type(
            e,
            crate::word_as(this.byte_add(OFFSET))
        );
        registers this.byte_add(OFFSET)
    )
    .u32()
}

// Typed from 00519cb0
pub fn adjust_and_forward_20(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_74d0,
        crate::forms::destroy::scalar_deleting_destructor_43(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0051a660
pub fn ret_adjust_and_forward_17(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a550,
        crate::forms::components::query_step_4(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 0051a670
pub fn ret_adjust_and_forward_18(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a5d0,
        crate::forms::lifecycle::invoke_field_7c_2(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0051a680
pub fn adjust_and_forward_21(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_9e40,
        crate::forms::destroy::scalar_deleting_destructor_44(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0051a690
pub fn ret_adjust_and_forward_19(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a5a0,
        crate::forms::lifecycle::invoke_field_7c(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 0051b130
pub fn adjust_and_forward_22(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a810,
        crate::forms::destroy::scalar_deleting_destructor_45(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0051cfe0
pub fn tesobjecttree_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_e930,
        crate::scene::node::node_drop(e, crate::word_as(this))
    );
}

// Typed from 00524cf0
pub fn tesobjectweap_forward(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_6fc0,
        crate::multibound::getters::cell_child(e, crate::word_as(this), 1u32)
    )
}

// Typed from 00527ce0
pub fn exteriorcellloader_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_d690,
        crate::cell_refs::operations::iomanager_add_post_process_task(e, crate::word_as(this))
    );
}

// Typed from 00527e30
pub fn exteriorcellloader_forward_2(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_3: u32 = 0x25;
    const ARGUMENT_4: u32 = 0xc;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0052_89e0,
        crate::lockfree::map::construct_cell_task_map(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    ))
    .ptr()
}

// Typed from 005285a0
pub fn exteriorcellloader_call_slot_44(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0x44;
    e.vcall(this.addr(), SLOT, &args![]).u32()
}

// Typed from 0052a880
pub fn drb_print_info(e: &mut Engine, _this: Ptr, buffer: Ptr) {
    const ARGUMENT_2: u32 = 0x800;
    const DRB_FORMAT: u32 = 0x0102_d4f0;
    const DRB_PRINT_INFO_TARGET: u32 = 0x0040_6d00;
    e.call(
        DRB_PRINT_INFO_TARGET,
        &args![buffer, ARGUMENT_2, DRB_FORMAT],
    );
}

// Typed from 0052b410
pub fn initialize_data_forward_to_member_memset(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x18;
    const ARGUMENT_3: u32 = 0x98;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 0052baf0
pub fn tesimagespacemodifier_forward_key_interpolator_construct(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_c340,
        crate::animation::float_interpolator::construct_with_data(e, this, Ptr::NULL)
    )
    .addr()
}

// Typed from 0052d220
pub fn tesimagespacemodifier_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_d240,
        crate::forms::lifecycle::tesimagespacemodifier_invoke_tes_form_empty(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 0052d3b0
pub fn tesimagespacemodifier_forward_to_member_pointer_assign(
    e: &mut Engine,
    this: Ptr,
    data: u32,
) {
    const OFFSET: u32 = 0x1c;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(data)
        )
    );
}

// Typed from 00539f20
pub fn tesland_forward_to_member_texturing_property_set(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0xd0;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 00541cb0
pub fn tesobjectcell_call_slot_94(e: &mut Engine, object: Ptr) -> u32 {
    const SLOT: u32 = 0x94;
    e.vcall(object.addr(), SLOT, &args![]).u32()
}

// Typed from 005422b0
pub fn ni_t_array_forward_ni_array_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9460,
        crate::cell_refs::lifecycle::tesobjectcell_destruct_3(e, crate::word_as(this))
    );
}

// Typed from 005467c0
pub fn tesobjectcell_forward_node_set_flag_bits(e: &mut Engine, this: Ptr, set: bool) {
    const ARGUMENT_3: u32 = 0x2000;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_b370,
        crate::scene::trees::set_flag(
            e,
            crate::word_as(this),
            crate::word_as(set),
            crate::word_as(ARGUMENT_3)
        );
        words this, set, ARGUMENT_3
    );
}

// Typed from 005468b0
pub fn tesobjectcell_forward_node_set_flag_bits_2(e: &mut Engine, this: Ptr, set: bool) {
    const ARGUMENT_3: u32 = 0x0020_0000;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_b370,
        crate::scene::trees::set_flag(
            e,
            crate::word_as(this),
            crate::word_as(set),
            crate::word_as(ARGUMENT_3)
        );
        words this, set, ARGUMENT_3
    );
}

// Typed from 00548210
pub fn tesobjectcell_forward_to_member_string_get_text(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xd4;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(this.byte_add(OFFSET))
        )
    ))
    .ptr()
}

// Typed from 00549610
pub fn tesobjectcell_forward_to_member_slot_assign(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0x104;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 00557090
pub fn tesobjectcell_forward_to_member(e: &mut Engine, this: Ptr) -> bool {
    const OFFSET: u32 = 0x80;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_70b0,
        crate::cell_refs::fields::tesobjectcell_read_u32(e, crate::word_as(this.byte_add(OFFSET)))
    )
}

// Typed from 0056d6c0
pub fn tesobjectrefr_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8e10,
        crate::cell_refs::tesland::fn_00538e10(e, crate::word_as(this))
    );
}

// Typed from 0056d7a0
pub fn tesobjectrefr_forward_to_member(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0xc;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c530,
        crate::cell_refs::lifecycle::tesobjectrefr_invoke_in_order(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 00573150
pub fn tesobjectrefr_call_slot_1e8(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0x1e8;
    e.vcall(this.addr(), SLOT, &args![]).u32()
}

// Typed from 00573eb0
pub fn tesobjectrefr_forward_2(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 4;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_b4d0, crate::forms::methods::get_step(e, crate::word_as(this), crate::word_as(ARGUMENT_2)); words this, ARGUMENT_2)
}

// Typed from 00573f00
pub fn tesobjectrefr_forward_3(e: &mut Engine, this: Ptr, flag: u8) {
    const ARGUMENT_3: u32 = 8;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_9fc0, crate::cell_refs::methods::ragdolldata_clear_offset(e, crate::word_as(this), crate::word_as(u32::from(flag)), crate::word_as(ARGUMENT_3)); words this, u32::from(flag), ARGUMENT_3);
}

// Typed from 005763f0
pub fn tesobjectrefr_call_slot_1b0(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    const SLOT: u32 = 0x1b0;
    e.vcall(this.addr(), SLOT, &args![argument]).u32()
}

// Typed from 00576640
pub fn tesobjectrefr_forward_4(e: &mut Engine, this: Ptr, flag: u8) {
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_b370,
        crate::scene::trees::set_flag(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(flag)),
            crate::word_as(ARGUMENT_3)
        );
        words this, u32::from(flag), ARGUMENT_3
    );
}

// Typed from 00576660
pub fn tesobjectrefr_forward_5(e: &mut Engine, this: Ptr, flag: u8) {
    const ARGUMENT_3: u32 = 0x10;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_b370,
        crate::scene::trees::set_flag(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(flag)),
            crate::word_as(ARGUMENT_3)
        );
        words this, u32::from(flag), ARGUMENT_3
    );
}

// Typed from 005771d0
pub fn tesobjectrefr_forward_6(e: &mut Engine, value: u32) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a40,
        crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(value))
    )
}

// Typed from 0057acc0
pub fn tesobjectrefr_forward_7(e: &mut Engine, key: u32) -> u32 {
    const OBJECT_REFERENCE_MAP: u32 = 0x011c_a304;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(
            e,
            crate::word_as(OBJECT_REFERENCE_MAP),
            crate::word_as(key)
        );
        registers OBJECT_REFERENCE_MAP, key
    )
    .u32()
}

// Typed from 0057fef0
pub fn bs_string_t_forward_to_member_string_set(e: &mut Engine, this: Ptr, text: u32) -> u32 {
    const OFFSET: u32 = 0x74;
    u32::from(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    ))
}

// Typed from 00580080
pub fn teswaterform_forward_to_member_texture_name_length(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x64;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(this.byte_add(OFFSET)))
    )
}

// Typed from 005800a0
pub fn teswaterform_forward_to_member_string_text_or_empty(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x64;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(this.byte_add(OFFSET))
        )
    )
}

// Typed from 005800c0
pub fn teswaterform_forward_to_member_pointer_assign(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) -> u32 {
    const OFFSET: u32 = 0x17c;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(OFFSET)),
            crate::word_as(object)
        )
    )
    .addr()
}

// Typed from 005800e0
pub fn ni_pointer_forward_to_member_pointer_copy(e: &mut Engine, this: Ptr, target: u32) -> u32 {
    const OFFSET: u32 = 0x17c;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(target),
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    )
}

// Typed from 005802d0
pub fn teswaterform_forward_placeable_set_flag(e: &mut Engine, this: Ptr, on: u8) {
    const ARGUMENT_2: u32 = 0x10;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(on)); words this, ARGUMENT_2, on);
}

// Typed from 005802f0
pub fn teswaterform_forward_placeable_set_flag_2(e: &mut Engine, this: Ptr, on: u8) {
    const ARGUMENT_2: u32 = 0x20;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(on)); words this, ARGUMENT_2, on);
}

// Typed from 00580310
pub fn teswaterform_forward_placeable_set_flag_3(e: &mut Engine, this: Ptr, on: u8) -> u32 {
    const ARGUMENT_2: u32 = 0x400;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(on)); registers this, ARGUMENT_2, on)
    .u32()
}

// Typed from 00580540
pub fn teswaterform_forward_placeable_set_flag_4(e: &mut Engine, this: Ptr, on: u8) {
    const ARGUMENT_2: u32 = 2;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(on)); words this, ARGUMENT_2, on);
}

// Typed from 00580560
pub fn teswaterform_forward_placeable_set_flag_5(e: &mut Engine, this: Ptr, on: u8) {
    const ARGUMENT_2: u32 = 0x80;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(on)); words this, ARGUMENT_2, on);
}

// Typed from 00580580
pub fn teswaterform_forward_placeable_set_flag_6(e: &mut Engine, this: Ptr, on: u8) {
    const ARGUMENT_2: u32 = 0x100;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(on)); words this, ARGUMENT_2, on);
}

// Typed from 005805a0
pub fn teswaterform_forward_placeable_set_flag_7(e: &mut Engine, this: Ptr, on: u8) {
    const GLOBAL_2: u32 = 0x0800_0000;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c990, crate::forms::methods::clear(e, crate::word_as(this), crate::word_as(GLOBAL_2), crate::word_as(on)); words this, GLOBAL_2, on);
}

// Typed from 00586980
pub fn tesworldspace_forward_default_location_text(e: &mut Engine) -> Ptr {
    const DEFAULT_LOCATION_OBJECT: u32 = 0x011c_a130;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(DEFAULT_LOCATION_OBJECT))
    ))
    .ptr()
}

// Typed from 0058b450
pub fn forward_7(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_4f40,
        crate::forms::lifecycle::tesdatahandler_invoke_step_470110(e, crate::word_as(this))
    );
}

// Typed from 0058b830
pub fn forward_member_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_bc00,
        crate::forms::lifecycle::destruct_21(e, crate::word_as(this))
    );
}

// Typed from 0058d670
pub fn adjust_and_forward_23(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_be60,
        crate::forms::methods::bgs_camera_shot_destruct(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0058eb10
pub fn bgs_impact_data_set_forward_to_member_memset(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x1c;
    const ARGUMENT_3: u32 = 0x30;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 00593230
pub fn run_adjust_and_forward_2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_2380,
        crate::forms::destroy::bgstextureset_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0059add0
pub fn tescaravan_forward(e: &mut Engine, this: Ptr, argument: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(argument))
    );
}

// Typed from 0059adf0
pub fn tescaravan_forward_2(e: &mut Engine, this: Ptr, argument: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(argument))
    );
}

// Typed from 0059b820
pub fn forward_8(e: &mut Engine, this: Ptr, reference: u32, flag: u8) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_ee50,
        crate::forms::object::bound_object_clone_3d(
            e,
            crate::word_as(this),
            crate::word_as(reference),
            crate::word_as(u32::from(flag))
        );
        words this, reference, u32::from(flag)
    )
}

// Typed from 005b9e80
pub fn tesscriptfunctions_forward(e: &mut Engine, value: f32) -> f32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4470,
        crate::cell_refs::operations::teswater_query_2(e, crate::word_as(value))
    )
}

// Typed from 005bbc10
pub fn tesscriptfunctions_forward_to_member(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 8;
    const TESSCRIPTFUNCTIONS_FORWARD_TO_MEMBER_TARGET: u32 = 0x004e_d900;
    e.call(
        TESSCRIPTFUNCTIONS_FORWARD_TO_MEMBER_TARGET,
        &args![this.addr().wrapping_add(OFFSET)],
    );
}

// Typed from 005bf840
pub fn tesscriptfunctions_forward_renderer_set_byte(e: &mut Engine, value: u8) {
    const RENDERER_OBJECT: u32 = 0x011c_75a4;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(RENDERER_OBJECT), crate::word_as(value)); words RENDERER_OBJECT, value);
}

// Typed from 005c0880
pub fn tesscriptfunctions_forward_to_member_controller_part_value(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    const OFFSET: u32 = 0x3e0;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_9600,
        crate::dispatch::lifecycle::get_field_10(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    )
}

// Typed from 005c53d0
pub fn tesscriptfunctions_forward_ring_y(e: &mut Engine, angle: f32) -> f32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_44b0,
        crate::cell_refs::operations::teswater_query_3(e, crate::word_as(angle))
    )
}

// Typed from 005ce040
pub fn tesscriptfunctions_forward_faction_set_flag_bits(e: &mut Engine, this: Ptr, flag: u8) {
    const FACTION_FLAG_EXPELLED: u32 = 8;
    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_c970, crate::forms::methods::clear_offset(e, crate::word_as(this), crate::word_as(FACTION_FLAG_EXPELLED), crate::word_as(u32::from(flag))); words this, FACTION_FLAG_EXPELLED, u32::from(flag));
}

// Typed from 005d1070
pub fn tesscriptfunctions_forward_actor_base_data_set_flag_bit(
    e: &mut Engine,
    this: Ptr,
    flag: u8,
) {
    const ACTOR_BASE_FLAG_0X80: u32 = 0x80;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_dd50,
        crate::forms::actor_base_data::set_flag_bit(
            e,
            crate::word_as(this),
            crate::word_as(ACTOR_BASE_FLAG_0X80),
            crate::word_as(flag), 1u8
        );
        words this, ACTOR_BASE_FLAG_0X80, flag, 1u32
    );
}

// Typed from 005d1720
pub fn tesscriptfunctions_forward_audio_mute_type(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_8480,
        crate::audio::bsaudio::bs_audio_mute_type(
            e,
            crate::word_as(this),
            crate::word_as(u32::MAX),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005d1740
pub fn tesscriptfunctions_forward_2(e: &mut Engine, this: Ptr, value: u32) {
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_84b0,
        crate::audio::bsaudio::fn_00ad84b0(
            e,
            crate::word_as(this),
            crate::word_as(u32::MAX),
            crate::word_as(value)
        )
    );
}

// Typed from 005d4c20
pub fn tesscriptfunctions_call_slot_144(e: &mut Engine, reference: Ptr, value: f32) {
    const SLOT: u32 = 0x144;
    e.vcall(reference.addr(), SLOT, &args![value, 1u32]);
}

// Typed from 005dc270
pub fn tesscriptfunctions_forward_3(e: &mut Engine, x: f32) -> f32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_6e40,
        crate::forms::region::float_acos(e, crate::word_as(x))
    )
}

// Typed from 005dc330
pub fn tesscriptfunctions_forward_4(e: &mut Engine, x: f32) -> f32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_1460,
        crate::forms::inventory_updates::globalfunc_query_crt_arc_tangent(e, crate::word_as(x))
    )
}

// Typed from 005dd7b0
pub fn tesscriptfunctions_forward_array_94_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0340,
        crate::scripts::operations::ni_t_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 005dd7d0
pub fn tesscriptfunctions_forward_array_a4_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03a0,
        crate::scripts::operations::ni_t_array_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 005dd7f0
pub fn tesscriptfunctions_forward_array_b4_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0460,
        crate::scripts::operations::ni_t_array_destruct_3(e, crate::word_as(this))
    );
}

// Typed from 005dd810
pub fn tesscriptfunctions_forward_array_c4_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_02e0,
        crate::scripts::lifecycle::tesscriptfunctions_destruct(e, crate::word_as(this))
    );
}

// Typed from 005de080
pub fn tesscriptfunctions_forward_form_flag_test(e: &mut Engine, this: Ptr) -> bool {
    const FORM_FLAG_400: u32 = 0x400;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(this), crate::word_as(FORM_FLAG_400))
    )
}

// Typed from 005dfa10
pub fn tesscriptfunctions_forward_dlc_system_utility_instance(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(super::FAMILY, 0x00af_26c0, super::platform::dlc(e); words this)
}

// Typed from 005e6490
pub fn bgs_entry_point_function_data_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6470,
        crate::forms::fields::bgsentrypointfunction_write_function_data_vtable_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 005e9690
pub fn bgsperk_forward_add_chunk_empty(e: &mut Engine, _this: Ptr) {
    const CHUNK_PRKF: u32 = 0x464b_5250;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_56d0,
        crate::forms::tesform::add_chunk(e, crate::word_as(CHUNK_PRKF))
    );
}

// Typed from 005e9860
pub fn bgs_perk_entry_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9590,
        crate::forms::run_005e::perk_entry_destruct(e, crate::word_as(this))
    );
}

// Typed from 005eaa50
pub fn bgs_entry_point_perk_entry_apply_perk_entry(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    flag: u8,
) {
    const SLOT: u32 = 0x4a4;
    e.vcall(actor.addr(), SLOT, &args![this, u32::from(flag)]);
}

// Typed from 005eaa80
pub fn bgs_entry_point_perk_entry_remove_perk_entry(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    flag: u8,
) {
    const SLOT: u32 = 0x4a8;
    e.vcall(actor.addr(), SLOT, &args![this, u32::from(flag)]);
}

// Typed from 005ec1f0
pub fn bgsquestobjective_forward(e: &mut Engine, this: Ptr) {
    const BGSQUESTOBJECTIVE_FORWARD_TARGET: u32 = 0x005e_c460;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_c460,
        crate::forms::bgsquestobjective::fn_005ec460(e, crate::word_as(this))
    );
}

// Typed from 005edaf0
pub fn forward_to_member_7(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x40;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ee60,
        crate::forms::unplaced_a_005::recipes_ragdoll::short_array_destruct(
            e,
            crate::word_as(this.byte_add(OFFSET))
        )
    );
}

// Typed from 005ef150
pub fn bs_simple_array_foot_ik_leg_data_1024_allocate(
    e: &mut Engine,
    _this: Ptr,
    count: u32,
) -> u32 {
    const STRIDE: u32 = 0x38;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count.wrapping_mul(STRIDE)))
    )
    .addr()
}

// Typed from 005ef180
pub fn bs_simple_array_foot_ik_leg_data_1024_reallocate(
    e: &mut Engine,
    _this: Ptr,
    buffer: u32,
    count: u32,
) -> u32 {
    const STRIDE: u32 = 0x38;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(
            e,
            crate::word_as(buffer),
            crate::word_as(count.wrapping_mul(STRIDE))
        )
    )
}

// Typed from 005ef330
pub fn look_ik_head_data_forward_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    const STRIDE: u32 = 0x28;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count.wrapping_mul(STRIDE)))
    )
    .addr()
}

// Typed from 005ef360
pub fn look_ik_head_data_forward_reallocate(
    e: &mut Engine,
    _this: Ptr,
    buffer: u32,
    count: u32,
) -> u32 {
    const STRIDE: u32 = 0x28;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(
            e,
            crate::word_as(buffer),
            crate::word_as(count.wrapping_mul(STRIDE))
        )
    )
}

// Typed from 005ef510
pub fn grab_ik_arm_data_forward_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    const STRIDE: u32 = 6;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count.wrapping_mul(STRIDE)))
    )
    .addr()
}

// Typed from 005ef540
pub fn grab_ik_arm_data_forward_reallocate(
    e: &mut Engine,
    _this: Ptr,
    buffer: u32,
    count: u32,
) -> u32 {
    const STRIDE: u32 = 6;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(
            e,
            crate::word_as(buffer),
            crate::word_as(count.wrapping_mul(STRIDE))
        )
    )
}

// Typed from 005f5800
pub fn call_slot_48(e: &mut Engine, this: Ptr) {
    const ARGUMENT_1: u32 = 2;
    const SLOT: u32 = 0x48;
    e.vcall(this.addr(), SLOT, &args![ARGUMENT_1]);
}

// Typed from 005f9040
pub fn tescreature_forward_form_flags_test(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 0x0002_0000;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 005f9060
pub fn tescreature_forward_form_flags_test_2(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 0x0001_0000;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 005f9080
pub fn tescreature_forward_form_flags_test_3(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 0x8000;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 005f90a0
pub fn tescreature_forward_form_flags_test_4(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 0x0008_0000;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 005fb430
pub fn tescreature_forward(e: &mut Engine, this: Ptr, buffer: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009d_ace0,
        crate::ai::lifecycle::combat_procedure_use_combat_item_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
}

// Typed from 005fbf70
pub fn ret_adjust_and_forward_20(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_18c0,
        crate::forms::actor_base::save_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 005fbf80
pub fn ret_adjust_and_forward_21(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_b270,
        crate::forms::actor_forms::tescreature_invoke_base_load_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005fbf90
pub fn ret_adjust_and_forward_22(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_16f0,
        crate::forms::actor_base::save_size(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 005fbfa0
pub fn adjust_and_forward_24(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0xdc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_78b0,
        crate::forms::destroy::tescreature_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 005fbfb0
pub fn ret_adjust_and_forward_23(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_b1e0,
        crate::forms::actor_forms::tescreature_invoke_base_save_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 005fbfc0
pub fn ret_adjust_and_forward_24(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_1b30,
        crate::forms::actor_base::load_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005fbfd0
pub fn ret_adjust_and_forward_25(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_b180,
        crate::forms::components::tescreature_query_base_changed_size(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 005fbfe0
pub fn ret_adjust_and_forward_26(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_16f0,
        crate::forms::actor_base::save_size(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 005fbff0
pub fn adjust_and_forward_25(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0xdc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_75b0,
        crate::forms::unplaced_a_005::creature_notes_misc::tes_creature_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 005fc000
pub fn ret_adjust_and_forward_27(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_18c0,
        crate::forms::actor_base::save_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 005fc010
pub fn ret_adjust_and_forward_28(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_b270,
        crate::forms::actor_forms::tescreature_invoke_base_load_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005fc020
pub fn ret_adjust_and_forward_29(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_1b30,
        crate::forms::actor_base::load_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005fc030
pub fn ret_adjust_and_forward_30(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const BASE_ADJUSTMENT: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_b180,
        crate::forms::components::tescreature_query_base_changed_size(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    )
}

// Typed from 005fc040
pub fn ret_adjust_and_forward_31(e: &mut Engine, this: Ptr, argument: u32) {
    const BASE_ADJUSTMENT: u32 = 0x90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_b1e0,
        crate::forms::actor_forms::tescreature_invoke_base_save_game(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(argument)
        )
    );
}

// Typed from 005fc840
pub fn forward_9(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_c860,
        crate::forms::actor_forms::invoke_rank_list(e, crate::word_as(this))
    );
}

// Typed from 005fd3b0
pub fn tesfaction_forward_to_member(e: &mut Engine, this: Ptr, form: u32) -> u32 {
    const OFFSET: u32 = 0x24;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_bf50,
        crate::forms::reactions::modifier(e, this.byte_add(OFFSET), form)
    )
}

// Typed from 005fe030
pub fn adjust_and_forward_26(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x24;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_db60,
        crate::forms::destroy::scalar_deleting_destructor_60(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 005fea20
pub fn tesidleform_forward_to_member_swap_short(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7a90,
        crate::magic::effect_setting::swap_half(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            0u32
        )
    );
}

// Typed from 005ff880
pub fn adjust_and_forward_27(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_e130,
        crate::forms::destroy::scalar_deleting_destructor_61(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 005ffbd0
pub fn tesidlemanager_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0b90, crate::forms::unplaced_a_006::idle_array_destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00600d70
pub fn tesidlemanager_forward_2(e: &mut Engine, this: Ptr) {
    const TESIDLEMANAGER_FORWARD_2_TARGET: u32 = 0x0060_0d90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0d90,
        crate::forms::idle_manager::string_template_map_destruct(e, crate::word_as(this))
    );
}

// Typed from 006055d0
pub fn tesnpc_forward(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_fbf0,
        crate::forms::object::register_form_model(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        );
        registers this, argument)
    .u32()
}

// Typed from 0060af60
pub fn tesnpc_forward_2(e: &mut Engine, this: Ptr, argument: u16) {
    const ARGUMENT_3: u32 = 0xf00;
    const ARGUMENT_4: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_32e0,
        crate::forms::region::set_word_field(
            e,
            crate::word_as(this),
            u32::from(argument),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
}

// Typed from 0060b1d0
pub fn tesnpc_forward_test_actor_flags(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT_2: u32 = 0x800;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1580, crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(this), crate::word_as(ARGUMENT_2)); registers this, ARGUMENT_2)
    .u32()
}

// Typed from 0060b1f0
pub fn tesnpc_forward_test_actor_flags_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT_2: u32 = 0x1000;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1580, crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(this), crate::word_as(ARGUMENT_2)); registers this, ARGUMENT_2)
    .u32()
}

// Typed from 0060b210
pub fn tesnpc_forward_3(e: &mut Engine, this: Ptr, flag: u8) {
    const ARGUMENT_2: u32 = 0x1000;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_dd50,
        crate::forms::actor_base_data::set_flag_bit(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(u32::from(flag)), 1u8
        );
        words this, ARGUMENT_2, u32::from(flag), 1u32
    );
}

// Typed from 0060bed0
pub fn tesnpc_forward_uninitialized_fill(
    e: &mut Engine,
    first: u32,
    count: u32,
    value: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0060_c2e0,
        crate::scripts::quest::fn_0060c2e0(
            e,
            crate::word_as(first),
            crate::word_as(count),
            crate::word_as(value)
        )
    );
}

// Typed from 00616dc0
pub fn forward_to_member_string_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x18;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.addr().wrapping_add(OFFSET)))
    );
}

// Typed from 00617e80
pub fn forward_10(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_7ea0,
        crate::forms::entry_conditions::fld1_update_reset_tail(e, crate::word_as(this))
    );
}

// Typed from 00618940
pub fn run_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bcf0, crate::forms::unplaced_a_006::large_array_destruct(e, crate::word_as(this)); registers this);
}

// Typed from 006189a0
pub fn tes_form_call_slot_28(e: &mut Engine, this: Ptr, value: u32) -> u8 {
    const SLOT: u32 = 0x28;
    e.vcall(this.addr(), SLOT, &args![value]).u8()
}

// Typed from 00619010
pub fn run_forward_to_member_string_set(e: &mut Engine, this: Ptr, text: Ptr) {
    const OFFSET: u32 = 0x34;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
}

// Typed from 0061cfd0
pub fn testopicinfo_forward_to_member_string_set(e: &mut Engine, this: Ptr, text: u32) {
    const OFFSET: u32 = 0x28;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
}

// Typed from 0061e760
pub fn spellitem_forward(e: &mut Engine, this: Ptr, wrapper: Ptr) -> Ptr {
    const SPELLITEM_FORWARD_TARGET: u32 = 0x0061_e780;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_e780,
        crate::forms::topic_info::response_list(e, crate::word_as(this), crate::word_as(wrapper))
    ))
    .ptr()
}

// Typed from 0061eb40
pub fn testopicinfo_forward_to_member_string_set_2(e: &mut Engine, this: Ptr, text: Ptr) {
    const OFFSET: u32 = 0x18;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
}

// Typed from 0066e910
pub fn forward_11(e: &mut Engine) {
    const GLOBAL_1: u32 = 0x011d_6124;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(GLOBAL_1))
    );
}

// Typed from 0067c670
pub fn packagedatapatrol_forward_to_member_action_release(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_da80,
        crate::forms::package_data::event_action_clear(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 006825e0
pub fn run_forward_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2600,
        crate::magic::operations::destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00682680
pub fn run_forward_3(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_26d0,
        crate::magic::lifecycle::invoke(e, crate::word_as(this))
    );
}

// Typed from 00683480
pub fn bstempeffectdebris_forward(e: &mut Engine, this: Ptr, value: u32) -> bool {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_34a0,
        crate::magic::methods::bstempeffectdebris_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    )
}

// Typed from 0068ab60
pub fn forward_12(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_ab80,
        crate::magic::lifecycle::destruct_3(e, crate::word_as(this))
    );
}

// Typed from 0068b4a0
pub fn bstempeffectsimpledecal_forward_queued_file_pointer_assign(e: &mut Engine) {
    const PRELOADED_TEXTURE_SETS: u32 = 0x011d_6c40;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x006f_74f0,
        crate::cell_refs::queue::task_pointer_assign(
            e,
            crate::word_as(PRELOADED_TEXTURE_SETS),
            0u32
        )
    );
}

// Typed from 0068e740
pub fn bstempeffectsimpledecal_forward_to_member_property_list_clear(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x24;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_4650,
        crate::forms::record_values::update_free_node(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 0070aca0
pub fn interfacemanager_forward_pointer_list_remove_all(e: &mut Engine) {
    const SCRIPT_POINTER_LIST: u32 = 0x011f_3324;
    const INTERFACEMANAGER_FORWARD_POINTER_LIST_REMOVE_ALL_TARGET: u32 = 0x004e_d900;
    e.call(
        INTERFACEMANAGER_FORWARD_POINTER_LIST_REMOVE_ALL_TARGET,
        &args![SCRIPT_POINTER_LIST],
    );
}

// Typed from 0070bba0
pub fn interfacemanager_forward_audio_pause_type(e: &mut Engine, this: Ptr) {
    const GLOBAL_2: u32 = 0x4000_0000;
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_8510,
        crate::audio::bsaudio::fn_00ad8510(
            e,
            crate::word_as(this),
            crate::word_as(GLOBAL_2), 1u8
        );
        words this, GLOBAL_2, 1u32
    );
}

// Typed from 0070bbe0
pub fn forward_13(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u32 = 6;
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_8510,
        crate::audio::bsaudio::fn_00ad8510(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2), 1u8
        );
        words this, ARGUMENT_2, 1u32
    );
}

// Typed from 0070bc00
pub fn forward_14(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u32 = 6;
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_8540,
        crate::audio::bsaudio::fn_00ad8540(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2), 1u8
        );
        words this, ARGUMENT_2, 1u32
    );
}

// Typed from 0070f670
pub fn interfacemanager_forward_to_member(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x1c8;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_1740,
        crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        );
        registers this.addr().wrapping_add(OFFSET)
    )
    .u32()
}

// Typed from 00718c70
pub fn interfacemanager_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1a30,
        crate::cell_refs::operations::bgsdecalmanager_destruct(e, crate::word_as(this))
    );
}

// Typed from 007687b0
pub fn hackingmenu_forward(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u32 = 0x0076_b2e0;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(e, this, ARGUMENT_2)
    );
}

// Typed from 0076a3d0
pub fn hackingmenu_forward_2(e: &mut Engine, this: Ptr, byte_address: Ptr) -> bool {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_0270,
        crate::interface::interface_ranges::fn_00700270(
            e,
            crate::word_as(this),
            crate::word_as(byte_address)
        )
    )
}

// Typed from 007700b0
pub fn ni_pointer_forward_to_member(e: &mut Engine, this: Ptr, object: Ptr) {
    const OFFSET: u32 = 0x64;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(object)
        )
    );
}

// Typed from 0077b2e0
pub fn hudmainmenu_forward(e: &mut Engine, _unused_this: Ptr) {
    const GLOBAL_1: u32 = 0x011d_970c;
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_f7b0,
        crate::sky::runs::pop_first_node(e, crate::word_as(GLOBAL_1))
    );
}

// Typed from 0077f5c0
pub fn hudmainmenu_forward_2(e: &mut Engine, _unused_this: Ptr) {
    const GLOBAL_1: u32 = 0x011d_970c;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(GLOBAL_1))
    );
}

// Typed from 0078d1d0
pub fn loadingmenu_forward_try_enter_critical_section(e: &mut Engine, section: Ptr) -> i32 {
    const LOADINGMENU_FORWARD_TRY_ENTER_CRITICAL_SECTION_TARGET: u32 = 0x00fd_f1b0;
    e.call(
        LOADINGMENU_FORWARD_TRY_ENTER_CRITICAL_SECTION_TARGET,
        &args![section],
    )
    .i32()
}

// Typed from 007cb560
pub fn startmenu_forward_list_box_base_destroy(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_6f80,
        crate::interface::operations::list_box_option_ptr_destruct(e, crate::word_as(this))
    );
}

// Typed from 007d1b30
pub fn startmenu_forward_float_at_object(e: &mut Engine) -> f32 {
    const GLOBAL_1: u32 = 0x011c_71ac;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(GLOBAL_1)
        )
    )
}

// Typed from 007d30d0
pub fn startmenu_forward_setting_get_bool(e: &mut Engine) -> u8 {
    const GLOBAL_1: u32 = 0x011d_8c4c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_4af0,
        crate::cell_refs::tes::fn_00454af0(e, crate::word_as(GLOBAL_1))
    )
}

// Typed from 007d6720
pub fn startmenu_forward_network_system_utility_instance(e: &mut Engine, _unused_this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00af_2c90,
        crate::crt::platform::network_utility(e)
    )
    .addr()
}

// Typed from 007d9ec0
pub fn startmenu_forward_string_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 007e8840
pub fn forward_set_box_as_checked(e: &mut Engine, this: Ptr) {
    const GLOBAL_2: u32 = 0xffff_ffff;
    engine_core::typed_call!(crate::interface::FAMILY, 0x007e_86c0, crate::interface::streams::trait_select_menu_set_box_as_checked(e, crate::word_as(this), crate::word_as(GLOBAL_2), 0u8); words this, GLOBAL_2, 0u32);
}

// Typed from 007eb8a0
pub fn vatsmenu_forward_audio_pause_type(e: &mut Engine, this: u32) {
    const ARGUMENT_2: u32 = 0x3002;
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_8510,
        crate::audio::bsaudio::fn_00ad8510(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2), 0u8
        );
        words this, ARGUMENT_2, 0u32
    );
}

// Typed from 007ec380
pub fn vatsmenu_forward_audio_resume_type(e: &mut Engine, this: u32) {
    const ARGUMENT_2: u32 = 0x3002;
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_8540,
        crate::audio::bsaudio::fn_00ad8540(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2), 0u8
        );
        words this, ARGUMENT_2, 0u32
    );
}

// Typed from 007f6a00
pub fn vatsmenu_forward_to_member_list_destruct_46ffb0(e: &mut Engine, this: u32) {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.wrapping_add(OFFSET)))
    );
}

// Typed from 007f7770
pub fn forward_15(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_04e0,
        crate::interface::interface_ranges::fn_007004e0(e, crate::word_as(this))
    );
}

// Typed from 007f9010
pub fn ni_pointer_forward_to_member_pointer_assign(e: &mut Engine, this: Ptr, object: u32) {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(OFFSET)),
            crate::word_as(object)
        )
    );
}

// Typed from 007fa200
pub fn fopipboymanager_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_9840,
        crate::interface::pipboy::init_light(e, this)
    );
}

// Typed from 007fc2b0
pub fn forenderedmenu_forward_to_member_pointer_set(e: &mut Engine, this: Ptr, texture: u32) {
    const OFFSET: u32 = 0x10;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(texture)
        )
    );
}

// Typed from 007fe910
pub fn forenderedmenuracesex_forward(e: &mut Engine, this: Ptr, argument: u32) {
    engine_core::abi::RetVal::into_ret(
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_f180, crate::interface::character_menus::race_sex_menu_set_active_list(e, crate::word_as(this), crate::word_as(argument)); words this, argument),
    );
}

// Typed from 007fe930
pub fn forenderedmenuracesex_forward_2(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_d040,
        crate::sky::state::word_at_14(e, crate::word_as(this))
    )
}

// Typed from 007ff8c0
pub fn forenderedterminal_forward(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_f8e0,
        crate::interface::rendered::has_flag_4000(e, crate::word_as(this))
    )
}

// Typed from 007ffad0
pub fn forenderedterminal_forward_2(e: &mut Engine, _this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    )
}

// Typed from 007ffb60
pub fn forenderedterminal_forward_3(e: &mut Engine, value: u32) {
    const GLOBAL_1: u32 = 0x011f_9148;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(GLOBAL_1),
            crate::word_as(value)
        )
    );
}

// Typed from 00815360
pub fn playercharacter_call_slot_20(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x20;
    e.vcall(this.addr(), SLOT, &args![]);
}

// Typed from 0081d390
pub fn magic_shader_hit_effect_init_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_be50,
        crate::magic::methods::magic_hit_effect_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0081d9d0
pub fn magic_shader_hit_effect_init_load_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_bf20,
        crate::magic::effect_processing::magic_hit_effect_init_load_game_ov2(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
}

// Typed from 008264b0
pub fn paralysis_effect_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c810, crate::magic::effect_updates::value_modifier_effect_finish(e, crate::word_as(this)); registers this);
}

// Typed from 00826550
pub fn paralysis_effect_finish_init_load_game(e: &mut Engine, this: Ptr, actor: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082cd10, crate::magic::effect_updates::value_modifier_effect_finish_init_load_game(e, crate::word_as(this), crate::word_as(actor)); registers this, actor);
}

// Typed from 00829b90
pub fn vampirism_effect_copy_data(e: &mut Engine, this: Ptr, target: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4090,
        crate::magic::active_effect::active_effect_copy_data(
            e,
            crate::word_as(this),
            crate::word_as(target)
        )
    );
}

// Typed from 0082f190
pub fn forward_to_member_8(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x10c;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1b0,
        crate::main_unit::lifecycle::invoke_enter_critical_section(
            e,
            crate::word_as(this.byte_add(OFFSET))
        )
    );
}

// Typed from 0082f1d0
pub fn forward_to_member_9(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x10c;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(
            e,
            crate::word_as(this.byte_add(OFFSET))
        )
    );
}

// Typed from 008373f0
pub fn forward_16(e: &mut Engine, this: Ptr) {
    const FORWARD_16_TARGET: u32 = 0x0083_7410;
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_7410,
        crate::audio::run_008373f0::fn_00837410(e, crate::word_as(this))
    );
}

// Typed from 0083e0a0
pub fn forward_to_member_10(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x18;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(this.byte_add(OFFSET)))
    )
}

// Typed from 00843220
pub fn bgsreconstructformsinallfilesmap_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4ff0,
        crate::dispatch::operations::bs_scrap_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 00844500
pub fn forward_to_member_11(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xc;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_5260,
        crate::save::run_00845230::fn_00845260(e, crate::word_as(this.byte_add(OFFSET)))
    ))
    .ptr()
}

// Typed from 00857210
pub fn tessaveloadgame_forward_file_flush(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_15a0,
        crate::crt::ni_file::flush(e, crate::word_as(this))
    );
}

// Typed from 00857350
pub fn tessaveloadgame_forward_init_array_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3d60,
        crate::forms::lifecycle::tessaveloadgame_destruct(e, crate::word_as(this))
    );
}

// Typed from 00857ba0
pub fn tessaveloadgame_forward_file_read(
    e: &mut Engine,
    _this: Ptr,
    file: Ptr,
    buffer: Ptr,
    size: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2d80,
        crate::forms::file_records::tesdatahandler_update_frame_bytes(
            e,
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    )
}

// Typed from 0085fbb0
pub fn bs_file_forward_bsfile_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_f240,
        crate::archives::files::destruct(e, crate::word_as(this))
    );
}

// Typed from 00860e00
pub fn tessaveloadgame_forward_strpbrk(e: &mut Engine, text: Ptr, set: Ptr) -> Ptr {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00ec_bf20, crate::nimain::string::strpbrk(e, crate::word_as(text), crate::word_as(set)); registers text, set)
        .ptr()
}

// Typed from 008640e0
pub fn ni_t_large_primitive_array_forward_array_destruct_body(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_4100,
        crate::dispatch::lifecycle::destruct_6(e, crate::word_as(this))
    );
}

// Typed from 00867270
pub fn bgs_movie_player_pause_music(e: &mut Engine, _this: Ptr) {
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_05e0,
        crate::audio::media::fallout_audio_media_media_pause(e)
    );
}

// Typed from 00867280
pub fn bgs_movie_player_unpause_music(e: &mut Engine, _this: Ptr) {
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_0610,
        crate::audio::media::fallout_audio_media_media_un_pause(e)
    );
}

// Typed from 0087a0c0
pub fn seen_data_save_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET: u32 = 4;
    const ARGUMENT_3: u32 = 0x20;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
}

// Typed from 0087a0e0
pub fn seen_data_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET: u32 = 4;
    const ARGUMENT_3: u32 = 0x20;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 0087a770
pub fn forward_word_at_0xc_is_zero(e: &mut Engine, queue: Ptr) -> bool {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_b080,
        crate::pathing::vertex_map::map_is_empty(e, crate::word_as(queue))
    )
}

// Typed from 0087d5e0
pub fn forward_17(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_1cc0,
        crate::ai::mobile_object::face_reference(
            e,
            crate::word_as(this),
            crate::word_as(word)
        );
        registers this, word)
    .u32()
}

// Typed from 008c7270
pub fn forward_element_destruct_body(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(e, crate::word_as(this))
    );
}

// Typed from 008c7490
pub fn ailineartaskthreadmanager_forward_to_member_semaphore_wait(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x3c;
    const AILINEARTASKTHREADMANAGER_FORWARD_TO_MEMBER_SEMAPHORE_WAIT_TARGET: u32 = 0x0044_24e0;
    e.call(
        AILINEARTASKTHREADMANAGER_FORWARD_TO_MEMBER_SEMAPHORE_WAIT_TARGET,
        &args![this.addr().wrapping_add(OFFSET)],
    );
}

// Typed from 008c8a50
pub fn actor_update_task_data_handle_end_message(e: &mut Engine, _this: Ptr, _unused_1: u32) {
    const GLOBAL_1: u32 = 0x011d_fc38;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(GLOBAL_1))
    );
}

// Typed from 008c9fb0
pub fn ai_task_thread_release_semaphore(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x30;
    const AI_TASK_THREAD_RELEASE_SEMAPHORE_TARGET: u32 = 0x0044_2550;
    e.call(
        AI_TASK_THREAD_RELEASE_SEMAPHORE_TARGET,
        &args![this.addr().wrapping_add(OFFSET)],
    );
}

// Typed from 008d47d0
pub fn creature_forward_refr_set_3d(e: &mut Engine, this: Ptr, node: u32, flag: u8) {
    const CREATURE_FORWARD_REFR_SET_3D_TARGET: u32 = 0x0057_02e0;
    e.call(
        CREATURE_FORWARD_REFR_SET_3D_TARGET,
        &args![this, node, u32::from(flag)],
    );
}

// Typed from 008d8400
pub fn middle_high_process_set_run_once_procedure_index(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0xe4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 008d8440
pub fn middle_high_process_add_to_run_once_procedure_index(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0xe4;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_bb50,
        crate::animation::bs_group::fn_0049bb50(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 008d98c0
pub fn highprocess_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_afe0,
        crate::cell_refs::operations::modelloader_construct_14(
            e,
            crate::word_as(this),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 008daef0
pub fn high_process_free_up_special_idle(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const ARGUMENT_1: u32 = 0x800;
    const SLOT: u32 = 0x614;
    e.vcall(this.addr(), SLOT, &args![ARGUMENT_1]);
}

// Typed from 008dbda0
pub fn pathing_location_forward_to_member(e: &mut Engine, this: Ptr, location: Ptr) {
    const OFFSET: u32 = 0xb0;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_cce0,
        crate::pathing::location::assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(location)
        )
    );
}

// Typed from 008df000
pub fn highprocess_forward_to_member(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x34;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_2c00,
        crate::pathing::pathfind_accessors::location_set_flag_2(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 008e0ad0
pub fn highprocess_forward_2(e: &mut Engine, this: Ptr, actor: Ptr, value: f32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008f_31d0,
        crate::ai::active_process::follow_one_hour(e, this.cast(), actor, value.to_bits(), 1)
    );
}

// Typed from 00905ae0
pub fn highprocess_forward_message_holder_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009b_c890,
        crate::ai::projectile::fn_009bc890(e, crate::word_as(this), 0u32)
    );
}

// Typed from 00905b90
pub fn adjust_and_forward_28(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f980,
        crate::ai::destroy::highprocess_scalar_deleting_destructor_1(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00905c30
pub fn lipsyncbackgroundmanager_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cea0,
        crate::lockfree::queued_files::destroy_entry(e, crate::word_as(this))
    );
}

// Typed from 00905e00
pub fn lip_task_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> bool {
    const GLOBAL_4: u32 = 0x0108_8634;
    const LIP_TASK_GET_DESCRIPTION_TARGET: u32 = 0x00c3_d0e0;
    e.call(
        LIP_TASK_GET_DESCRIPTION_TARGET,
        &args![this, buffer, size, GLOBAL_4],
    )
    .bool()
}

// Typed from 009060f0
pub fn lipsyncbackgroundmanager_call_slot_14(e: &mut Engine, this: Ptr, key: u32) {
    const SLOT: u32 = 0x14;
    e.vcall(this.addr(), SLOT, &args![key]);
}

// Typed from 009157c0
pub fn middlehighprocess_forward_to_member_queued_file_pointer_release(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x14;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 00915ef0
pub fn middlehighprocess_forward_actor_byte_70(e: &mut Engine, _this: Ptr, actor: u32) -> u8 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008b_3b90,
        crate::ai::actor_pathing::is_pathing_failed(e, crate::word_as(actor))
    ))
    .u8()
}

// Typed from 009177a0
pub fn middle_high_process_process_accompany(e: &mut Engine, this: Ptr, actor: u32) {
    const ARGUMENT_3: u32 = 0x101;
    const SLOT: u32 = 0x298;
    e.vcall(this.addr(), SLOT, &args![actor, 1u32, ARGUMENT_3, 0u32]);
}

// Typed from 0091c7c0
pub fn middle_high_process_cast_ability(
    e: &mut Engine,
    _this: Ptr,
    caster: u32,
    spell: u32,
    flag: u8,
) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5600,
        crate::magic::magic_caster::magic_caster_cast_ability(
            e,
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(u32::from(flag))
        );
        words caster, spell, u32::from(flag)
    );
}

// Typed from 0091c7e0
pub fn middle_high_process_transfer_disease(
    e: &mut Engine,
    _this: Ptr,
    caster: u32,
    first: u32,
    second: u32,
    flag: u8,
) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_57a0,
        crate::magic::magic_caster::magic_caster_transfer_disease(
            e,
            crate::word_as(caster),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(u32::from(flag))
        );
        words caster, first, second, u32::from(flag)
    );
}

// Typed from 0091f100
pub fn middle_high_process_process_steal(e: &mut Engine, this: Ptr, actor: u32) {
    const SLOT: u32 = 0x7c8;
    e.vcall(this.addr(), SLOT, &args![actor, 0u32]);
}

// Typed from 00922ad0
pub fn middle_high_process_process_get_up_one_hour(e: &mut Engine, _this: Ptr, actor: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0088_d640,
        crate::ai::actor_p2_equip::get_out_of_furniture_quick(e, crate::word_as(actor))
    );
}

// Typed from 00928d00
pub fn middlehighprocess_forward_to_member_controller_set_value_450(
    e: &mut Engine,
    this: u32,
    value: u32,
) {
    const OFFSET: u32 = 0x450;
    const MIDDLEHIGHPROCESS_FORWARD_TO_MEMBER_CONTROLLER_SET_VALUE_450_TARGET: u32 = 0x004a_3f10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(
            e,
            crate::word_as(this.wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 00937b30
pub fn modifierlist_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_70b0,
        crate::ai::combat_decisions::modifier_list_delete_all_modifiers(e, crate::word_as(this))
    );
}

// Typed from 00937d50
pub fn forward_18(e: &mut Engine, this: Ptr, _unused_1: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_70b0,
        crate::ai::combat_decisions::modifier_list_delete_all_modifiers(e, crate::word_as(this))
    );
}

// Typed from 00938160
pub fn forward_set_or_clear_flag_mask(e: &mut Engine, this: Ptr, set: u8) {
    const FLAG_MASK_8000000: u32 = 0x0800_0000;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_b370,
        crate::scene::trees::set_flag(
            e,
            crate::word_as(this),
            crate::word_as(set),
            crate::word_as(FLAG_MASK_8000000)
        );
        words this, set, FLAG_MASK_8000000
    );
}

// Typed from 00939680
pub fn playercharacter_call_slot_20_2(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x20;
    e.vcall(this.addr(), SLOT, &args![]);
}

// Typed from 009397e0
pub fn actor_controls_disabled(e: &mut Engine, this: Ptr) -> u8 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x005a_03f0,
        crate::game_update::readers::controls_disabled(e, crate::word_as(this), 1u32); registers this, 1u32
    ).u8()
}

// Typed from 0093d4f0
pub fn playercharacter_forward(e: &mut Engine) -> u8 {
    const GLOBAL_1: u32 = 0x011c_3c10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_4af0,
        crate::cell_refs::tes::fn_00454af0(e, crate::word_as(GLOBAL_1))
    )
}

// Typed from 0094c380
pub fn playercharacter_forward_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1370,
        crate::havok::cell_mopp::set_caster_world(e, this, 0)
    );
}

// Typed from 0094c640
pub fn playercharacter_forward_modifier_item_getter(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> f32 {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0088_0660,
        crate::ai::actor_steps::modifier_value(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        );
        words this, first, second
    )
}

// Typed from 0094c660
pub fn playercharacter_forward_modifier_item_setter(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: f32,
) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0088_0690,
        crate::ai::actor_core_values::add_modifier(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        );
        words this, first, second
    );
}

// Typed from 0094c870
pub fn playercharacter_forward_magic_caster_cast_ability(
    e: &mut Engine,
    this: Ptr,
    ability: u32,
    flag: u8,
) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5600,
        crate::magic::magic_caster::magic_caster_cast_ability(
            e,
            crate::word_as(this),
            crate::word_as(ability),
            crate::word_as(flag)
        );
        words this, ability, flag
    );
}

// Typed from 0094c890
pub fn playercharacter_forward_magic_caster_transfer_disease(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    flag: u8,
) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_57a0,
        crate::magic::magic_caster::magic_caster_transfer_disease(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(flag)
        );
        words this, first, second, flag
    );
}

// Typed from 0094ca20
pub fn playercharacter_forward_magic_target_add_target(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    flag: u8,
) -> u8 {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_30f0,
        crate::magic::magic_target_adding::add_target(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(flag)
        ); registers this, first, second, third, flag
    )
    .u8()
}

// Typed from 0094fce0
pub fn playercharacter_forward_to_member_process_lists_print_lists(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    const OFFSET: u32 = 0x878;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0094fd10
pub fn character_progression_forward_to_member_character_progression_reward_experience(
    e: &mut Engine,
    this: Ptr,
    amount: u32,
) {
    const OFFSET: u32 = 0x878;
    let progression = this.addr().wrapping_add(OFFSET);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_5100,
        crate::ai::process_actions::character_progression_reward_experience(
            e,
            crate::word_as(progression),
            crate::word_as(amount)
        )
    );
}

// Typed from 0095ee60
pub fn playercharacter_forward_3(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5800,
        crate::interface::interface_cpp::fn_00705800(e);
        registers )
    .u32()
}

// Typed from 0096a730
pub fn forward_19(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a750,
        crate::ai::lifecycle::destruct_3(e, crate::word_as(this))
    );
}

// Typed from 0096a930
pub fn forward_20(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_ad00,
        crate::ai::lifecycle::destruct_4(e, crate::word_as(this))
    );
}

// Typed from 00978ed0
pub fn ni_pointer_forward_to_member_2(e: &mut Engine, this: Ptr, pointer: u32) -> u32 {
    const OFFSET: u32 = 0x120;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.byte_add(OFFSET)),
            crate::word_as(pointer)
        )
    )
}

// Typed from 00978f10
pub fn forward_21(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(crate::interface::FAMILY, 0x0077_eac0, crate::interface::methods::hudmainmenu_test_global(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00979bb0
pub fn run_forward_4(e: &mut Engine, this: Ptr, flags: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_4ff0,
        crate::ai::projectile::projectile_save_game(e, crate::word_as(this), crate::word_as(flags))
    );
}

// Typed from 00979f50
pub fn combataction_forward_to_member_list_find(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    out: u32,
) -> bool {
    const OFFSET: u32 = 0xc;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a410,
        crate::ai::actor_state::test_node_next_2(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(key),
            crate::word_as(out)
        )
    )
}

// Typed from 0097adc0
pub fn forward_to_member_list_add(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    const OFFSET: u32 = 0x14;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a2b0,
        crate::ai::combat_groups::update_operator_new(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
}

// Typed from 0097ade0
pub fn forward_to_member_list_add_2(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a2b0,
        crate::ai::combat_groups::update_operator_new(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
}

// Typed from 0097bc60
pub fn combatactions_forward_to_member_list_add(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    const OFFSET: u32 = 0x1c;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a2b0,
        crate::ai::combat_groups::update_operator_new(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
}

// Typed from 0097c070
pub fn combatactions_forward_to_member_list_remove(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0xc;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a340,
        crate::ai::actor_state::update_list_remove(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 0097c240
pub fn combatactions_forward_to_member_list_remove_2(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 0x14;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a340,
        crate::ai::actor_state::update_list_remove(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 0097c260
pub fn combatactions_forward_to_member_list_remove_3(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a340,
        crate::ai::actor_state::update_list_remove(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 0097c470
pub fn combatactions_forward(e: &mut Engine, this: Ptr) {
    const COMBATACTIONS_FORWARD_TARGET: u32 = 0x0097_9c80;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9c80,
        crate::ai::run_00979510::fn_00979c80(e, crate::word_as(this))
    );
}

// Typed from 0097fd40
pub fn combatcontroller_forward(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 3;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 00982610
pub fn run_forward_5(e: &mut Engine, this: Ptr) {
    const RUN_FORWARD_5_TARGET: u32 = 0x00aa_5460;
    e.call(RUN_FORWARD_5_TARGET, &args![this]);
}

// Typed from 00984390
pub fn run_forward_to_member_list_add(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    const OFFSET: u32 = 0xc;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a2b0,
        crate::ai::combat_groups::update_operator_new(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
}

// Typed from 0098ebc0
pub fn combatgroup_forward_search_location_slot(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_f670,
        crate::pathing::portal_edge_swap::element_at(
            e,
            crate::word_as(this),
            crate::word_as(index)
        )
    )
}

// Typed from 0098efa0
pub fn bs_simple_array_combat_target_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    const STRIDE: u32 = 0x68;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count.wrapping_mul(STRIDE)))
    )
    .addr()
}

// Typed from 0098efd0
pub fn bs_simple_array_combat_target_reallocate(
    e: &mut Engine,
    _this: Ptr,
    buffer: u32,
    count: u32,
) -> u32 {
    const STRIDE: u32 = 0x68;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(
            e,
            crate::word_as(buffer),
            crate::word_as(count.wrapping_mul(STRIDE))
        )
    )
}

// Typed from 0098f280
pub fn combatgroup_forward_array_realloc_bytes(
    e: &mut Engine,
    _this: Ptr,
    buffer: u32,
    count: u32,
) -> u32 {
    const STRIDE: u32 = 0x14;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(
            e,
            crate::word_as(buffer),
            crate::word_as(count.wrapping_mul(STRIDE))
        )
    )
}

// Typed from 00990a80
pub fn combatgroupstrategy_forward_to_member_array_element(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> Ptr {
    const OFFSET: u32 = 0x28;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4160,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(index)
        )
    ))
    .ptr()
}

// Typed from 00990aa0
pub fn combatgroupstrategy_forward_to_member_array_element_2(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> Ptr {
    const OFFSET: u32 = 0x18;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_4160,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(index)
        )
    ))
    .ptr()
}

// Typed from 00991130
pub fn forward_22(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_3880,
        crate::ai::lifecycle::combatmanager_destruct(e, crate::word_as(this))
    );
}

// Typed from 00993bf0
pub fn combatmanager_forward_to_member(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xc;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_3cd0,
        crate::ai::lifecycle::combatmanager_query_operator_new(
            e,
            crate::word_as(this.byte_add(OFFSET))
        )
    ))
    .ptr()
}

// Typed from 00995870
pub fn combatplanner_forward_to_member(e: &mut Engine, this: Ptr) -> bool {
    const OFFSET: u32 = 0x14;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6330,
        crate::bs_core::lock_ops::fn_00aa6330(e, crate::word_as(this.byte_add(OFFSET)))
    ))
    .bool()
}

// Typed from 00995890
pub fn combatplanner_forward_to_member_2(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x14;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_62e0,
        crate::bs_core::lock_ops::fn_00aa62e0(e, crate::word_as(this.byte_add(OFFSET)))
    );
}

// Typed from 00996ed0
pub fn combat_procedure_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET: u32 = 8;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(OFFSET)),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
}

// Typed from 00996ef0
pub fn combat_procedure_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET: u32 = 8;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(OFFSET)),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 009989d0
pub fn combatstate_forward(e: &mut Engine, this: u32) -> bool {
    const ARGUMENT_2: u32 = 0x10;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_28c0,
        crate::ai::methods::combatmanager_get_step(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 00999100
pub fn combatstate_forward_2(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u32 = 3;
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_96b0,
        crate::env::loadedareabound::fn_006296b0(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
}

// Typed from 0099b520
pub fn combatstate_forward_3(e: &mut Engine, this: Ptr, space: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(this),
            crate::word_as(space)
        )
    );
}

// Typed from 0099c210
pub fn combatstate_forward_to_member(e: &mut Engine, this: u32) {
    const OFFSET: u32 = 0x14;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6060,
        crate::bs_core::bsreadwritelock::bs_read_write_lock_lock_for_write(
            e,
            crate::word_as(this.wrapping_add(OFFSET))
        )
    );
}

// Typed from 009a1240
pub fn combatstate_forward_4(e: &mut Engine, this: u32) -> u32 {
    const ARGUMENT_2: u32 = 4;
    engine_core::typed_call!(crate::ai::FAMILY, 0x0099_28c0, crate::ai::methods::combatmanager_get_step(e, crate::word_as(this), crate::word_as(ARGUMENT_2)); registers this, ARGUMENT_2)
        .u32()
}

// Typed from 009a3280
pub fn combatstate_forward_5(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_52c0,
        crate::ai::methods::highprocess_get_offset(e, crate::word_as(this), crate::word_as(index))
    ))
    .ptr()
}

// Typed from 009ab9a0
pub fn continuous_beam_projectile_set_kill(e: &mut Engine, this: Ptr, _unused_0: u32) {
    const ARGUMENT_2: u32 = 0x20;
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), crate::word_as(ARGUMENT_2), 1u8); words this, ARGUMENT_2, 1u32);
}

// Typed from 009ac170
pub fn explosion_forward_to_member(e: &mut Engine, this: Ptr, cause: Ptr) -> u32 {
    const OFFSET: u32 = 0xd0;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(cause)
        )
    )
}

// Typed from 009ac9a0
pub fn explosion_call_slot_c4(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0xc4;
    e.vcall(this.addr(), SLOT, &args![1u32]);
}

// Typed from 009afc10
pub fn explosion_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1100,
        crate::havok::camera_caster::cd_point_collector_destructor(e, crate::word_as(this))
    );
}

// Typed from 009afc30
pub fn explosion_forward_to_member_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 8;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8b50,
        crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(this.addr().wrapping_add(OFFSET)))
    ))
    .ptr()
}

// Typed from 009afc50
pub fn explosion_forward_to_member_3(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x14;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8b50,
        crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(this.addr().wrapping_add(OFFSET)))
    )
}

// Typed from 009b2770
pub fn explosion_forward_2(e: &mut Engine, this: Ptr, value: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_2d60,
        crate::ai::mobile_object::finish_load_ov2(e, crate::word_as(this), crate::word_as(value))
    );
}

// Typed from 009b2db0
pub fn explosion_forward_3(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c530,
        crate::cell_refs::lifecycle::tesobjectrefr_invoke_in_order(e, crate::word_as(this))
    );
}

// Typed from 009cafc0
pub fn combat_procedure_attack_grenade_shutdown(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_6ea0,
        crate::ai::operations::combat_procedure_clear_look_at_target(e, crate::word_as(this))
    );
}

// Typed from 009cc4b0
pub fn combatprocedureattackmelee_forward(e: &mut Engine, this: Ptr, value: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
}

// Typed from 009d1dc0
pub fn disarmed(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const TEXT_DISARMED: u32 = 0x0109_0f38;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_aac0,
        crate::ai::lifecycle::combatprocedureactivateobject_initialize_field_c(
            e,
            crate::word_as(this),
            crate::word_as(TEXT_DISARMED)
        )
    );
}

// Typed from 009d3370
pub fn combatprocedurebeincover_forward_to_member(e: &mut Engine, this: Ptr) -> bool {
    const OFFSET: u32 = 0x14;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4820,
        crate::pathing::cover_request::cover_height_is_2(e, crate::word_as(this.byte_add(OFFSET)))
    )
}

// Typed from 009d7c00
pub fn combat_state_forward_to_member_state_copy_record(e: &mut Engine, this: u32, value: u32) {
    const OFFSET: u32 = 0x128;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_7520,
        crate::ai::actor_state::combat_cover_search_info_update_word_count(
            e,
            crate::word_as(this.wrapping_add(OFFSET)),
            crate::word_as(value)
        )
    );
}

// Typed from 009e9c10
pub fn forward_23(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009e_9c30,
        crate::ai::lifecycle::ni_t_array_actor_destructor(e, crate::word_as(this))
    );
}

// Typed from 009ea680
pub fn player_mover_init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009d_f8c0,
        crate::ai::actor_mover::init_load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
}

// Typed from 009ed010
pub fn forward_24(e: &mut Engine, this: Ptr, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9a90,
        crate::forms::package_save::init_load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
}

// Typed from 009f6190
pub fn sandboxpackage_forward(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0055_8dd0,
        crate::pathing::navmesh::triangle_at(e, crate::word_as(this), crate::word_as(index))
    ))
    .ptr()
}

// Typed from 009f87b0
pub fn tes_package_forward(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_96c0,
        crate::forms::package_save::after_load(e, crate::word_as(this))
    );
}

// Typed from 009f8a80
pub fn spectatorpackage_forward(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009f_8ac0,
        crate::ai::methods::spectatorpackage_get_array_buffer(
            e,
            crate::word_as(this),
            crate::word_as(index)
        )
    ))
    .ptr()
}

// Typed from 009f8d60
pub fn bs_simple_array_spectator_threat_info_allocate(
    e: &mut Engine,
    _this: Ptr,
    count: u32,
) -> u32 {
    const STRIDE: u32 = 0x34;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count.wrapping_mul(STRIDE)))
    )
    .addr()
}

// Typed from 009f8d90
pub fn bs_simple_array_spectator_threat_info_reallocate(
    e: &mut Engine,
    _this: Ptr,
    buffer: u32,
    count: u32,
) -> u32 {
    const STRIDE: u32 = 0x34;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(
            e,
            crate::word_as(buffer),
            crate::word_as(count.wrapping_mul(STRIDE))
        )
    )
}

// Typed from 009f9968
pub fn forward_25(e: &mut Engine, options: u32) {
    const FORWARD_25_TARGET: u32 = 0x00fd_f3c8;
    e.call(FORWARD_25_TARGET, &args![options]);
}

// Typed from 009f9d50
pub fn forward_26(e: &mut Engine, this: Ptr, arg: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_9c80,
        crate::dispatch::components::e_outofmemory_query_e_outofmemory(
            e,
            crate::word_as(this),
            crate::word_as(arg)
        )
    )
}

// Typed from 009fdd50
pub fn adjust_and_forward_29(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 8;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_ddd0,
        crate::dispatch::operations::c_async_output_pin_destruct_2(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00a22640
pub fn forward_to_member_string_set_text(e: &mut Engine, this: u32) -> u32 {
    const OFFSET: u32 = 0x38;
    u32::from(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.wrapping_add(OFFSET)),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ))
}

// Typed from 00a25e00
pub fn filetime_forward_to_member_import_compare_file_time(
    e: &mut Engine,
    first: u32,
    second: u32,
) -> i32 {
    const OFFSET: u32 = 4;
    const FILETIME_FORWARD_TO_MEMBER_IMPORT_COMPARE_FILE_TIME_TARGET: u32 = 0x00fd_f06c;
    e.call(
        FILETIME_FORWARD_TO_MEMBER_IMPORT_COMPARE_FILE_TIME_TARGET,
        &args![first.wrapping_add(OFFSET), second.wrapping_add(OFFSET)],
    )
    .i32()
}

// Typed from 00a2f8a0
pub fn forward_27(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_cfe0, crate::nimain::time_controller::copy_members(e, crate::word_as(this), crate::word_as(first), crate::word_as(second)); registers this, first, second);
}

// Typed from 00a57620
pub fn forward_28(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00a3_8ef0,
        crate::particles::modifier_ctlr::copy_members(e, this, first, second);
        registers this, first, second
    );
}

// Typed from 00a5d7a0
pub fn forward_29(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c290, crate::nimain::object_net::copy_members(e, crate::word_as(this), crate::word_as(first), crate::word_as(second)); registers this, first, second);
}

// Typed from 00aa0ab0
pub fn forward_30(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00aa_1000,
        crate::animation::forwarding::ni_key_based_interpolator_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 00aa0ad0
pub fn forward_31(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_1fe0,
        crate::nimain::skin_partition::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        );
        registers this, stream
    )
    .bool()
}

// Typed from 00aa2ea0
pub fn forward_mem_stream_write_body(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    count: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_2dd0,
        crate::crt::ni_mem_stream::write_body(
            e,
            crate::word_as(this),
            crate::word_as(source),
            crate::word_as(count)
        )
    )
}

// Typed from 00ad6690
pub fn forward_copy_strings(e: &mut Engine, first: u32, last: u32, dest: u32) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x00ad_5a80,
        super::unplaced_b_g4_a::fn_00ad5a80(e, first, last, dest, 0u32, 0u32, 0u32)
    )
}

// Typed from 00afe590
pub fn forward_build_file_list(e: &mut Engine, first: u32, second: u32, third: u32) -> u32 {
    const ARGUMENT_3: u32 = 0xffff;
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_e420,
        crate::archives::finder::build_file_list(
            e,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(ARGUMENT_3),
            crate::word_as(third)
        )
    )
}

// Typed from 00b49050
pub fn forward_free_2(e: &mut Engine, _unused_opaque: u32, block: u32) {
    const FORWARD_FREE_2_TARGET: u32 = 0x00ec_d291;
    e.call(FORWARD_FREE_2_TARGET, &args![block]);
}

// Typed from 00ba8650
pub fn forward_32(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_6780, crate::shader::lighting_links::link(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u32()
}

// Typed from 00ba8660
pub fn forward_33(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_8ed0, crate::shader::lighting_textures::save(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u32()
}

// Typed from 00ba87d0
pub fn forward_34(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d470, crate::nimain::object::is_equal(e, crate::word_as(this), crate::word_as(other)); registers this, other).bool()
}

// Typed from 00bc3770
pub fn forward_35(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_8a80,
        crate::shader::creators::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .bool()
}

// Typed from 00be08b0
pub fn forward_thunk_target(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_14b0,
        crate::shader::d3d_render_state_group::d3d_shader_recreate_renderer_data(e, this)
    );
}

// Typed from 00c04950
pub fn forward_36(e: &mut Engine, _this: Ptr) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00b4_f510, crate::dispatch::methods::initialize_globals_4(e); registers ).u32()
}

// Typed from 00c1a390
pub fn tall_grass_tri_strips_forward_strips_create_clone(
    e: &mut Engine,
    this: Ptr,
    process: u32,
) -> u32 {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1db0, crate::nimain::tri_strips::create_clone(e, crate::word_as(this), crate::word_as(process)); registers this, process)
    .u32()
}

// Typed from 00c1a630
pub fn forward_shape_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_4640, crate::nimain::tri_shape::create_clone(e, crate::word_as(this), crate::word_as(process)); registers this, process)
        .u32()
}

// Typed from 00c64da0
pub fn attach_point_pair_set_first(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_ba10,
        crate::cell_refs::reference_lifecycle::modelloader_initialize(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    )
    .addr()
}

// Typed from 00c64dc0
pub fn attach_point_pair_set_second(e: &mut Engine, this: Ptr, source: Ptr) -> u32 {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_ba10,
        crate::cell_refs::reference_lifecycle::modelloader_initialize(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(source)
        )
    )
    .addr()
}

// Typed from 00c65160
pub fn ni_stream_forward(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b3b0,
        crate::nimain::extra_data::link_object(e, this, stream)
    );
}

// Typed from 00c65290
pub fn bs_attach_points_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b3d0,
        crate::nimain::extra_data::is_equal(e, this, other);
        registers this, other
    )
    .u8()
}

// Typed from 00c657f0
pub fn forward_37(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_ba30,
        crate::havok::shape_resources::copy_collision_members(e, this.cast(), first.cast(), second)
    );
}

// Typed from 00c66240
pub fn bhk_world_set_hk_object(e: &mut Engine, this: Ptr, hk_object: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c50,
        crate::havok::methods::bhk_ref_object_set_hk_object(
            e,
            crate::word_as(this),
            crate::word_as(hk_object)
        )
    );
}

// Typed from 00c66630
pub fn bhk_on_startup_callback_delete_adjustor_8(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const BASE_ADJUSTMENT: u32 = 8;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00df_f470, crate::havok::methods::delete_six_interface_object(e, crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)), crate::word_as(flags)); registers this.addr().wrapping_sub(BASE_ADJUSTMENT), flags))
    .ptr()
}

// Typed from 00c66640
pub fn bhk_on_startup_callback_delete_adjustor_12(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const BASE_ADJUSTMENT: u32 = 0xc;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00df_f470, crate::havok::methods::delete_six_interface_object(e, crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)), crate::word_as(flags)); registers this.addr().wrapping_sub(BASE_ADJUSTMENT), flags))
    .ptr()
}

// Typed from 00c66650
pub fn bhk_on_startup_callback_delete_adjustor_16(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const BASE_ADJUSTMENT: u32 = 0x10;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00df_f470, crate::havok::methods::delete_six_interface_object(e, crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)), crate::word_as(flags)); registers this.addr().wrapping_sub(BASE_ADJUSTMENT), flags))
    .ptr()
}

// Typed from 00c66660
pub fn bhk_on_startup_callback_delete_adjustor_20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const BASE_ADJUSTMENT: u32 = 0x14;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00df_f470, crate::havok::methods::delete_six_interface_object(e, crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)), crate::word_as(flags)); registers this.addr().wrapping_sub(BASE_ADJUSTMENT), flags))
    .ptr()
}

// Typed from 00c66be0
pub fn bhk_world_scale_origin(e: &mut Engine, this: Ptr, input: Ptr) {
    const OFFSET: u32 = 0x60;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(
            e,
            crate::word_as(input),
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 00c6b5e0
pub fn bhk_ni_collision_object_set_scene_graph_object(e: &mut Engine, this: Ptr, arg: Ptr) {
    {
        let arg0 = this;
        let arg1 = arg;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_10b0, crate::nimain::collision_object::set_scene_graph_object(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
}

// Typed from 00c75f40
pub fn bhkragdollcontroller_forward_memory_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const STRIDE: u32 = 4;
    const BHKRAGDOLLCONTROLLER_FORWARD_MEMORY_ALLOCATE_TARGET: u32 = 0x00aa_3e40;
    e.call(
        BHKRAGDOLLCONTROLLER_FORWARD_MEMORY_ALLOCATE_TARGET,
        &args![MEMORY_MANAGER, count.wrapping_mul(STRIDE)],
    )
    .u32()
}

// Typed from 00c7a5d0
pub fn bs_simple_array_bone_transf_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const STRIDE: u32 = 0x38;
    const BS_SIMPLE_ARRAY_BONE_TRANSF_ALLOCATE_TARGET: u32 = 0x00aa_3e40;
    e.call(
        BS_SIMPLE_ARRAY_BONE_TRANSF_ALLOCATE_TARGET,
        &args![MEMORY_MANAGER, count.wrapping_mul(STRIDE)],
    )
    .u32()
}

// Typed from 00c7a600
pub fn bs_simple_array_bone_transf_reallocate(
    e: &mut Engine,
    _this: Ptr,
    block: u32,
    count: u32,
) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const STRIDE: u32 = 0x38;
    const BS_SIMPLE_ARRAY_BONE_TRANSF_REALLOCATE_TARGET: u32 = 0x00aa_4150;
    e.call(
        BS_SIMPLE_ARRAY_BONE_TRANSF_REALLOCATE_TARGET,
        &args![MEMORY_MANAGER, block, count.wrapping_mul(STRIDE)],
    )
    .u32()
}

// Typed from 00c84cc0
pub fn bhk_shape_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7670,
        crate::havok::methods::bhk_serializable_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c86380
pub fn hkp_motion_set_center_of_mass_in_local(e: &mut Engine, this: Ptr, centre: u32) {
    const OFFSET: u32 = 0x10;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_14a0, crate::havok::strings_and_transforms::hkswepttransformutil_sdk::hk_swept_transform_util_set_centre_of_rotation_local(e,crate::word_as(centre),crate::word_as(this.addr().wrapping_add(OFFSET))));
}

// Typed from 00c863a0
pub fn hkp_motion_set_position(e: &mut Engine, this: Ptr, position: u32) {
    const OFFSET: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_20d0,
        crate::havok::vector_geometry::swept_transform_util_warp_to_position(
            e,
            crate::word_as(position),
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 00c863c0
pub fn hkp_motion_set_rotation(e: &mut Engine, this: Ptr, rotation: u32) {
    const OFFSET: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_2160,
        crate::havok::operations::hk_swept_transform_util_warp_to_rotation(
            e,
            crate::word_as(rotation),
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 00c86400
pub fn hkp_motion_set_transform(e: &mut Engine, this: Ptr, transform: u32) {
    const OFFSET: u32 = 0x10;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_2020, crate::havok::strings_and_transforms::hkswepttransformutil_sdk::hk_swept_transform_util_warp_to_ov2(e,crate::word_as(transform),crate::word_as(this.addr().wrapping_add(OFFSET))));
}

// Typed from 00c876d0
pub fn bhk_serializable_post_init(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const SLOT: u32 = 0xa4;
    e.vcall(this.addr(), SLOT, &args![1u32]);
}

// Typed from 00c876f0
pub fn bhk_serializable_clone_crit_lock(e: &mut Engine) {
    const CLONE_LOCK_SECTION: u32 = 0x0126_813c;
    const BHK_SERIALIZABLE_CLONE_CRIT_LOCK_TARGET: u32 = 0x00fd_f05c;
    e.call(
        BHK_SERIALIZABLE_CLONE_CRIT_LOCK_TARGET,
        &args![CLONE_LOCK_SECTION],
    );
}

// Typed from 00c87700
pub fn bhk_serializable_clone_crit_unlock(e: &mut Engine) {
    const CLONE_LOCK_SECTION: u32 = 0x0126_813c;
    const BHK_SERIALIZABLE_CLONE_CRIT_UNLOCK_TARGET: u32 = 0x00fd_f100;
    e.call(
        BHK_SERIALIZABLE_CLONE_CRIT_UNLOCK_TARGET,
        &args![CLONE_LOCK_SECTION],
    );
}

// Typed from 00c98240
pub fn adjust_and_forward_30(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_8370,
        crate::havok::hkpworld_c::filter_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 00c9db60
pub fn hkp_box_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const BOX_SHAPE_CLASS: u32 = 0x0126_8940;

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(BOX_SHAPE_CLASS)
        )
    );
}

// Typed from 00c9e3a0
pub fn hkp_phantom_callback_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused: u32,
) {
    const PHANTOM_CALLBACK_SHAPE_CLASS: u32 = 0x0126_8910;

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(PHANTOM_CALLBACK_SHAPE_CLASS)
        )
    );
}

// Typed from 00c9e820
pub fn hkp_shape_phantom_deallocate_internal_arrays(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7e20,
        crate::havok::components::hkp_phantom_deallocate_internal_arrays(e, crate::word_as(this))
    );
}

// Typed from 00ca3b00
pub fn hkpackednitristripsshape_adjust_and_forward(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_40f0,
        crate::havok::deletion::hkpackednitristripsshape_deleting_destructor(
            e,
            crate::word_as(this.wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        );
        words this.wrapping_sub(BASE_ADJUSTMENT), flags)
    .addr()
}

// Typed from 00ca6610
pub fn bhk_ni_tri_strips_shape_can_share(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    u8::from(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4ec0,
        crate::havok::world_shapes::bhk_shape_can_share(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ))
}

// Typed from 00caa1b0
pub fn bhklimitedhingeconstraint_forward_constraint_set_entity_b(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9cf0,
        crate::havok::bhk_constraint::bhk_constraint_set_entity_b(
            e,
            crate::word_as(this),
            crate::word_as(entity)
        )
    );
}

// Typed from 00cabf30
pub fn adjust_and_forward_31(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_c120,
        crate::havok::character_proxy::ahkp_character_proxy_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        );
        words this.addr().wrapping_sub(BASE_ADJUSTMENT), flags)
    .addr()
}

// Typed from 00cabf40
pub fn adjust_and_forward_32(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0xc;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_c120,
        crate::havok::character_proxy::ahkp_character_proxy_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        );
        words this.addr().wrapping_sub(BASE_ADJUSTMENT), flags)
    .addr()
}

// Typed from 00cafea0
pub fn adjust_and_forward_33(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_c120,
        crate::havok::character_proxy::ahkp_character_proxy_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        );
        words this.addr().wrapping_sub(BASE_ADJUSTMENT), flags)
    .addr()
}

// Typed from 00cafeb0
pub fn adjust_and_forward_34(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const BASE_ADJUSTMENT: u32 = 0xc;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_c120,
        crate::havok::character_proxy::ahkp_character_proxy_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),
            crate::word_as(flags)
        );
        words this.addr().wrapping_sub(BASE_ADJUSTMENT), flags)
    .addr()
}

// Typed from 00cb0f50
pub fn hk_string_vsnprintf(
    e: &mut Engine,
    destination: Ptr,
    count: u32,
    format: Ptr,
    arguments: u32,
) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_ddf1,
        crate::crt::stdio::vsnprintf(
            e,
            crate::word_as(destination),
            crate::word_as(count),
            crate::word_as(format),
            crate::word_as(arguments)
        )
    )
}

// Typed from 00cb0fd0
pub fn hkstring_forward_crt_strncmp(e: &mut Engine, left: Ptr, right: Ptr, count: u32) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_8a19,
        crate::crt::string::strncmp(
            e,
            crate::word_as(left),
            crate::word_as(right),
            crate::word_as(count)
        )
    )
}

// Typed from 00cb10f0
pub fn hk_string_atoi(e: &mut Engine, text: Ptr, base: i32) -> i32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_8d33,
        crate::crt::misc3::strtoul(e, crate::word_as(text), 0u32, crate::word_as(base))
    ))
    .i32()
}

// Typed from 00cb1130
pub fn hk_string_str_str(e: &mut Engine, text: Ptr, pattern: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, crate::word_as(text), crate::word_as(pattern))
    )
}

// Typed from 00cb1140
pub fn hk_string_str_chr(e: &mut Engine, text: Ptr, character: i32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7690,
        crate::crt::string::strchr(e, crate::word_as(text), crate::word_as(character))
    ))
    .ptr()
}

// Typed from 00cb1150
pub fn hk_string_str_rchr(e: &mut Engine, text: u32, character: u32) -> u32 {
    (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6e30,
        crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(text), crate::word_as(character))
    ))
    .addr()
}

// Typed from 00cb1190
pub fn hkstring_forward_easy_free(e: &mut Engine, block: Ptr, allocator: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_56c0,
        crate::havok::world_shapes::hk_memory_router_easy_free(
            e,
            crate::word_as(allocator),
            crate::word_as(block)
        )
    );
}

// Typed from 00cb1260
pub fn hk_string_mem_cpy(e: &mut Engine, destination: Ptr, source: Ptr, size: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(size)
        )
    ))
    .ptr()
}

// Typed from 00cb1270
pub fn hk_string_mem_move(e: &mut Engine, destination: Ptr, source: Ptr, size: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7230,
        crate::crt::mem::memmove(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(size)
        )
    ))
    .ptr()
}

// Typed from 00cb1280
pub fn hk_string_mem_set(e: &mut Engine, destination: Ptr, value: i32, size: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(destination),
            crate::word_as(value),
            crate::word_as(size)
        )
    ))
    .ptr()
}

// Typed from 00cb75f0
pub fn bhk_sp_collision_object_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7f60, crate::havok::shapes_objects_and_actions::bhkpcollisionobject_streaming::bhk_p_collision_object_load_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
}

// Typed from 00cb7600
pub fn bhk_sp_collision_object_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7f80, crate::havok::shapes_objects_and_actions::bhkpcollisionobject_streaming::bhk_p_collision_object_link_object(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
}

// Typed from 00cb7620
pub fn bhk_sp_collision_object_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_5820,
        crate::havok::collision_object::bhk_collision_object_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00cb7630
pub fn bhk_sp_collision_object_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7fb0,
        crate::havok::collision_object::bhk_collision_object_is_equal(
            e,
            crate::word_as(this),
            crate::word_as(other)
        );
        registers this, other
    )
    .u32()
}

// Typed from 00cb8470
pub fn bhk_orient_hinged_body_action_copy_members(
    e: &mut Engine,
    this: Ptr,
    clone: Ptr,
    process: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6800,
        crate::havok::unary_action::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
}

// Typed from 00cb9910
pub fn bhk_ragdoll_template_copy_members(
    e: &mut Engine,
    this: Ptr,
    destination: u32,
    cloning: u32,
) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b330,
        crate::nimain::extra_data::copy_members(e, this, crate::word_as(destination), cloning)
    );
}

// Typed from 00cb9920
pub fn bhkragdolltemplate_forward_extra_data_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b3d0,
        crate::nimain::extra_data::is_equal(e, this, other);
        registers this, other
    )
    .u8()
}

// Typed from 00cbe210
pub fn hkp_hinge_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x9c;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00cbf1d0
pub fn hk_memory_allocator_buf_free(e: &mut Engine, this: Ptr, block: u32, bytes: u32) {
    const SLOT: u32 = 8;
    e.vcall(this.addr(), SLOT, &args![block, bytes]);
}

// Typed from 00cbf260
pub fn hk_memory_allocator_can_alloc_single_block(e: &mut Engine, this: Ptr, bytes: u32) -> u32 {
    const SLOT: u32 = 0x24;
    e.vcall(this.addr(), SLOT, &args![bytes]).u32()
}

// Typed from 00cc1960
pub fn bhk_extra_data_process_clone(e: &mut Engine, this: Ptr, clone: u32) -> u32 {
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d430, crate::nimain::object::process_clone(e, crate::word_as(this), crate::word_as(clone)); registers this, clone)
        .u32()
}

// Typed from 00cc5080
pub fn bhkprismaticconstraint_forward_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a560,
        crate::havok::bhk_constraint::hk_constraint_cinfo_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
}

// Typed from 00cc7ce0
pub fn hk_fixed_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_0000,
        crate::havok::constraint_context::hk_generic_constraint_cinfo_load_binary(e, this, stream)
    )
}

// Typed from 00cc7cf0
pub fn hk_fixed_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_0010,
        crate::havok::constraint_context::hk_generic_constraint_cinfo_save_binary(e, this, stream)
    )
}

// Typed from 00cc9cd0
pub fn bhk_mopp_bv_tree_shape_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4f00,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00cc9ce0
pub fn bhk_mopp_bv_tree_shape_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4f40,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        );
        registers this, stream
    )
    .u32()
}

// Typed from 00cc9cf0
pub fn bhk_mopp_bv_tree_shape_is_equal(e: &mut Engine, this: Ptr, other: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_bf40,
        crate::havok::transform_shape::is_equal(
            e,
            crate::word_as(this),
            crate::word_as(other)
        );
        registers this, other
    )
    .u32()
}

// Typed from 00cd2460
pub fn hkpphysicscontext_adjust_and_forward(e: &mut Engine, this: Ptr, world: u32) {
    const BASE_ADJUSTMENT: u32 = 0x58;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_2260, crate::havok::physics_context::hkpphysicscontext_listener::removing_a_world_tells_the_listeners_and_unhooks_it(e,crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),crate::word_as(world)));
}

// Typed from 00cd8040
pub fn hkp_sphere_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const SPHERE_SHAPE_CLASS: u32 = 0x0126_8940;

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(SPHERE_SHAPE_CLASS)
        )
    );
}

// Typed from 00cddcf0
pub fn hka_skeleton_utils_transform_local_pose_to_model_pose(
    e: &mut Engine,
    count: i32,
    parents: u32,
    local: u32,
    out: u32,
) {
    const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_dad0,
        crate::havok::animation_tracks::hka_skeleton_utils_transform_local_pose_to_world_pose(
            e,
            count,
            parents,
            IDENTITY_TRANSFORM,
            local,
            out
        )
    );
}

// Typed from 00cddef0
pub fn hka_skeleton_utils_transform_model_pose_to_local_pose(
    e: &mut Engine,
    count: i32,
    parents: u32,
    model: u32,
    out: u32,
) {
    const IDENTITY_TRANSFORM: u32 = 0x0126_8700;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_dd20,
        crate::havok::animation_tracks::hka_skeleton_utils_transform_world_pose_to_local_pose(
            e,
            count,
            parents,
            IDENTITY_TRANSFORM,
            model,
            out
        )
    );
}

// Typed from 00cde940
pub fn hkaskeletonutils_forward_array_insert(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: u32,
    source: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_e920,
        crate::havok::operations::invoke(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(source),
            crate::word_as(1u32)
        )
    );
}

// Typed from 00ce18d0
pub fn hkaragdollinstance_forward_pose_from_rigid_bodies(e: &mut Engine, this: Ptr, out: Ptr) {
    const ROOT_TRANSFORM: u32 = 0x0126_8700;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_1760, crate::havok::animation_and_ragdoll::hkaragdollinstance_vector::the_pose_takes_bodies_where_there_are_and_composes_the_rest_from_the_parent(e,crate::word_as(this),crate::word_as(out),crate::word_as(ROOT_TRANSFORM),crate::word_as(0u32)));
}

// Typed from 00ce2f30
pub fn hkaskeletonmapper_forward_place_pose(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    parents: Ptr,
    count: i32,
    out: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_2d10, crate::havok::animation_and_ragdoll::hkaskeletonmapper_state::without_parents_every_transform_is_put_on_the_one_of_the_same_index(e,crate::word_as(a),crate::word_as(b),crate::word_as(parents),crate::word_as(count),crate::word_as(out)));
}

// Typed from 00cf87a0
pub fn hkpsimulation_forward_invalidate_tim_in_agent(
    e: &mut Engine,
    _this: u32,
    entry: u32,
    info: u32,
    _unused_output: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_dbe0,
        crate::havok::collision_manifolds::hk_agent_nn_machine_invalidate_tim_in_agent(
            e,
            Ptr::new(entry),
            Ptr::new(info)
        )
    );
}

// Typed from 00cfa400
pub fn hkpsimulation_forward(
    e: &mut Engine,
    this: Ptr,
    entities: u32,
    count: i32,
    collision_input: u32,
    word: u32,
) {
    const ARGUMENT_5: u32 = 0x00cf_92c0;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_9480, crate::havok::simple_contacts::hkpsimulation_vector::collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(e,crate::word_as(this),crate::word_as(entities),crate::word_as(count),crate::word_as(collision_input),crate::word_as(ARGUMENT_5),crate::word_as(word)));
}

// Typed from 00d043b0
pub fn hkjobqueue_forward_semaphore_acquire(e: &mut Engine, semaphore: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4380,
        crate::havok::lifecycle::hk_semaphore_acquire(e, crate::word_as(semaphore)); registers semaphore)
    .u32()
}

// Typed from 00d043c0
pub fn forward_semaphore_release(e: &mut Engine, semaphore: Ptr, count: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4390,
        crate::havok::lifecycle::hk_semaphore_release(
            e,
            crate::word_as(semaphore),
            crate::word_as(count)
        ); registers semaphore, count)
    .u32()
}

// Typed from 00d04420
pub fn hk_job_queue_unlock_queue(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const HK_JOB_QUEUE_UNLOCK_QUEUE_TARGET: u32 = 0x00fd_f100;
    e.call(HK_JOB_QUEUE_UNLOCK_QUEUE_TARGET, &args![this]);
}

// Typed from 00d0f2e0
pub fn hkpcontinuoussimulation_forward_base_simulation_callback_function(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    const ARGUMENT_5: u32 = 0x00d0_daa0;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_9480,
        crate::havok::simple_contacts::hkpsimulation_vector::collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(
            e, this, first, crate::word_as(second), third, ARGUMENT_5, 0
        )
    );
}

// Typed from 00d10710
pub fn hkpcontinuoussimulation_forward_array_insert_at(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_1e20,
        crate::havok::operations::hkvisualdebugger_invoke(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(1u32)
        )
    );
}

// Typed from 00d1f1c0
pub fn jmp_forward(e: &mut Engine, object: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_d340,
        crate::havok::entity_simulation::hkpentity_destruct(e, object); registers object
    )
    .u32()
}

// Typed from 00d1fee0
pub fn hkp_triangle_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused: u32,
) {
    const TRIANGLE_CLASS_RECORD: u32 = 0x0126_8940;

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(TRIANGLE_CLASS_RECORD)
        )
    );
}

// Typed from 00d21cc0
pub fn call_slot_30(e: &mut Engine, object: u32, a: u32, b: u32) -> u32 {
    const SLOT: u32 = 0x30;
    e.vcall(object, SLOT, &args![a, b]).u32()
}

// Typed from 00d27f50
pub fn hkpworldconstraintutil_forward_array_insert(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    source: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_7ec0,
        crate::havok::methods::update_small_array_grow(
            e,
            crate::word_as(this),
            crate::word_as(index),
            crate::word_as(source),
            1u32
        )
    );
}

// Typed from 00d2a600
pub fn hkp_multi_sphere_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const MULTI_SPHERE_CLASS: u32 = 0x0126_8910;

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(MULTI_SPHERE_CLASS)
        )
    );
}

// Typed from 00d2b3d0
pub fn hk_default_error_enable_all(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(this.addr().wrapping_add(OFFSET))));
}

// Typed from 00d2c020
pub fn hk_thread_memory_buf_free(e: &mut Engine, this: Ptr, block: u32, size: u32) {
    const SLOT: u32 = 8;
    e.vcall(this.addr(), SLOT, &args![block, size]);
}

// Typed from 00d2c7d0
pub fn call_slot_0(e: &mut Engine, object: Ptr) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object.addr(), SLOT, &args![0u32]).u32()
}

// Typed from 00d2caa0
pub fn hk_mem_util_mem_cpy(e: &mut Engine, destination: Ptr, source: Ptr, bytes: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(bytes)
        )
    )
}

// Typed from 00d2cab0
pub fn hk_mem_util_mem_set(e: &mut Engine, destination: Ptr, value: i32, bytes: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(destination),
            crate::word_as(value),
            crate::word_as(bytes)
        )
    )
}

// Typed from 00d2dd30
pub fn hkp_bv_tree_stream_agent_get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_12f0,
        crate::havok::bv_tree_agent::static_get_penetrations(
            e,
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(collector)
        )
    );
}

// Typed from 00d2dd50
pub fn hkp_bv_tree_stream_agent_get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_1110,
        crate::havok::bv_tree_agent::static_get_closest_points(
            e,
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(collector)
        )
    );
}

// Typed from 00d2dd70
pub fn hkp_bv_tree_stream_agent_linear_cast(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_0f50,
        crate::havok::bv_tree_agent::static_linear_cast(
            e,
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(cast_collector),
            crate::word_as(start_collector)
        )
    );
}

// Typed from 00d2ddd0
pub fn hkp_bv_tree_stream_agent_invalidate_tim(e: &mut Engine, this: Ptr, param: u32) {
    const OFFSET: u32 = 0x30;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_3510,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_invalidate_tim(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(param)
        )
    );
}

// Typed from 00d2ed70
pub fn hkp_symmetric_agent_linear_cast_shape_collection_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY,0x00d4_3f10,crate::havok::contact_storage::hkpshapecollectionagent_scene::hkp_shape_collection_agent_update_shape_collection_filter(e,this,body_b,body_a,Ptr::new(third),fourth));
}

// Typed from 00d2f3d0
pub fn hkp_symmetric_agent_linear_cast_mopp_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_f760,
        crate::havok::bv_tree_agent::update_shape_collection_filter(
            e,
            crate::word_as(this),
            crate::word_as(second),
            crate::word_as(first),
            crate::word_as(third),
            crate::word_as(fourth)
        )
    );
}

// Typed from 00d32bd0
pub fn hkpconvexlistagent3_forward_predicate_cleanup(
    e: &mut Engine,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_1860,
        crate::havok::constraint_context::hkp_pred_gsk_agent3_cleanup(
            e,
            crate::word_as(word_1),
            crate::word_as(word_2),
            word_3,
            word_4
        )
    )
}

// Typed from 00d34d60
pub fn hkpcollectioncollectionagent3_forward(
    e: &mut Engine,
    _unused_0: u32,
    first: u32,
    second: u32,
) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_3510, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_invalidate_tim(e,crate::word_as(first),crate::word_as(second)); registers first, second)
    .u32()
}

// Typed from 00d34d80
pub fn hkpcollectioncollectionagent3_forward_2(
    e: &mut Engine,
    _unused_0: u32,
    first: u32,
    second: f32,
    third: f32,
    fourth: u32,
) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_35f0, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_warp_time(e,crate::word_as(first),crate::word_as(engine_core::x87::x87_quiet(second)),crate::word_as(engine_core::x87::x87_quiet(third)),crate::word_as(fourth)); registers first,
            engine_core::x87::x87_quiet(second),
            engine_core::x87::x87_quiet(third),
            fourth)
    .u32()
}

// Typed from 00d36850
pub fn hkp_list_agent_invalidate_tim(e: &mut Engine, this: Ptr, word: u32) {
    const OFFSET: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_3510,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_invalidate_tim(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(word)
        )
    );
}

// Typed from 00d36870
pub fn hkp_list_agent_warp_time(e: &mut Engine, this: Ptr, from: f32, to: f32, word: u32) {
    const OFFSET: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_35f0,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_warp_time(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(engine_core::x87::x87_quiet(from)),
            crate::word_as(engine_core::x87::x87_quiet(to)),
            crate::word_as(word)
        )
    );
}

// Typed from 00d36930
pub fn hkplistagent_forward_linear_cast_body(
    e: &mut Engine,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_4810, crate::havok::convex_list::hkpconvexlistagent_link::forwarding_cast_builds_one_or_two_collectors_and_negates_the_vector(e,crate::word_as(a),crate::word_as(b),crate::word_as(c),crate::word_as(d),crate::word_as(f)));
}

// Typed from 00d36940
pub fn hkp_list_agent_get_closest_points(
    e: &mut Engine,
    _this: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_6920,
        crate::havok::lifecycle::hkp_shape_collection_agent_static_get_closest_points(
            e,
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c),
            crate::word_as(d)
        )
    );
}

// Typed from 00d36b00
pub fn hkp_list_agent_get_penetrations(e: &mut Engine, _this: Ptr, a: u32, b: u32, c: u32, d: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_6990,
        crate::havok::lifecycle::hkp_shape_collection_agent_static_get_penetrations(
            e,
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c),
            crate::word_as(d)
        )
    );
}

// Typed from 00d418b0
pub fn hkppredgskagent3_forward(e: &mut Engine, a: u32, b: u32, c: u32, d: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_1860,
        crate::havok::constraint_context::hkp_pred_gsk_agent3_cleanup(
            e,
            crate::word_as(a),
            crate::word_as(b),
            c,
            d
        )
    )
}

// Typed from 00d42710
pub fn hkp_phantom_agent_get_penetrations(
    e: &mut Engine,
    _this: u32,
    a: u32,
    b: u32,
    _unused: u32,
    collector: u32,
) {
    const SLOT: u32 = 4;
    e.vcall(collector, SLOT, &args![a, b]);
}

// Typed from 00d42730
pub fn hkpphantomagent_call_slot_4(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    _unused_2: u32,
    collector: Ptr,
) -> u32 {
    const SLOT: u32 = 4;
    e.vcall(collector.addr(), SLOT, &args![body_a, body_b])
        .u32()
}

// Typed from 00d479e0
pub fn hk_type_info_registry_get_type_info(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    const OFFSET: u32 = 8;
    let map = this.addr().wrapping_add(OFFSET);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7800,
        crate::havok::data_containers::hk_cached_hash_map_get_with_default(
            e,
            crate::word_as(map),
            crate::word_as(name),
            crate::word_as(0u32)
        )
    )
}

// Typed from 00d47a80
pub fn hk_dynamic_class_name_registry_get_class_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> u32 {
    const OFFSET: u32 = 0xc;
    let map = this.addr().wrapping_add(OFFSET);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7800,
        crate::havok::data_containers::hk_cached_hash_map_get_with_default(
            e,
            crate::word_as(map),
            crate::word_as(name),
            crate::word_as(0u32)
        )
    )
}

// Typed from 00d4b380
pub fn forward_38(e: &mut Engine, object: Ptr) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_6800, crate::havok::collision_agents::hkpextendedmeshshape_destruct(e, crate::word_as(object)); registers object)
    .u32()
}

// Typed from 00d4de30
pub fn hkpbreakableconstraintdata_forward_build_atoms(e: &mut Engine, params: u32, third: u32) {
    const ARGUMENT_4: u8 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_f2b0,
        crate::havok::collision_builders::hkpbuildjacobianfromatoms_sweep::both_header_records_hold_the_ids_the_value_and_the_flag(
            e, Ptr::new(params), Ptr::new(third), 0.0, ARGUMENT_4
        )
    );
}

// Typed from 00d4e560
pub fn hkp_wheel_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x124;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00d4f070
pub fn hkp_stiff_spring_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x38;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00d4f880
pub fn prismatic_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0xc0;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00d52f10
pub fn hkp_hinge_limits_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x84;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00d54210
pub fn hkp_ball_and_socket_constraint_data_get_constraint_info(
    e: &mut Engine,
    this: Ptr,
    info: u32,
) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x38;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00d54f80
pub fn plane_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_2: u32,
) -> u32 {
    const STATISTICS_CLASS: u32 = 0x0126_9b84;

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            this,
            crate::word_as(collector),
            crate::word_as(STATISTICS_CLASS)
        ); registers this, collector, STATISTICS_CLASS
    )
    .u32()
}

// Typed from 00d571c0
pub fn hkp_cylinder_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const CYLINDER_SHAPE_CLASS: u32 = 0x0126_8940;

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(CYLINDER_SHAPE_CLASS)
        )
    );
}

// Typed from 00d5a6a0
pub fn hk_geometry_utility_create_vertices_from_plane_equations(
    e: &mut Engine,
    planes: u32,
    out: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_6270,
        crate::havok::allocator_tables::get_convex_vertices_from_plane_equations(
            e,
            Ptr::<()>::new(planes),
            Ptr::<()>::new(out)
        )
    )
}

// Typed from 00d5eda0
pub fn hksolverallocator_forward_array_insert_at(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: u32,
    source: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_ed80,
        crate::havok::lifecycle::invoke(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(source),
            1u32
        )
    );
}

// Typed from 00d5f950
pub fn hk_free_list_allocator_print_statistics(e: &mut Engine, _this: Ptr, stream: u32) {
    const PRINT_STATISTICS_FORMAT: u32 = 0x010d_1400;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, PRINT_STATISTICS_FORMAT]
        ); registers stream, PRINT_STATISTICS_FORMAT
    );
}

// Typed from 00d5fc30
pub fn hk_free_list_allocator_release_unused_pages_to_system_memory(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    const SLOT: u32 = 0x40;
    e.vcall(this.addr(), SLOT, &args![]).u32()
}

// Typed from 00d62630
pub fn hkstringbuf_forward_array_splice(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    text: Ptr,
    length: i32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_25a0, crate::havok::array_growth_helpers::support_94_replaces_a_range_within_the_capacity_object::replaces_a_range_within_the_capacity(e,crate::word_as(this),crate::word_as(allocator),crate::word_as(index),crate::word_as(0u32),crate::word_as(text),crate::word_as(length)));
}

// Typed from 00d65fb0
pub fn adjust_and_forward_world_added(e: &mut Engine, this: Ptr, world: Ptr) {
    const BASE_ADJUSTMENT: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_5970, crate::havok::contact_storage::hkpshapedisplayviewer_utility::registration_registers_the_listeners_and_announces_the_bodies(e,crate::word_as(this.addr().wrapping_sub(BASE_ADJUSTMENT)),crate::word_as(world)));
}

// Typed from 00d73380
pub fn forward_decompose_4x4_col_transform(e: &mut Engine, matrix: u32, decomposition: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2e90, crate::havok::matrix_and_memory_ops::hkmathutil_callback::hk_math_util_decompose_4x4_col_transform(e,crate::word_as(matrix),crate::word_as(decomposition)));
}

// Typed from 00d84760
pub fn point_to_plane_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x94;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00d87a70
pub fn hk_thread_dtor(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x00d8_7920,
        crate::main_unit::misc_018::close_handle(e, crate::word_as(this))
    );
}

// Typed from 00d9f6b0
pub fn call_slot_0_2(e: &mut Engine, object: u32) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![0u32]).u32()
}

// Typed from 00da4900
pub fn forward_visit_all_agents(e: &mut Engine, track: u32, input: u32) {
    const VISIT_CALLBACK: u32 = 0x00da_40e0;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_44d0, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_visit_all_agents(e,crate::word_as(track),crate::word_as(input),crate::word_as(VISIT_CALLBACK)));
}

// Typed from 00da6dc0
pub fn forward_39(e: &mut Engine, _unused_0: u32, a: u32, b: u32, c: u32, d: u32) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_42b0, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_destroy(e,crate::word_as(a),crate::word_as(d),crate::word_as(b),crate::word_as(c)); registers a, d, b, c).u32()
}

// Typed from 00da6e10
pub fn forward_40(e: &mut Engine, _unused_0: u32, first: u32, second: u32) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_3510, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_invalidate_tim(e,crate::word_as(first),crate::word_as(second)); registers first, second).u32()
}

// Typed from 00da6e30
pub fn forward_41(
    e: &mut Engine,
    _unused_0: u32,
    first: u32,
    second: f32,
    third: f32,
    fourth: u32,
) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_35f0, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_warp_time(e,crate::word_as(first),crate::word_as(engine_core::x87::x87_quiet(second)),crate::word_as(engine_core::x87::x87_quiet(third)),crate::word_as(fourth)); registers first,
            engine_core::x87::x87_quiet(second),
            engine_core::x87::x87_quiet(third),
            fourth)
    .u32()
}

// Typed from 00dbda20
pub fn hkp_packfile_writer_get_current_version(e: &mut Engine, buffer: u32, size: u32) -> u32 {
    const VERSION_FORMAT: u32 = 0x010d_6628;
    const ARGUMENT_4: u32 = 7;
    const VERSION_SUFFIX: u32 = 0x010d_663c;
    const HKP_PACKFILE_WRITER_GET_CURRENT_VERSION_TARGET: u32 = 0x00cb_0f60;
    e.call(
        HKP_PACKFILE_WRITER_GET_CURRENT_VERSION_TARGET,
        &args![
            buffer,
            size,
            VERSION_FORMAT,
            ARGUMENT_4,
            1u32,
            0u32,
            VERSION_SUFFIX
        ],
    )
    .u32()
}

// Typed from 00dccb10
pub fn jmp_forward_to_member(e: &mut Engine, object: Ptr) -> u32 {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0c00, crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object.addr().wrapping_add(OFFSET))); registers object.addr().wrapping_add(OFFSET))
    .u32()
}

// Typed from 00dce8d0
pub fn entity_selector_listed_is_entity_ok(e: &mut Engine, this: Ptr, entity: u32) -> u32 {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(entity),crate::word_as(0u32)); registers this.addr().wrapping_add(OFFSET), entity, 0u32)
    .u32()
}

// Typed from 00dda730
pub fn hkdisplayserializeostream_forward_write_array_float32(
    e: &mut Engine,
    this: Ptr,
    vector: u32,
) -> u32 {
    const ARGUMENT_3: u32 = 3;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0b00, crate::havok::operations::hk_oarchive_write_array_float32(e, crate::word_as(this), crate::word_as(vector), crate::word_as(ARGUMENT_3)); registers this, vector, ARGUMENT_3)
    .u32()
}

// Typed from 00ddf020
pub fn hk_stream_statistics_collector_add_known(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x1c;
    e.vcall(this.addr(), SLOT, &args![]);
}

// Typed from 00ddf030
pub fn hkstreamstatisticscollector_forward_to_member_map_clear(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
) {
    const OFFSET: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(this.addr().wrapping_add(OFFSET))));
}

// Typed from 00ddf040
pub fn hkstreamstatisticscollector_forward_to_member_map_clear_2(e: &mut Engine, this: Ptr) {
    const OFFSET: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(this.addr().wrapping_add(OFFSET))));
}

// Typed from 00dee820
pub fn point_to_path_calc_pivot(e: &mut Engine, this: Ptr, transform: u32, output: u32) {
    const OFFSET: u32 = 0x60;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            crate::word_as(output),
            crate::word_as(transform),
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 00deef40
pub fn pulley_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x70;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00df0680
pub fn hk_export_impulses_and_rhs(
    e: &mut Engine,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_f570,
        crate::havok::island_solver::solver_output::export_rows(
            e,
            crate::word_as(word_1),
            crate::word_as(word_2),
            crate::word_as(word_3),
            crate::word_as(word_4)
        )
    );
}

// Typed from 00dfb980
pub fn forward_42(e: &mut Engine, object: Ptr) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_5370, crate::havok::runtime_helpers::support_90_initialiser_writes_the_defaults_sdk::destructor_frees_owned_arrays_and_releases_the_pointers(e,crate::word_as(object)); registers object).u32()
}

// Typed from 00dfbc20
pub fn jmp_forward_2(e: &mut Engine, object: Ptr) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0c00, crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object.addr())); registers object.addr()).u32()
}

// Typed from 00dfbc70
pub fn jmp_forward_to_member_2(e: &mut Engine, object: Ptr) -> u32 {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0c00, crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object.addr().wrapping_add(OFFSET))); registers object.addr().wrapping_add(OFFSET))
    .u32()
}

// Typed from 00dfbca0
pub fn jmp_forward_3(e: &mut Engine, object: Ptr) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_b5a0, crate::havok::spline_and_track_analysis::hkawaveletcompressedanimationclass_query::hka_annotation_track_destructor(e,crate::word_as(object.addr())); registers object.addr()).u32()
}

// Typed from 00dfbdd0
pub fn call_slot_0_3(e: &mut Engine, object: u32) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![0u32]).u32()
}

// Typed from 00dfc3a0
pub fn jmp_forward_4(e: &mut Engine, object: Ptr) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_5c20, crate::havok::serialized_blocks::release_tree(e,crate::word_as(object.addr())); registers object.addr()).u32()
}

// Typed from 00dfc3b0
pub fn jmp_forward_5(e: &mut Engine, object: Ptr) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_5c20, crate::havok::serialized_blocks::release_tree(e,crate::word_as(object.addr())); registers object.addr()).u32()
}

// Typed from 00dfcdb0
pub fn forward_43(e: &mut Engine, object: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_1620,
        crate::havok::constraint_context::hkpgenericconstraintdata_update_memory_router(e, object)
    );
}

// Typed from 00dfd7c0
pub fn forward_to_member_12(e: &mut Engine, object: Ptr) {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(
            e,
            crate::word_as(object.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 00dfdb40
pub fn forward_to_member_13(e: &mut Engine, object: Ptr) -> u32 {
    const OFFSET: u32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0c00, crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object.byte_add(OFFSET))); registers object.byte_add(OFFSET))
        .u32()
}

// Typed from 00dfdd50
pub fn hkx_attribute_group_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00df_d840,
        crate::havok::geometry_vectors::hkx_attribute_group_destructor(e, crate::word_as(object))
    );
}

// Typed from 00dfdf90
pub fn hk_monitor_stream_string_map_string_map_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(
            e,
            crate::word_as(object.addr().wrapping_add(OFFSET))
        )
    );
}

// Typed from 00dfdfa0
pub fn hk_monitor_stream_color_table_color_pair_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object))
    );
}

// Typed from 00dfdfd0
pub fn hk_monitor_stream_string_map_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_c870, crate::havok::serialization_and_statistics::hkstatisticsprocess_sweep::hk_monitor_stream_string_map_destructor(e,crate::word_as(object)));
}

// Typed from 00dfe0c0
pub fn hk_geometry_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_e530,
        crate::havok::convex_vertices_shape::hk_geometry_destructor(e, crate::word_as(object))
    );
}

// Typed from 00dfe4e0
pub fn call_slot_0_4(e: &mut Engine, object: u32) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![0u32]).u32()
}

// Typed from 00dfe590
pub fn call_slot_0_5(e: &mut Engine, object: u32) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![0u32]).u32()
}

// Typed from 00dfe670
pub fn call_slot_0_6(e: &mut Engine, object: u32) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![0u32]).u32()
}

// Typed from 00dff870
pub fn call_slot_0_7(e: &mut Engine, object: u32) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![0u32]).u32()
}

// Typed from 00e017d0
pub fn call_slot_0_8(e: &mut Engine, object: u32) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![0u32]).u32()
}

// Typed from 00e01c10
pub fn call_slot_0_9(e: &mut Engine, object: u32) -> u32 {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![0u32]).u32()
}

// Typed from 00e2df10
pub fn hk_memory_resource_handle_set_name(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(name)
        )
    )
    .addr()
}

// Typed from 00e2df20
pub fn hk_memory_resource_handle_get_class(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_77a0,
        crate::havok::methods::hk_ref_variant_get_class(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET))
        )
    )
}

// Typed from 00e2df30
pub fn hk_memory_resource_handle_set_object(e: &mut Engine, this: Ptr, object: u32, unused_2: u32) {
    const OFFSET: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7770,
        crate::havok::methods::hk_ref_variant_set(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(object),
            crate::word_as(unused_2)
        )
    );
}

// Typed from 00e36aa0
pub fn wheel_collide_callback(
    e: &mut Engine,
    this: Ptr,
    instance: Ptr,
    wheel_word: u32,
    point: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_6900,
        crate::havok::geometry_vectors::center_wheel_contact_point(
            e,
            crate::word_as(this),
            crate::word_as(instance),
            crate::word_as(wheel_word),
            crate::word_as(point)
        )
    );
}

// Typed from 00e392f0
pub fn hkp_vehicle_instance_apply_action(e: &mut Engine, this: Ptr, step_info: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_9190,
        crate::havok::vehicle_instance::hkpvehicleinstance_group::hkp_vehicle_instance_step_vehicle(
            e,
            crate::word_as(this),
            crate::word_as(step_info)
        )
    );
}

// Typed from 00e3b500
pub fn hkp_rotational_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const OFFSET: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x74;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(this.addr().wrapping_add(OFFSET)),crate::word_as(ARGUMENT_2),crate::word_as(info)));
}

// Typed from 00e3c9c0
pub fn forward_calc_content_statistics(e: &mut Engine, this: Ptr, first: u32, _unused_2: u32) {
    const GLOBAL_3: u32 = 0x0126_9198;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_13e0,
        crate::havok::lifecycle::hkp_shape_collection_calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(GLOBAL_3)
        )
    );
}

// Typed from 00e463c0
pub fn hkp_first_person_gun_quit_gun(e: &mut Engine, this: Ptr, world: u32) -> u32 {
    const SLOT: u32 = 0x20;
    e.vcall(this.addr(), SLOT, &args![world]).u32()
}

// Typed from 00e4ae00
pub fn forward_splice_elements(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: u32,
    items: u32,
    count: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_aaa0, crate::havok::geometry_support::array_insert::insert_shifts_the_tail_and_copies_the_new_elements(e,crate::word_as(this),crate::word_as(allocator),crate::word_as(index),crate::word_as(0u32),crate::word_as(items),crate::word_as(count)));
}

// Typed from 00e4e3f0
pub fn forward_memory_router(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    )
}

// Typed from 00e5c650
pub fn forward_find_attribute_object(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    const GROUP_NAME: u32 = 0x0126_ea38;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_c540, crate::havok::scene_attributes::hkxattributeholder_link::hkx_attribute_holder_find_attribute_object_by_name(e,crate::word_as(this),crate::word_as(name),crate::word_as(GROUP_NAME)); registers this, name, GROUP_NAME)
    .u32()
}

// Typed from 00e5c670
pub fn hkxattributegroup_forward_find_attribute_object_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> u32 {
    const QUATERNION_CLASS: u32 = 0x0126_ea80;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_c540, crate::havok::scene_attributes::hkxattributeholder_link::hkx_attribute_holder_find_attribute_object_by_name(e,crate::word_as(this),crate::word_as(name),crate::word_as(QUATERNION_CLASS)); registers this, name, QUATERNION_CLASS)
    .u32()
}

// Typed from 00e5c690
pub fn hkxattributegroup_forward_find_attribute_object_by_name_2(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> u32 {
    const MATRIX_CLASS: u32 = 0x0126_eac8;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_c540, crate::havok::scene_attributes::hkxattributeholder_link::hkx_attribute_holder_find_attribute_object_by_name(e,crate::word_as(this),crate::word_as(name),crate::word_as(MATRIX_CLASS)); registers this, name, MATRIX_CLASS)
    .u32()
}

// Typed from 00e752a0
pub fn forward_add_to_batch(e: &mut Engine, this: Ptr, object: u32) -> u32 {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e7_4a40,
        crate::shader::dx9_renderer_ops::add_to_batch(
            e,
            crate::word_as(this),
            crate::word_as(object)
        );
        registers this, object
    )
    .u32()
}

// Typed from 00e80570
pub fn forward_shader_interface_initialize(e: &mut Engine, this: u32) -> u32 {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_1a90,
        crate::shader::d3d_shader_interface::initialize(e, Ptr::new(this))
    )
}

// Typed from 00e98e10
pub fn forward_to_member_clear_array(e: &mut Engine, this: Ptr, clear: u32) {
    const OFFSET: u32 = 0x18;
    engine_core::typed_call!(
        crate::collision::FAMILY,
        0x00e9_8cb0,
        crate::collision::unplaced_b_g5::pick_results_clear(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET)),
            crate::word_as(clear)
        ); words this.addr().wrapping_add(OFFSET), clear
    );
}

// Typed from 00ec3241
pub fn forward_44(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_e56e,
        crate::crt::misc6::processing_throw(e);
        registers )
    .u32()
}

// Typed from 00ec3acf
pub fn mtxinit(e: &mut Engine, mutex: u32) {
    const MTXINIT_TARGET: u32 = 0x00fd_f054;
    e.call(MTXINIT_TARGET, &args![mutex]);
}

// Typed from 00ec3adf
pub fn forward_delete_critical_section_2(e: &mut Engine, mutex: u32) {
    const FORWARD_DELETE_CRITICAL_SECTION_2_TARGET: u32 = 0x00fd_f058;
    e.call(FORWARD_DELETE_CRITICAL_SECTION_2_TARGET, &args![mutex]);
}

// Typed from 00ec3aef
pub fn mtxlock(e: &mut Engine, mutex: u32) {
    const MTXLOCK_TARGET: u32 = 0x00fd_f05c;
    e.call(MTXLOCK_TARGET, &args![mutex]);
}

// Typed from 00ec3aff
pub fn mtxunlock(e: &mut Engine, mutex: u32) {
    const MTXUNLOCK_TARGET: u32 = 0x00fd_f100;
    e.call(MTXUNLOCK_TARGET, &args![mutex]);
}

// Typed from 00ec3d33
pub fn cxx_frame_handler(
    e: &mut Engine,
    function_info: u32,
    record: Ptr,
    frame: Ptr,
    context: Ptr,
    dispatcher: Ptr,
) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_eeb8,
        crate::crt::cxxframe::internal_cxx_frame_handler(
            e,
            crate::word_as(record),
            crate::word_as(frame),
            crate::word_as(context),
            crate::word_as(dispatcher),
            crate::word_as(function_info),
            0u32,
            0u32,
            0u32
        )
    )
}

// Typed from 00ee6d44
pub fn forward_45(e: &mut Engine, s: u32) -> i32 {
    const FORWARD_45_TARGET: u32 = 0x00fd_f33c;
    e.call(FORWARD_45_TARGET, &args![s]).i32()
}

// Typed from 00ee6d4a
pub fn forward_46(e: &mut Engine, af: u32, socket_type: u32, protocol: u32) -> u32 {
    const FORWARD_46_TARGET: u32 = 0x00fd_f340;
    e.call(FORWARD_46_TARGET, &args![af, socket_type, protocol])
        .u32()
}

// Typed from 00ee6d50
pub fn forward_47(e: &mut Engine) -> i32 {
    const FORWARD_47_TARGET: u32 = 0x00fd_f344;
    e.call(FORWARD_47_TARGET, &args![]).i32()
}

// Typed from 00ee6d56
pub fn forward_48(e: &mut Engine, s: u32, buf: Ptr, len: u32, flags: u32) -> i32 {
    const FORWARD_48_TARGET: u32 = 0x00fd_f348;
    e.call(FORWARD_48_TARGET, &args![s, buf, len, flags]).i32()
}

// Typed from 00ee6d5c
pub fn forward_49(e: &mut Engine, s: u32, buf: Ptr, len: u32, flags: u32) -> i32 {
    const FORWARD_49_TARGET: u32 = 0x00fd_f34c;
    e.call(FORWARD_49_TARGET, &args![s, buf, len, flags]).i32()
}

// Typed from 00ee6d62
pub fn forward_50(e: &mut Engine, s: u32, name: Ptr, namelen: u32) -> i32 {
    const FORWARD_50_TARGET: u32 = 0x00fd_f350;
    e.call(FORWARD_50_TARGET, &args![s, name, namelen]).i32()
}

// Typed from 00ee6d68
pub fn forward_51(e: &mut Engine, name: Ptr) -> Ptr {
    const FORWARD_51_TARGET: u32 = 0x00fd_f354;
    e.call(FORWARD_51_TARGET, &args![name]).ptr()
}

// Typed from 00ee6d6e
pub fn forward_52(e: &mut Engine, cp: Ptr) -> u32 {
    const FORWARD_52_TARGET: u32 = 0x00fd_f358;
    e.call(FORWARD_52_TARGET, &args![cp]).u32()
}

// Typed from 00ee6d74
pub fn forward_53(e: &mut Engine, hostshort: u16) -> u16 {
    const FORWARD_53_TARGET: u32 = 0x00fd_f35c;
    e.call(FORWARD_53_TARGET, &args![hostshort]).u16()
}

// Typed from 00ee6d7a
pub fn forward_54(e: &mut Engine, s: u32, hwnd: u32, msg: u32, event: u32) -> i32 {
    const FORWARD_54_TARGET: u32 = 0x00fd_f38c;
    e.call(FORWARD_54_TARGET, &args![s, hwnd, msg, event]).i32()
}

// Typed from 00ee6d86
pub fn forward_55(e: &mut Engine, version_requested: u16, wsa_data: Ptr) -> i32 {
    const FORWARD_55_TARGET: u32 = 0x00fd_f364;
    e.call(FORWARD_55_TARGET, &args![version_requested, wsa_data])
        .i32()
}

// Typed from 00ee6d8c
pub fn forward_56(e: &mut Engine, name: Ptr, namelen: u32) -> i32 {
    const FORWARD_56_TARGET: u32 = 0x00fd_f368;
    e.call(FORWARD_56_TARGET, &args![name, namelen]).i32()
}

// Typed from 00ee6d92
pub fn forward_57(e: &mut Engine, s: u32, backlog: u32) -> i32 {
    const FORWARD_57_TARGET: u32 = 0x00fd_f36c;
    e.call(FORWARD_57_TARGET, &args![s, backlog]).i32()
}

// Typed from 00ee6d98
pub fn forward_58(e: &mut Engine, s: u32, addr: Ptr, namelen: u32) -> i32 {
    const FORWARD_58_TARGET: u32 = 0x00fd_f370;
    e.call(FORWARD_58_TARGET, &args![s, addr, namelen]).i32()
}

// Typed from 00ee6d9e
pub fn forward_59(
    e: &mut Engine,
    s: u32,
    level: u32,
    optname: u32,
    optval: Ptr,
    optlen: u32,
) -> i32 {
    const FORWARD_59_TARGET: u32 = 0x00fd_f374;
    e.call(FORWARD_59_TARGET, &args![s, level, optname, optval, optlen])
        .i32()
}

// Typed from 00ee6da4
pub fn forward_60(e: &mut Engine, in_addr: u32) -> Ptr {
    const FORWARD_60_TARGET: u32 = 0x00fd_f378;
    e.call(FORWARD_60_TARGET, &args![in_addr]).ptr()
}

// Typed from 00ee6daa
pub fn forward_61(e: &mut Engine, netshort: u16) -> u16 {
    const FORWARD_61_TARGET: u32 = 0x00fd_f388;
    e.call(FORWARD_61_TARGET, &args![netshort]).u16()
}

// Typed from 00ee6db0
pub fn forward_62(e: &mut Engine, s: u32, addr: Ptr, addrlen: Ptr) -> u32 {
    const FORWARD_62_TARGET: u32 = 0x00fd_f384;
    e.call(FORWARD_62_TARGET, &args![s, addr, addrlen]).u32()
}

// Typed from 00ee6db6
pub fn forward_63(e: &mut Engine, s: u32, set: Ptr) -> i32 {
    const FORWARD_63_TARGET: u32 = 0x00fd_f380;
    e.call(FORWARD_63_TARGET, &args![s, set]).i32()
}

// Typed from 00ee6dbc
pub fn forward_64(
    e: &mut Engine,
    nfds: u32,
    readfds: Ptr,
    writefds: Ptr,
    exceptfds: Ptr,
    timeout: Ptr,
) -> i32 {
    const FORWARD_64_TARGET: u32 = 0x00fd_f37c;
    e.call(
        FORWARD_64_TARGET,
        &args![nfds, readfds, writefds, exceptfds, timeout],
    )
    .i32()
}

// Typed from 00ee6dc2
pub fn forward_65(e: &mut Engine, word_0: Ptr, word_1: u32, word_2: u32, word_3: u32) -> u32 {
    const FORWARD_65_TARGET: u32 = 0x00fd_f3d4;
    e.call(FORWARD_65_TARGET, &args![word_0, word_1, word_2, word_3])
        .u32()
}

// Typed from 00ee6e04
pub fn d3dxmath_forward(e: &mut Engine, word_0: Ptr, word_1: u32, word_2: u32, word_3: u32) -> Ptr {
    const D3DXMATH_FORWARD_TARGET: u32 = 0x00fd_f40c;
    e.call(
        D3DXMATH_FORWARD_TARGET,
        &args![word_0, word_1, word_2, word_3],
    )
    .ptr()
}

// Typed from 00ee6e10
pub fn forward_66(e: &mut Engine, word_0: u32, word_1: u32, word_2: u32, word_3: u32) -> u32 {
    const FORWARD_66_TARGET: u32 = 0x00fd_f404;
    e.call(FORWARD_66_TARGET, &args![word_0, word_1, word_2, word_3])
        .u32()
}

// Typed from 00ee6e16
pub fn forward_67(e: &mut Engine, word_0: u32, word_1: u32, word_2: u32, word_3: u32) -> u32 {
    const FORWARD_67_TARGET: u32 = 0x00fd_f400;
    e.call(FORWARD_67_TARGET, &args![word_0, word_1, word_2, word_3])
        .u32()
}

// Typed from 00ee6e1c
pub fn forward_68(e: &mut Engine, word_0: u32, word_1: u32, word_2: u32, word_3: u32) -> u32 {
    const FORWARD_68_TARGET: u32 = 0x00fd_f3fc;
    e.call(FORWARD_68_TARGET, &args![word_0, word_1, word_2, word_3])
        .u32()
}

// Typed from 00ee6e22
pub fn forward_69(e: &mut Engine, word_0: u32, word_1: u32, word_2: Ptr) -> i32 {
    const FORWARD_69_TARGET: u32 = 0x00fd_f3f8;
    e.call(FORWARD_69_TARGET, &args![word_0, word_1, word_2])
        .i32()
}

// Typed from 00ee6e28
pub fn forward_70(e: &mut Engine, word_0: u32) -> Ptr {
    const FORWARD_70_TARGET: u32 = 0x00fd_f3f4;
    e.call(FORWARD_70_TARGET, &args![word_0]).ptr()
}

// Typed from 00ee6e34
pub fn forward_71(e: &mut Engine, word_0: Ptr, word_1: Ptr, word_2: Ptr) -> Ptr {
    const FORWARD_71_TARGET: u32 = 0x00fd_f3ec;
    e.call(FORWARD_71_TARGET, &args![word_0, word_1, word_2])
        .ptr()
}

// Typed from 00ee6e3a
pub fn forward_72(e: &mut Engine, word_0: u32, word_1: Ptr) -> i32 {
    const FORWARD_72_TARGET: u32 = 0x00fd_f3e8;
    e.call(FORWARD_72_TARGET, &args![word_0, word_1]).i32()
}

// Typed from 00ee6e4c
pub fn forward_73(
    e: &mut Engine,
    word_0: u32,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) -> i32 {
    const FORWARD_73_TARGET: u32 = 0x00fd_f3dc;
    e.call(
        FORWARD_73_TARGET,
        &args![word_0, word_1, word_2, word_3, word_4, word_5],
    )
    .i32()
}

// Typed from 00ee6e52
#[allow(clippy::too_many_arguments)]
pub fn forward_74(
    e: &mut Engine,
    word_0: u32,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
) -> i32 {
    const FORWARD_74_TARGET: u32 = 0x00fd_f3d8;
    e.call(
        FORWARD_74_TARGET,
        &args![word_0, word_1, word_2, word_3, word_4, word_5, word_6],
    )
    .i32()
}

// Typed from 00ee7f10
pub fn forward_75(
    e: &mut Engine,
    word_0: u32,
    word_1: u32,
    word_2: u32,
    word_3: Ptr,
    word_4: u32,
) -> i32 {
    const FORWARD_75_TARGET: u32 = 0x00fd_f02c;
    e.call(
        FORWARD_75_TARGET,
        &args![word_0, word_1, word_2, word_3, word_4],
    )
    .i32()
}

// Typed from 00ee81e0
pub fn forward_76(e: &mut Engine, word_0: u32, word_1: Ptr, word_2: u32) -> i32 {
    const FORWARD_76_TARGET: u32 = 0x00fd_f034;
    e.call(FORWARD_76_TARGET, &args![word_0, word_1, word_2])
        .i32()
}

// Typed from 00ee81e6
pub fn forward_77(e: &mut Engine, word_0: Ptr) -> i32 {
    const FORWARD_77_TARGET: u32 = 0x00fd_f43c;
    e.call(FORWARD_77_TARGET, &args![word_0]).i32()
}

// Typed from 00ee81ec
pub fn forward_78(e: &mut Engine, word_0: Ptr, word_1: i32) -> u32 {
    const FORWARD_78_TARGET: u32 = 0x00fd_f440;
    e.call(FORWARD_78_TARGET, &args![word_0, word_1]).u32()
}

// Typed from 00ee81f2
pub fn forward_79(e: &mut Engine, word_0: Ptr) -> u32 {
    const FORWARD_79_TARGET: u32 = 0x00fd_f444;
    e.call(FORWARD_79_TARGET, &args![word_0]).u32()
}

// Typed from 00ee81f8
pub fn forward_80(e: &mut Engine, word_0: Ptr, word_1: i32) -> u32 {
    const FORWARD_80_TARGET: u32 = 0x00fd_f44c;
    e.call(FORWARD_80_TARGET, &args![word_0, word_1]).u32()
}

// Typed from 00ee8204
#[allow(clippy::too_many_arguments)]
pub fn forward_81(
    e: &mut Engine,
    word_0: Ptr,
    word_1: Ptr,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: Ptr,
) -> i32 {
    const FORWARD_81_TARGET: u32 = 0x00fd_f448;
    e.call(
        FORWARD_81_TARGET,
        &args![word_0, word_1, word_2, word_3, word_4, word_5, word_6],
    )
    .i32()
}

// Typed from 00ee8210
pub fn forward_82(
    e: &mut Engine,
    target_frame: Ptr,
    target_ip: Ptr,
    exception_record: Ptr,
    return_value: Ptr,
) {
    const FORWARD_82_TARGET: u32 = 0x00fd_f174;
    e.call(
        FORWARD_82_TARGET,
        &args![target_frame, target_ip, exception_record, return_value],
    );
}

// Typed from 00fb56c0
pub fn forward_ni_main_sdm_construct(e: &mut Engine) -> u32 {
    const NI_MAIN_SDM: u32 = 0x011f_4414;
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_a5f0,
        crate::nimain::main_sdm::construct(e, crate::word_as(NI_MAIN_SDM))
    )
    .addr()
}

// Typed from 00fb5860
pub fn forward_ni_pixel_format_construct(e: &mut Engine) -> u32 {
    const PIXEL_FORMAT: u32 = 0x011f_4600;
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_cca0,
        crate::nimain::pixel_format::default(e, crate::word_as(PIXEL_FORMAT))
    )
    .addr()
}

// Typed from 00fb97d0
pub fn forward_ni_plane_construct(e: &mut Engine) -> u32 {
    const PLANE: u32 = 0x011f_9604;
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00a6_9940,
        crate::culling::camera::plane_new(e, crate::word_as(PLANE))
    )
    .addr()
}

// Typed from 00fc72d0
pub fn forward_renderer_sdm_construct(e: &mut Engine) -> u32 {
    const RENDERER_SDM: u32 = 0x0126_f104;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_1e30,
        crate::shader::d3d_renderer_helpers::renderer_sdm_register(e, Ptr::new(RENDERER_SDM))
    )
    .addr()
}

// Typed from 00fc791c
pub fn forward_83(e: &mut Engine) {
    const GLOBAL_1: u32 = 0x0126_fc48;
    engine_core::typed_call!(
        super::FAMILY,
        0x00ec_3a1b,
        super::unplaced_b_g4_c::fn_00ec3a1b(e, GLOBAL_1)
    );
}

// Typed from 00fd9bf0
pub fn forward_84(e: &mut Engine) {
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_d290,
        crate::ai::process_lists::destroy(e, crate::word_as(PROCESS_LISTS))
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_2c40, forward_texture_destruct(Ptr)),
        entry!(0x0040_3a40, magic_item_adjust_and_forward_set_flag_wrapper(Ptr, u32) -> u32),
        entry!(0x0040_3a50, magic_item_adjust_and_forward_flag_clear_test(Ptr) -> u32),
        entry!(0x0040_3a60, run_adjust_and_forward_deleting_destructor_shape(Ptr, u32) -> u32),
        entry!(0x0040_3e60, effectitem_forward(Ptr, u32) -> bool),
        entry!(0x0040_46f0, effectitem_forward_2(Ptr, Ptr)),
        entry!(0x0040_7000, forward_vsprintf(Ptr, Ptr, Ptr) -> u32),
        entry!(0x0040_8b20, forward_strcmp(u32, u32) -> i32),
        entry!(0x0040_8b40, adjust_and_forward(Ptr, u32) -> u32),
        entry!(0x0040_98d0, forward_to_member(Ptr)),
        entry!(0x0040_a0f0, forward_to_member_2(Ptr)),
        entry!(0x0040_a110, ret_adjust_and_forward(Ptr, u32)),
        entry!(0x0040_a120, adjust_and_forward_2(Ptr) -> bool),
        entry!(0x0040_a130, adjust_and_forward_3(Ptr, u32) -> u32),
        entry!(0x0040_a1c0, forward_to_member_3(Ptr)),
        entry!(0x0040_ab30, magicitem_forward_crt_strrchr(Ptr, u32) -> Ptr),
        entry!(0x0040_fca0, forward_sleep_import(u32)),
        entry!(0x0043_8260, extra_securitron_face_set_personality(Ptr, u32)),
        entry!(0x0043_8280, extra_securitron_face_set_mood(Ptr, u32)),
        entry!(0x0043_8bf0, forward_remove_all(Ptr)),
        entry!(0x0043_92c0, ni_property_destruct(Ptr)),
        entry!(0x0043_93c0, ni_alpha_property_set_flag_9(Ptr, u8)),
        entry!(0x0043_b1b0, modelloader_forward(Ptr) -> u32),
        entry!(0x0043_b350, modelloader_forward_2(Ptr, u8)),
        entry!(0x0043_b9d0, modelloader_forward_strchr(u32, i32) -> Ptr),
        entry!(0x0043_baa0, ni_pointer_forward_to_member_ni_pointer_assign(Ptr, Ptr) -> Ptr),
        entry!(0x0043_c610, modelloader_call_slot_28(Ptr)),
        entry!(0x0043_c6b0, queued_texture_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0043_ca10, queued_model_generate_key(Ptr)),
        entry!(0x0043_d510, queued_model_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0043_d730, queued_tree_billboard_post_process(Ptr)),
        entry!(0x0043_d820, queued_tree_billboard_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0043_db00, queued_tree_model_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0043_dc50, modelloader_forward_queued_file_destruct(Ptr)),
        entry!(0x0043_e550, queued_kf_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0043_e880, queued_anim_idle_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0043_ea00, queued_replacement_kf_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0043_f060, modelloader_forward_task_pointer_construct(Ptr)),
        entry!(0x0044_0640, modelloader_forward_io_task_base_destruct(Ptr)),
        entry!(
            0x0044_31d0,
            modelloader_forward_model_iterator_base_destruct(Ptr)
        ),
        entry!(
            0x0044_3220,
            modelloader_forward_kf_iterator_base_destruct(Ptr)
        ),
        entry!(0x0044_6a40, queued_replacement_kf_list_check_finished(Ptr)),
        entry!(0x0044_7300, model_loader_build_file_list(Ptr, u32, u32, u32) -> u32),
        entry!(0x0044_9c30, modelloader_forward_3(Ptr)),
        entry!(0x0044_9d40, modelloader_forward_4(Ptr)),
        entry!(0x0044_9ea0, modelloader_forward_5(Ptr)),
        entry!(0x0044_fb00, forward_delete_critical_section(Ptr)),
        entry!(0x0045_1570, tes_forward(u32)),
        entry!(
            0x0045_d930,
            ni_t_primitive_array_forward_cell_array_destruct(Ptr)
        ),
        entry!(
            0x0045_d950,
            tesdatahandler_forward_addon_node_array_destruct(Ptr)
        ),
        entry!(0x0046_2ec0, bs_string_t_forward_to_member_summary_set(Ptr, Ptr) -> Ptr),
        entry!(0x0046_9880, tesdatahandler_forward_mbscmp(u32, u32) -> i32),
        entry!(0x0046_e850, tesdatahandler_forward_make_path_s(Ptr, u32, Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(0x0046_fd30, tesdatahandler_forward_mbsicmp(u32, u32) -> i32),
        entry!(0x0047_6b00, bgsdestructibleobjectform_forward(Ptr, u8)),
        entry!(0x0047_6be0, bgsdestructibleobjectform_forward_2(Ptr) -> u32),
        entry!(
            0x0047_7410,
            bgsdestructibleobjectform_forward_map_remove_at(Ptr)
        ),
        entry!(0x0047_a300, bgsmessageicon_forward_to_member(Ptr) -> u32),
        entry!(0x0047_a380, forward_to_member_4(Ptr, u32)),
        entry!(0x0047_c540, formcomponentcollection_forward_memset(Ptr)),
        entry!(0x0048_2d30, tesdescription_forward_string_length(Ptr) -> u32),
        entry!(0x0048_3080, tesdescription_forward_string_set(Ptr, Ptr)),
        entry!(0x0048_6a90, ni_t_pointer_map_unsigned_int_change_data_p_new_item(Ptr) -> Ptr),
        entry!(0x0048_90e0, tesmodel_forward_to_member(Ptr) -> bool),
        entry!(0x0048_98c0, tesmodel_forward_to_member_mask_test(Ptr, u32) -> u32),
        entry!(
            0x0048_a470,
            tes_model_texture_swap_initialize_data_component(Ptr)
        ),
        entry!(0x0048_b2f0, tesmodeltextureswap_forward_to_member(Ptr, u32)),
        entry!(0x0048_baf0, tes_reaction_form_clear_data_component(Ptr)),
        entry!(0x0048_d0d0, tes_spell_list_clear_data_component(Ptr)),
        entry!(0x0049_ed90, bgsautowater_forward(Ptr, u8)),
        entry!(0x0049_edb0, bgsautowater_forward_2(Ptr, u16)),
        entry!(0x0049_ede0, bgsautowater_forward_3(Ptr, u16)),
        entry!(0x0049_ee10, bgsautowater_forward_4(Ptr, u16)),
        entry!(0x0049_ee30, bgsautowater_forward_5(Ptr, u16)),
        entry!(0x0049_ee80, bgsautowater_forward_6(Ptr, u8)),
        entry!(0x0049_f830, bgsautowater_forward_7(u32, u32) -> bool),
        entry!(0x0049_fa80, forward_to_member_allocate_node(Ptr) -> u32),
        entry!(0x0049_fe00, forward(Ptr)),
        entry!(0x004a_19f0, bgsdecalmanager_forward_setting_float_value() -> f32),
        entry!(0x004a_1a00, bgsdecalmanager_forward_setting_float_value_2() -> f32),
        entry!(
            0x004a_1a10,
            bgsdecalmanager_forward_collision_call(Ptr, u32, u8)
        ),
        entry!(
            0x004a_2c00,
            ni_pointer_forward_to_member_ni_pointer_assign_2(Ptr, u32)
        ),
        entry!(
            0x004a_4440,
            bgsdecalmanager_forward_hit_array_destructor(Ptr)
        ),
        entry!(0x004a_4a10, call_slot_10(Ptr, u32, u32)),
        entry!(0x004a_7090, bgsprimitive_forward_ni_object_destruct(Ptr)),
        entry!(0x004a_7220, bgsprimitive_forward(Ptr)),
        entry!(0x004a_95b0, bgssceneinfo_forward_array_element_address(Ptr, u32) -> Ptr),
        entry!(0x004a_ae30, bipedanim_forward_find_object_by_name(Ptr, Ptr) -> Ptr),
        entry!(0x004a_dd50, bipedanim_forward_to_member_strncpy_s(Ptr, Ptr, u32) -> u32),
        entry!(0x004a_de00, ni_fixed_string_forward_get_object_by_name(Ptr, Ptr) -> Ptr),
        entry!(0x004a_fb00, bipedanim_forward_strlwr_s(u32, u32) -> u32),
        entry!(0x004b_71a0, globalfunc_forward() -> bool),
        entry!(0x004b_7220, get_current_tex_language() -> u32),
        entry!(0x004b_7580, globalfunc_forward_crt_memcpy_s(Ptr, u32, Ptr, u32) -> u32),
        entry!(0x004b_9de0, globalfunc_forward_operator_new(Ptr) -> u32),
        entry!(0x004c_69f0, inventorychanges_forward_string_object_to_chars(Ptr) -> u32),
        entry!(0x004d_8510, forward_2(Ptr) -> u32),
        entry!(0x004d_9190, forward_3(Ptr)),
        entry!(0x004d_cda0, renderer_forward_setting_bool_value() -> u32),
        entry!(0x004d_d130, renderer_forward_powf(f32, f32) -> f32),
        entry!(0x004d_d240, renderer_forward(u32) -> u32),
        entry!(0x004d_eb10, screensplatter_forward(Ptr)),
        entry!(
            0x004e_bb30,
            teswater_forward_effect_param_first_member_destruct(u32)
        ),
        entry!(
            0x004e_bb50,
            teswater_forward_effect_param_second_member_destruct(u32)
        ),
        entry!(0x004e_de70, forward_free(u32)),
        entry!(0x004e_eae0, forward_to_member_member_set(Ptr, u32)),
        entry!(0x004f_10b0, tesweatherlist_forward_to_member(Ptr) -> u32),
        entry!(0x004f_93a0, bgs_addon_node_deleting_destructor_thunk(Ptr, u32) -> Ptr),
        entry!(0x004f_9c90, ret_adjust_and_forward_2(Ptr, u32)),
        entry!(0x004f_9ca0, ret_adjust_and_forward_3(Ptr, u32) -> u16),
        entry!(0x004f_9cb0, adjust_and_forward_4(Ptr, u32) -> u32),
        entry!(0x004f_9cc0, ret_adjust_and_forward_4(Ptr, u32, u32)),
        entry!(0x004f_9ef0, forward_to_member_5(Ptr)),
        entry!(0x004f_b9f0, adjust_and_forward_scalar_deleting_destructor(Ptr, u32) -> u32),
        entry!(
            0x004f_c360,
            bgsplaceablewater_forward_set_flag_bits(Ptr, u8)
        ),
        entry!(
            0x004f_c380,
            bgsplaceablewater_forward_set_flag_bits_2(Ptr, u8)
        ),
        entry!(
            0x004f_c3a0,
            bgsplaceablewater_forward_set_flag_bits_3(Ptr, u8)
        ),
        entry!(
            0x004f_c3c0,
            bgsplaceablewater_forward_set_flag_bits_4(Ptr, u8)
        ),
        entry!(
            0x004f_c3e0,
            bgsplaceablewater_forward_set_flag_bits_5(Ptr, u8)
        ),
        entry!(
            0x004f_c400,
            bgsplaceablewater_forward_set_flag_bits_6(Ptr, u8)
        ),
        entry!(
            0x004f_c450,
            bgsplaceablewater_forward_set_flag_bits_7(Ptr, u8)
        ),
        entry!(
            0x004f_c470,
            bgsplaceablewater_forward_set_flag_bits_8(Ptr, u8)
        ),
        entry!(
            0x004f_c490,
            bgsplaceablewater_forward_set_flag_bits_9(Ptr, u8)
        ),
        entry!(0x004f_cbf0, adjust_and_forward_5(Ptr, u32) -> u32),
        entry!(0x004f_d360, forward_4(Ptr) -> bool),
        entry!(0x004f_df20, bgsprojectile_forward_flags_test(Ptr) -> bool),
        entry!(0x004f_df40, bgsprojectile_forward_flags_test_2(Ptr) -> bool),
        entry!(0x004f_e250, adjust_and_forward_6(Ptr, u32) -> u32),
        entry!(0x004f_e630, adjust_and_forward_7(Ptr, u32) -> u32),
        entry!(
            0x004f_f190,
            bgs_talking_activator_clear_radio_station_list()
        ),
        entry!(0x004f_fa90, adjust_and_forward_8(Ptr, u32) -> u32),
        entry!(0x0050_1b90, forward_5(Ptr, Ptr)),
        entry!(0x0050_1cc0, adjust_and_forward_9(Ptr, u32) -> u32),
        entry!(0x0050_3bb0, adjust_and_forward_second_base_destructor(Ptr, u32) -> u32),
        entry!(0x0050_3bc0, adjust_and_forward_third_base_destructor(Ptr, u32) -> u32),
        entry!(0x0050_3e70, forward_to_member_set_string(Ptr)),
        entry!(0x0050_4620, tescasinochips_forward_to_member_memset(Ptr)),
        entry!(0x0050_4fe0, ret_adjust_and_forward_5(Ptr, u32, u32)),
        entry!(0x0050_4ff0, adjust_and_forward_10(Ptr, u32) -> u32),
        entry!(0x0050_5000, tes_combat_style_forward_lookup_form() -> u32),
        entry!(
            0x0050_7550,
            teseffectshader_forward_to_member_set_pointer(Ptr, u32)
        ),
        entry!(
            0x0050_7810,
            tes_effect_shader_stop_particle_shader(Ptr, u32, u32)
        ),
        entry!(0x0050_8db0, adjust_and_forward_11(Ptr, u32) -> u32),
        entry!(0x0050_8df0, adjust_and_forward_12(Ptr, u32) -> u32),
        entry!(0x0050_94d0, tesfurniture_forward_to_member(Ptr, u32) -> Ptr),
        entry!(0x0050_9a00, adjust_and_forward_13(Ptr, u32) -> u32),
        entry!(0x0050_a590, adjust_and_forward_14(Ptr, u32) -> u32),
        entry!(0x0050_a760, adjust_and_forward_15(Ptr, u32) -> u32),
        entry!(0x0050_ade0, adjust_and_forward_16(Ptr, u32) -> u32),
        entry!(0x0050_b3f0, adjust_and_forward_17(Ptr, u32) -> u32),
        entry!(0x0050_e6a0, ret_adjust_and_forward_6(Ptr, u32, u32)),
        entry!(0x0050_e6b0, ret_adjust_and_forward_7(Ptr, u32)),
        entry!(0x0051_0380, forward_node_previous(Ptr, u32) -> u32),
        entry!(0x0051_04b0, forward_memcmp(u32, u32, u32) -> u32),
        entry!(0x0051_1840, forward_to_member_get_location_name(Ptr) -> u32),
        entry!(0x0051_1940, adjust_and_forward_18(Ptr, u32) -> u32),
        entry!(0x0051_1e30, adjust_and_forward_19(Ptr, u32) -> u32),
        entry!(0x0051_2010, forward_to_member_6(Ptr)),
        entry!(0x0051_2810, tesobjectarma_forward_swap_word16(Ptr)),
        entry!(0x0051_29c0, ret_adjust_and_forward_8(Ptr, u32, u32)),
        entry!(0x0051_29d0, ret_adjust_and_forward_9(Ptr, u32)),
        entry!(0x0051_29e0, ret_adjust_and_forward_10(Ptr, u32) -> u16),
        entry!(0x0051_44f0, ret_adjust_and_forward_11(Ptr, u32) -> u16),
        entry!(0x0051_5010, tesobjectbook_forward(Ptr, u32, u32, u8, u32, u32) -> u32),
        entry!(0x0051_5400, run_adjust_and_forward(Ptr, u32) -> u32),
        entry!(0x0051_5410, ret_adjust_and_forward_12(Ptr, u32, u32)),
        entry!(0x0051_5420, ret_adjust_and_forward_13(Ptr, u32)),
        entry!(0x0051_5430, ret_adjust_and_forward_14(Ptr, u32) -> u16),
        entry!(0x0051_56b0, run_forward_to_member(Ptr)),
        entry!(0x0051_60d0, ret_adjust_and_forward_15(Ptr, u32, u32)),
        entry!(0x0051_60e0, ret_adjust_and_forward_16(Ptr, u32)),
        entry!(0x0051_7610, forward_6(Ptr)),
        entry!(0x0051_7690, forward_to_member_package_target_get_targ_type(Ptr) -> u32),
        entry!(0x0051_9cb0, adjust_and_forward_20(Ptr, u32) -> u32),
        entry!(0x0051_a660, ret_adjust_and_forward_17(Ptr, u32) -> u16),
        entry!(0x0051_a670, ret_adjust_and_forward_18(Ptr, u32, u32)),
        entry!(0x0051_a680, adjust_and_forward_21(Ptr, u32) -> u32),
        entry!(0x0051_a690, ret_adjust_and_forward_19(Ptr, u32)),
        entry!(0x0051_b130, adjust_and_forward_22(Ptr, u32) -> u32),
        entry!(0x0051_cfe0, tesobjecttree_forward(Ptr)),
        entry!(0x0052_4cf0, tesobjectweap_forward(Ptr) -> u32),
        entry!(0x0052_7ce0, exteriorcellloader_forward(Ptr)),
        entry!(0x0052_7e30, exteriorcellloader_forward_2(Ptr) -> Ptr),
        entry!(0x0052_85a0, exteriorcellloader_call_slot_44(Ptr) -> u32),
        entry!(0x0052_a880, drb_print_info(Ptr, Ptr)),
        entry!(0x0052_b410, initialize_data_forward_to_member_memset(Ptr)),
        entry!(0x0052_baf0, tesimagespacemodifier_forward_key_interpolator_construct(Ptr) -> u32),
        entry!(0x0052_d220, tesimagespacemodifier_forward(Ptr)),
        entry!(
            0x0052_d3b0,
            tesimagespacemodifier_forward_to_member_pointer_assign(Ptr, u32)
        ),
        entry!(
            0x0053_9f20,
            tesland_forward_to_member_texturing_property_set(Ptr, u32)
        ),
        entry!(0x0054_1cb0, tesobjectcell_call_slot_94(Ptr) -> u32),
        entry!(0x0054_22b0, ni_t_array_forward_ni_array_destruct(Ptr)),
        entry!(
            0x0054_67c0,
            tesobjectcell_forward_node_set_flag_bits(Ptr, bool)
        ),
        entry!(
            0x0054_68b0,
            tesobjectcell_forward_node_set_flag_bits_2(Ptr, bool)
        ),
        entry!(0x0054_8210, tesobjectcell_forward_to_member_string_get_text(Ptr) -> Ptr),
        entry!(
            0x0054_9610,
            tesobjectcell_forward_to_member_slot_assign(Ptr, u32)
        ),
        entry!(0x0055_7090, tesobjectcell_forward_to_member(Ptr) -> bool),
        entry!(0x0056_d6c0, tesobjectrefr_forward(Ptr)),
        entry!(0x0056_d7a0, tesobjectrefr_forward_to_member(Ptr)),
        entry!(0x0057_3150, tesobjectrefr_call_slot_1e8(Ptr) -> u32),
        entry!(0x0057_3eb0, tesobjectrefr_forward_2(Ptr) -> bool),
        entry!(0x0057_3f00, tesobjectrefr_forward_3(Ptr, u8)),
        entry!(0x0057_63f0, tesobjectrefr_call_slot_1b0(Ptr, u32) -> u32),
        entry!(0x0057_6640, tesobjectrefr_forward_4(Ptr, u8)),
        entry!(0x0057_6660, tesobjectrefr_forward_5(Ptr, u8)),
        entry!(0x0057_71d0, tesobjectrefr_forward_6(u32) -> u32),
        entry!(0x0057_acc0, tesobjectrefr_forward_7(u32) -> u32),
        entry!(0x0057_fef0, bs_string_t_forward_to_member_string_set(Ptr, u32) -> u32),
        entry!(0x0058_0080, teswaterform_forward_to_member_texture_name_length(Ptr) -> u32),
        entry!(0x0058_00a0, teswaterform_forward_to_member_string_text_or_empty(Ptr) -> u32),
        entry!(0x0058_00c0, teswaterform_forward_to_member_pointer_assign(Ptr, u32) -> u32),
        entry!(0x0058_00e0, ni_pointer_forward_to_member_pointer_copy(Ptr, u32) -> u32),
        entry!(
            0x0058_02d0,
            teswaterform_forward_placeable_set_flag(Ptr, u8)
        ),
        entry!(
            0x0058_02f0,
            teswaterform_forward_placeable_set_flag_2(Ptr, u8)
        ),
        entry!(0x0058_0310, teswaterform_forward_placeable_set_flag_3(Ptr, u8) -> u32),
        entry!(
            0x0058_0540,
            teswaterform_forward_placeable_set_flag_4(Ptr, u8)
        ),
        entry!(
            0x0058_0560,
            teswaterform_forward_placeable_set_flag_5(Ptr, u8)
        ),
        entry!(
            0x0058_0580,
            teswaterform_forward_placeable_set_flag_6(Ptr, u8)
        ),
        entry!(
            0x0058_05a0,
            teswaterform_forward_placeable_set_flag_7(Ptr, u8)
        ),
        entry!(0x0058_6980, tesworldspace_forward_default_location_text() -> Ptr),
        entry!(0x0058_b450, forward_7(Ptr)),
        entry!(0x0058_b830, forward_member_destruct(Ptr)),
        entry!(0x0058_d670, adjust_and_forward_23(Ptr, u32) -> u32),
        entry!(
            0x0058_eb10,
            bgs_impact_data_set_forward_to_member_memset(Ptr)
        ),
        entry!(0x0059_3230, run_adjust_and_forward_2(Ptr, u32) -> u32),
        entry!(0x0059_add0, tescaravan_forward(Ptr, Ptr)),
        entry!(0x0059_adf0, tescaravan_forward_2(Ptr, Ptr)),
        entry!(0x0059_b820, forward_8(Ptr, u32, u8) -> u32),
        entry!(0x005b_9e80, tesscriptfunctions_forward(f32) -> f32),
        entry!(0x005b_bc10, tesscriptfunctions_forward_to_member(Ptr)),
        entry!(
            0x005b_f840,
            tesscriptfunctions_forward_renderer_set_byte(u8)
        ),
        entry!(0x005c_0880, tesscriptfunctions_forward_to_member_controller_part_value(Ptr) -> u32),
        entry!(0x005c_53d0, tesscriptfunctions_forward_ring_y(f32) -> f32),
        entry!(
            0x005c_e040,
            tesscriptfunctions_forward_faction_set_flag_bits(Ptr, u8)
        ),
        entry!(
            0x005d_1070,
            tesscriptfunctions_forward_actor_base_data_set_flag_bit(Ptr, u8)
        ),
        entry!(
            0x005d_1720,
            tesscriptfunctions_forward_audio_mute_type(Ptr, u32, u32)
        ),
        entry!(0x005d_1740, tesscriptfunctions_forward_2(Ptr, u32)),
        entry!(0x005d_4c20, tesscriptfunctions_call_slot_144(Ptr, f32)),
        entry!(0x005d_c270, tesscriptfunctions_forward_3(f32) -> f32),
        entry!(0x005d_c330, tesscriptfunctions_forward_4(f32) -> f32),
        entry!(
            0x005d_d7b0,
            tesscriptfunctions_forward_array_94_destruct(Ptr)
        ),
        entry!(
            0x005d_d7d0,
            tesscriptfunctions_forward_array_a4_destruct(Ptr)
        ),
        entry!(
            0x005d_d7f0,
            tesscriptfunctions_forward_array_b4_destruct(Ptr)
        ),
        entry!(
            0x005d_d810,
            tesscriptfunctions_forward_array_c4_destruct(Ptr)
        ),
        entry!(0x005d_e080, tesscriptfunctions_forward_form_flag_test(Ptr) -> bool),
        entry!(0x005d_fa10, tesscriptfunctions_forward_dlc_system_utility_instance(Ptr) -> u32),
        entry!(0x005e_6490, bgs_entry_point_function_data_forward(Ptr)),
        entry!(0x005e_9690, bgsperk_forward_add_chunk_empty(Ptr)),
        entry!(0x005e_9860, bgs_perk_entry_forward(Ptr)),
        entry!(
            0x005e_aa50,
            bgs_entry_point_perk_entry_apply_perk_entry(Ptr, Ptr, u8)
        ),
        entry!(
            0x005e_aa80,
            bgs_entry_point_perk_entry_remove_perk_entry(Ptr, Ptr, u8)
        ),
        entry!(0x005e_c1f0, bgsquestobjective_forward(Ptr)),
        entry!(0x005e_daf0, forward_to_member_7(Ptr)),
        entry!(0x005e_f150, bs_simple_array_foot_ik_leg_data_1024_allocate(Ptr, u32) -> u32),
        entry!(0x005e_f180, bs_simple_array_foot_ik_leg_data_1024_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x005e_f330, look_ik_head_data_forward_allocate(Ptr, u32) -> u32),
        entry!(0x005e_f360, look_ik_head_data_forward_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x005e_f510, grab_ik_arm_data_forward_allocate(Ptr, u32) -> u32),
        entry!(0x005e_f540, grab_ik_arm_data_forward_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x005f_5800, call_slot_48(Ptr)),
        entry!(0x005f_9040, tescreature_forward_form_flags_test(Ptr) -> bool),
        entry!(0x005f_9060, tescreature_forward_form_flags_test_2(Ptr) -> bool),
        entry!(0x005f_9080, tescreature_forward_form_flags_test_3(Ptr) -> bool),
        entry!(0x005f_90a0, tescreature_forward_form_flags_test_4(Ptr) -> bool),
        entry!(0x005f_b430, tescreature_forward(Ptr, Ptr)),
        entry!(0x005f_bf70, ret_adjust_and_forward_20(Ptr, u32)),
        entry!(0x005f_bf80, ret_adjust_and_forward_21(Ptr, u32, u32)),
        entry!(0x005f_bf90, ret_adjust_and_forward_22(Ptr, u32) -> u16),
        entry!(0x005f_bfa0, adjust_and_forward_24(Ptr, u32) -> u32),
        entry!(0x005f_bfb0, ret_adjust_and_forward_23(Ptr, u32)),
        entry!(0x005f_bfc0, ret_adjust_and_forward_24(Ptr, u32, u32)),
        entry!(0x005f_bfd0, ret_adjust_and_forward_25(Ptr, u32) -> u16),
        entry!(0x005f_bfe0, ret_adjust_and_forward_26(Ptr, u32) -> u16),
        entry!(0x005f_bff0, adjust_and_forward_25(Ptr, u32) -> u32),
        entry!(0x005f_c000, ret_adjust_and_forward_27(Ptr, u32)),
        entry!(0x005f_c010, ret_adjust_and_forward_28(Ptr, u32, u32)),
        entry!(0x005f_c020, ret_adjust_and_forward_29(Ptr, u32, u32)),
        entry!(0x005f_c030, ret_adjust_and_forward_30(Ptr, u32) -> u16),
        entry!(0x005f_c040, ret_adjust_and_forward_31(Ptr, u32)),
        entry!(0x005f_c840, forward_9(Ptr)),
        entry!(0x005f_d3b0, tesfaction_forward_to_member(Ptr, u32) -> u32),
        entry!(0x005f_e030, adjust_and_forward_26(Ptr, u32) -> u32),
        entry!(0x005f_ea20, tesidleform_forward_to_member_swap_short(Ptr)),
        entry!(0x005f_f880, adjust_and_forward_27(Ptr, u32) -> u32),
        entry!(0x005f_fbd0, tesidlemanager_forward(Ptr)),
        entry!(0x0060_0d70, tesidlemanager_forward_2(Ptr)),
        entry!(0x0060_55d0, tesnpc_forward(Ptr, u32) -> u32),
        entry!(0x0060_af60, tesnpc_forward_2(Ptr, u16)),
        entry!(0x0060_b1d0, tesnpc_forward_test_actor_flags(Ptr) -> u32),
        entry!(0x0060_b1f0, tesnpc_forward_test_actor_flags_2(Ptr) -> u32),
        entry!(0x0060_b210, tesnpc_forward_3(Ptr, u8)),
        entry!(
            0x0060_bed0,
            tesnpc_forward_uninitialized_fill(u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0061_6dc0, forward_to_member_string_destruct(Ptr)),
        entry!(0x0061_7e80, forward_10(Ptr)),
        entry!(0x0061_8940, run_forward(Ptr)),
        entry!(0x0061_89a0, tes_form_call_slot_28(Ptr, u32) -> u8),
        entry!(0x0061_9010, run_forward_to_member_string_set(Ptr, Ptr)),
        entry!(
            0x0061_cfd0,
            testopicinfo_forward_to_member_string_set(Ptr, u32)
        ),
        entry!(0x0061_e760, spellitem_forward(Ptr, Ptr) -> Ptr),
        entry!(
            0x0061_eb40,
            testopicinfo_forward_to_member_string_set_2(Ptr, Ptr)
        ),
        entry!(0x0066_e910, forward_11()),
        entry!(
            0x0067_c670,
            packagedatapatrol_forward_to_member_action_release(Ptr)
        ),
        entry!(0x0068_25e0, run_forward_2(Ptr)),
        entry!(0x0068_2680, run_forward_3(Ptr)),
        entry!(0x0068_3480, bstempeffectdebris_forward(Ptr, u32) -> bool),
        entry!(0x0068_ab60, forward_12(Ptr)),
        entry!(
            0x0068_b4a0,
            bstempeffectsimpledecal_forward_queued_file_pointer_assign()
        ),
        entry!(
            0x0068_e740,
            bstempeffectsimpledecal_forward_to_member_property_list_clear(Ptr)
        ),
        entry!(
            0x0070_aca0,
            interfacemanager_forward_pointer_list_remove_all()
        ),
        entry!(0x0070_bba0, interfacemanager_forward_audio_pause_type(Ptr)),
        entry!(0x0070_bbe0, forward_13(Ptr)),
        entry!(0x0070_bc00, forward_14(Ptr)),
        entry!(0x0070_f670, interfacemanager_forward_to_member(Ptr) -> u32),
        entry!(0x0071_8c70, interfacemanager_forward(Ptr)),
        entry!(0x0076_87b0, hackingmenu_forward(Ptr)),
        entry!(0x0076_a3d0, hackingmenu_forward_2(Ptr, Ptr) -> bool),
        entry!(0x0077_00b0, ni_pointer_forward_to_member(Ptr, Ptr)),
        entry!(0x0077_b2e0, hudmainmenu_forward(Ptr)),
        entry!(0x0077_f5c0, hudmainmenu_forward_2(Ptr)),
        entry!(0x0078_d1d0, loadingmenu_forward_try_enter_critical_section(Ptr) -> i32),
        entry!(0x007c_b560, startmenu_forward_list_box_base_destroy(Ptr)),
        entry!(0x007d_1b30, startmenu_forward_float_at_object() -> f32),
        entry!(0x007d_30d0, startmenu_forward_setting_get_bool() -> u8),
        entry!(0x007d_6720, startmenu_forward_network_system_utility_instance(Ptr) -> u32),
        entry!(0x007d_9ec0, startmenu_forward_string_destruct(Ptr)),
        entry!(0x007e_8840, forward_set_box_as_checked(Ptr)),
        entry!(0x007e_b8a0, vatsmenu_forward_audio_pause_type(u32)),
        entry!(0x007e_c380, vatsmenu_forward_audio_resume_type(u32)),
        entry!(
            0x007f_6a00,
            vatsmenu_forward_to_member_list_destruct_46ffb0(u32)
        ),
        entry!(0x007f_7770, forward_15(Ptr)),
        entry!(
            0x007f_9010,
            ni_pointer_forward_to_member_pointer_assign(Ptr, u32)
        ),
        entry!(0x007f_a200, fopipboymanager_forward(Ptr)),
        entry!(
            0x007f_c2b0,
            forenderedmenu_forward_to_member_pointer_set(Ptr, u32)
        ),
        entry!(0x007f_e910, forenderedmenuracesex_forward(Ptr, u32)),
        entry!(0x007f_e930, forenderedmenuracesex_forward_2(Ptr) -> u32),
        entry!(0x007f_f8c0, forenderedterminal_forward(Ptr) -> bool),
        entry!(0x007f_fad0, forenderedterminal_forward_2(Ptr) -> u32),
        entry!(0x007f_fb60, forenderedterminal_forward_3(u32)),
        entry!(0x0081_5360, playercharacter_call_slot_20(Ptr)),
        entry!(
            0x0081_d390,
            magic_shader_hit_effect_init_load_game(Ptr, u32, u32)
        ),
        entry!(
            0x0081_d9d0,
            magic_shader_hit_effect_init_load_game_ov2(Ptr, Ptr)
        ),
        entry!(0x0082_64b0, paralysis_effect_finish(Ptr)),
        entry!(
            0x0082_6550,
            paralysis_effect_finish_init_load_game(Ptr, Ptr)
        ),
        entry!(0x0082_9b90, vampirism_effect_copy_data(Ptr, Ptr)),
        entry!(0x0082_f190, forward_to_member_8(Ptr)),
        entry!(0x0082_f1d0, forward_to_member_9(Ptr)),
        entry!(0x0083_73f0, forward_16(Ptr)),
        entry!(0x0083_e0a0, forward_to_member_10(Ptr) -> u32),
        entry!(0x0084_3220, bgsreconstructformsinallfilesmap_forward(Ptr)),
        entry!(0x0084_4500, forward_to_member_11(Ptr) -> Ptr),
        entry!(0x0085_7210, tessaveloadgame_forward_file_flush(Ptr)),
        entry!(
            0x0085_7350,
            tessaveloadgame_forward_init_array_destruct(Ptr)
        ),
        entry!(0x0085_7ba0, tessaveloadgame_forward_file_read(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x0085_fbb0, bs_file_forward_bsfile_destruct(Ptr)),
        entry!(0x0086_0e00, tessaveloadgame_forward_strpbrk(Ptr, Ptr) -> Ptr),
        entry!(
            0x0086_40e0,
            ni_t_large_primitive_array_forward_array_destruct_body(Ptr)
        ),
        entry!(0x0086_7270, bgs_movie_player_pause_music(Ptr)),
        entry!(0x0086_7280, bgs_movie_player_unpause_music(Ptr)),
        entry!(0x0087_a0c0, seen_data_save_game_ov2(Ptr, u32)),
        entry!(0x0087_a0e0, seen_data_load_game_ov2(Ptr, u32)),
        entry!(0x0087_a770, forward_word_at_0xc_is_zero(Ptr) -> bool),
        entry!(0x0087_d5e0, forward_17(Ptr, u32) -> u32),
        entry!(0x008c_7270, forward_element_destruct_body(Ptr)),
        entry!(
            0x008c_7490,
            ailineartaskthreadmanager_forward_to_member_semaphore_wait(Ptr)
        ),
        entry!(
            0x008c_8a50,
            actor_update_task_data_handle_end_message(Ptr, u32)
        ),
        entry!(0x008c_9fb0, ai_task_thread_release_semaphore(Ptr)),
        entry!(0x008d_47d0, creature_forward_refr_set_3d(Ptr, u32, u8)),
        entry!(
            0x008d_8400,
            middle_high_process_set_run_once_procedure_index(Ptr, u32)
        ),
        entry!(
            0x008d_8440,
            middle_high_process_add_to_run_once_procedure_index(Ptr, u32)
        ),
        entry!(0x008d_98c0, highprocess_forward(Ptr)),
        entry!(0x008d_aef0, high_process_free_up_special_idle(Ptr, u32)),
        entry!(0x008d_bda0, pathing_location_forward_to_member(Ptr, Ptr)),
        entry!(0x008d_f000, highprocess_forward_to_member(Ptr)),
        entry!(0x008e_0ad0, highprocess_forward_2(Ptr, Ptr, f32)),
        entry!(
            0x0090_5ae0,
            highprocess_forward_message_holder_destruct(Ptr)
        ),
        entry!(0x0090_5b90, adjust_and_forward_28(Ptr, u32) -> u32),
        entry!(0x0090_5c30, lipsyncbackgroundmanager_forward(Ptr)),
        entry!(0x0090_5e00, lip_task_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0090_60f0, lipsyncbackgroundmanager_call_slot_14(Ptr, u32)),
        entry!(
            0x0091_57c0,
            middlehighprocess_forward_to_member_queued_file_pointer_release(Ptr)
        ),
        entry!(0x0091_5ef0, middlehighprocess_forward_actor_byte_70(Ptr, u32) -> u8),
        entry!(0x0091_77a0, middle_high_process_process_accompany(Ptr, u32)),
        entry!(
            0x0091_c7c0,
            middle_high_process_cast_ability(Ptr, u32, u32, u8)
        ),
        entry!(
            0x0091_c7e0,
            middle_high_process_transfer_disease(Ptr, u32, u32, u32, u8)
        ),
        entry!(0x0091_f100, middle_high_process_process_steal(Ptr, u32)),
        entry!(
            0x0092_2ad0,
            middle_high_process_process_get_up_one_hour(Ptr, u32)
        ),
        entry!(
            0x0092_8d00,
            middlehighprocess_forward_to_member_controller_set_value_450(u32, u32)
        ),
        entry!(0x0093_7b30, modifierlist_forward(Ptr)),
        entry!(0x0093_7d50, forward_18(Ptr, u32)),
        entry!(0x0093_8160, forward_set_or_clear_flag_mask(Ptr, u8)),
        entry!(0x0093_9680, playercharacter_call_slot_20_2(Ptr)),
        entry!(0x0093_97e0, actor_controls_disabled(Ptr) -> u8),
        entry!(0x0093_d4f0, playercharacter_forward() -> u8),
        entry!(0x0094_c380, playercharacter_forward_2(Ptr)),
        entry!(0x0094_c640, playercharacter_forward_modifier_item_getter(Ptr, u32, u32) -> f32),
        entry!(
            0x0094_c660,
            playercharacter_forward_modifier_item_setter(Ptr, u32, f32)
        ),
        entry!(
            0x0094_c870,
            playercharacter_forward_magic_caster_cast_ability(Ptr, u32, u8)
        ),
        entry!(
            0x0094_c890,
            playercharacter_forward_magic_caster_transfer_disease(Ptr, u32, u32, u8)
        ),
        entry!(0x0094_ca20, playercharacter_forward_magic_target_add_target(Ptr, u32, u32, u32, u8) -> u8),
        entry!(
            0x0094_fce0,
            playercharacter_forward_to_member_process_lists_print_lists(Ptr, u32, u32)
        ),
        entry!(
            0x0094_fd10,
            character_progression_forward_to_member_character_progression_reward_experience(
                Ptr, u32
            )
        ),
        entry!(0x0095_ee60, playercharacter_forward_3() -> u32),
        entry!(0x0096_a730, forward_19(Ptr)),
        entry!(0x0096_a930, forward_20(Ptr)),
        entry!(0x0097_8ed0, ni_pointer_forward_to_member_2(Ptr, u32) -> u32),
        entry!(0x0097_8f10, forward_21(Ptr) -> u32),
        entry!(0x0097_9bb0, run_forward_4(Ptr, u32)),
        entry!(0x0097_9f50, combataction_forward_to_member_list_find(Ptr, u32, u32) -> bool),
        entry!(0x0097_adc0, forward_to_member_list_add(Ptr, u32, u32)),
        entry!(0x0097_ade0, forward_to_member_list_add_2(Ptr, u32, u32)),
        entry!(
            0x0097_bc60,
            combatactions_forward_to_member_list_add(Ptr, u32, u32)
        ),
        entry!(
            0x0097_c070,
            combatactions_forward_to_member_list_remove(Ptr, u32)
        ),
        entry!(
            0x0097_c240,
            combatactions_forward_to_member_list_remove_2(Ptr, u32)
        ),
        entry!(
            0x0097_c260,
            combatactions_forward_to_member_list_remove_3(Ptr, u32)
        ),
        entry!(0x0097_c470, combatactions_forward(Ptr)),
        entry!(0x0097_fd40, combatcontroller_forward(Ptr) -> bool),
        entry!(0x0098_2610, run_forward_5(Ptr)),
        entry!(0x0098_4390, run_forward_to_member_list_add(Ptr, u32, u32)),
        entry!(0x0098_ebc0, combatgroup_forward_search_location_slot(Ptr, u32) -> u32),
        entry!(0x0098_efa0, bs_simple_array_combat_target_allocate(Ptr, u32) -> u32),
        entry!(0x0098_efd0, bs_simple_array_combat_target_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x0098_f280, combatgroup_forward_array_realloc_bytes(Ptr, u32, u32) -> u32),
        entry!(0x0099_0a80, combatgroupstrategy_forward_to_member_array_element(Ptr, u32) -> Ptr),
        entry!(0x0099_0aa0, combatgroupstrategy_forward_to_member_array_element_2(Ptr, u32) -> Ptr),
        entry!(0x0099_1130, forward_22(Ptr)),
        entry!(0x0099_3bf0, combatmanager_forward_to_member(Ptr) -> Ptr),
        entry!(0x0099_5870, combatplanner_forward_to_member(Ptr) -> bool),
        entry!(0x0099_5890, combatplanner_forward_to_member_2(Ptr)),
        entry!(0x0099_6ed0, combat_procedure_save_game(Ptr, Ptr)),
        entry!(0x0099_6ef0, combat_procedure_load_game(Ptr, Ptr)),
        entry!(0x0099_89d0, combatstate_forward(u32) -> bool),
        entry!(0x0099_9100, combatstate_forward_2(Ptr)),
        entry!(0x0099_b520, combatstate_forward_3(Ptr, u32)),
        entry!(0x0099_c210, combatstate_forward_to_member(u32)),
        entry!(0x009a_1240, combatstate_forward_4(u32) -> u32),
        entry!(0x009a_3280, combatstate_forward_5(Ptr, u32) -> Ptr),
        entry!(0x009a_b9a0, continuous_beam_projectile_set_kill(Ptr, u32)),
        entry!(0x009a_c170, explosion_forward_to_member(Ptr, Ptr) -> u32),
        entry!(0x009a_c9a0, explosion_call_slot_c4(Ptr)),
        entry!(0x009a_fc10, explosion_forward(Ptr)),
        entry!(0x009a_fc30, explosion_forward_to_member_2(Ptr) -> Ptr),
        entry!(0x009a_fc50, explosion_forward_to_member_3(Ptr) -> u32),
        entry!(0x009b_2770, explosion_forward_2(Ptr, u32)),
        entry!(0x009b_2db0, explosion_forward_3(Ptr)),
        entry!(0x009c_afc0, combat_procedure_attack_grenade_shutdown(Ptr)),
        entry!(0x009c_c4b0, combatprocedureattackmelee_forward(Ptr, u32)),
        entry!(0x009d_1dc0, disarmed(Ptr, u32)),
        entry!(0x009d_3370, combatprocedurebeincover_forward_to_member(Ptr) -> bool),
        entry!(
            0x009d_7c00,
            combat_state_forward_to_member_state_copy_record(u32, u32)
        ),
        entry!(0x009e_9c10, forward_23(Ptr)),
        entry!(0x009e_a680, player_mover_init_load_game(Ptr, u32)),
        entry!(0x009e_d010, forward_24(Ptr, Ptr)),
        entry!(0x009f_6190, sandboxpackage_forward(Ptr, u32) -> Ptr),
        entry!(0x009f_87b0, tes_package_forward(Ptr)),
        entry!(0x009f_8a80, spectatorpackage_forward(Ptr, u32) -> Ptr),
        entry!(0x009f_8d60, bs_simple_array_spectator_threat_info_allocate(Ptr, u32) -> u32),
        entry!(0x009f_8d90, bs_simple_array_spectator_threat_info_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x009f_9968, forward_25(u32)),
        entry!(0x009f_9d50, forward_26(Ptr, Ptr) -> u32),
        entry!(0x009f_dd50, adjust_and_forward_29(Ptr, u32) -> u32),
        entry!(0x00a2_2640, forward_to_member_string_set_text(u32) -> u32),
        entry!(0x00a2_5e00, filetime_forward_to_member_import_compare_file_time(u32, u32) -> i32),
        entry!(0x00a2_f8a0, forward_27(Ptr, Ptr, Ptr)),
        entry!(0x00a5_7620, forward_28(Ptr, Ptr, Ptr)),
        entry!(0x00a5_d7a0, forward_29(Ptr, Ptr, Ptr)),
        entry!(0x00aa_0ab0, forward_30(Ptr, Ptr, Ptr)),
        entry!(0x00aa_0ad0, forward_31(Ptr, Ptr) -> bool),
        entry!(0x00aa_2ea0, forward_mem_stream_write_body(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6690, forward_copy_strings(u32, u32, u32) -> u32),
        entry!(0x00af_e590, forward_build_file_list(u32, u32, u32) -> u32),
        entry!(0x00b4_9050, forward_free_2(u32, u32)),
        entry!(0x00ba_8650, forward_32(Ptr, u32) -> u32),
        entry!(0x00ba_8660, forward_33(Ptr, u32) -> u32),
        entry!(0x00ba_87d0, forward_34(Ptr, Ptr) -> bool),
        entry!(0x00bc_3770, forward_35(Ptr, Ptr) -> bool),
        entry!(0x00be_08b0, forward_thunk_target(Ptr)),
        entry!(0x00c0_4950, forward_36(Ptr) -> u32),
        entry!(0x00c1_a390, tall_grass_tri_strips_forward_strips_create_clone(Ptr, u32) -> u32),
        entry!(0x00c1_a630, forward_shape_create_clone(Ptr, u32) -> u32),
        entry!(0x00c6_4da0, attach_point_pair_set_first(Ptr, Ptr) -> u32),
        entry!(0x00c6_4dc0, attach_point_pair_set_second(Ptr, Ptr) -> u32),
        entry!(0x00c6_5160, ni_stream_forward(Ptr, Ptr)),
        entry!(0x00c6_5290, bs_attach_points_is_equal(Ptr, Ptr) -> u8),
        entry!(0x00c6_57f0, forward_37(Ptr, Ptr, Ptr)),
        entry!(0x00c6_6240, bhk_world_set_hk_object(Ptr, u32)),
        entry!(0x00c6_6630, bhk_on_startup_callback_delete_adjustor_8(Ptr, u8) -> Ptr),
        entry!(0x00c6_6640, bhk_on_startup_callback_delete_adjustor_12(Ptr, u8) -> Ptr),
        entry!(0x00c6_6650, bhk_on_startup_callback_delete_adjustor_16(Ptr, u8) -> Ptr),
        entry!(0x00c6_6660, bhk_on_startup_callback_delete_adjustor_20(Ptr, u8) -> Ptr),
        entry!(0x00c6_6be0, bhk_world_scale_origin(Ptr, Ptr)),
        entry!(
            0x00c6_b5e0,
            bhk_ni_collision_object_set_scene_graph_object(Ptr, Ptr)
        ),
        entry!(0x00c7_5f40, bhkragdollcontroller_forward_memory_allocate(Ptr, u32) -> u32),
        entry!(0x00c7_a5d0, bs_simple_array_bone_transf_allocate(Ptr, u32) -> u32),
        entry!(0x00c7_a600, bs_simple_array_bone_transf_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x00c8_4cc0, bhk_shape_link_object(Ptr, Ptr)),
        entry!(
            0x00c8_6380,
            hkp_motion_set_center_of_mass_in_local(Ptr, u32)
        ),
        entry!(0x00c8_63a0, hkp_motion_set_position(Ptr, u32)),
        entry!(0x00c8_63c0, hkp_motion_set_rotation(Ptr, u32)),
        entry!(0x00c8_6400, hkp_motion_set_transform(Ptr, u32)),
        entry!(0x00c8_76d0, bhk_serializable_post_init(Ptr, u32)),
        entry!(0x00c8_76f0, bhk_serializable_clone_crit_lock()),
        entry!(0x00c8_7700, bhk_serializable_clone_crit_unlock()),
        entry!(0x00c9_8240, adjust_and_forward_30(Ptr, u32) -> u32),
        entry!(
            0x00c9_db60,
            hkp_box_shape_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(
            0x00c9_e3a0,
            hkp_phantom_callback_shape_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(
            0x00c9_e820,
            hkp_shape_phantom_deallocate_internal_arrays(Ptr)
        ),
        entry!(0x00ca_3b00, hkpackednitristripsshape_adjust_and_forward(u32, u32) -> u32),
        entry!(0x00ca_6610, bhk_ni_tri_strips_shape_can_share(Ptr, Ptr) -> u8),
        entry!(
            0x00ca_a1b0,
            bhklimitedhingeconstraint_forward_constraint_set_entity_b(Ptr, u32)
        ),
        entry!(0x00ca_bf30, adjust_and_forward_31(Ptr, u32) -> u32),
        entry!(0x00ca_bf40, adjust_and_forward_32(Ptr, u32) -> u32),
        entry!(0x00ca_fea0, adjust_and_forward_33(Ptr, u32) -> u32),
        entry!(0x00ca_feb0, adjust_and_forward_34(Ptr, u32) -> u32),
        entry!(0x00cb_0f50, hk_string_vsnprintf(Ptr, u32, Ptr, u32) -> i32),
        entry!(0x00cb_0fd0, hkstring_forward_crt_strncmp(Ptr, Ptr, u32) -> i32),
        entry!(0x00cb_10f0, hk_string_atoi(Ptr, i32) -> i32),
        entry!(0x00cb_1130, hk_string_str_str(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_1140, hk_string_str_chr(Ptr, i32) -> Ptr),
        entry!(0x00cb_1150, hk_string_str_rchr(u32, u32) -> u32),
        entry!(0x00cb_1190, hkstring_forward_easy_free(Ptr, u32)),
        entry!(0x00cb_1260, hk_string_mem_cpy(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00cb_1270, hk_string_mem_move(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00cb_1280, hk_string_mem_set(Ptr, i32, u32) -> Ptr),
        entry!(0x00cb_75f0, bhk_sp_collision_object_load_binary(Ptr, Ptr)),
        entry!(0x00cb_7600, bhk_sp_collision_object_link_object(Ptr, Ptr)),
        entry!(0x00cb_7620, bhk_sp_collision_object_save_binary(Ptr, Ptr)),
        entry!(0x00cb_7630, bhk_sp_collision_object_is_equal(Ptr, Ptr) -> u32),
        entry!(
            0x00cb_8470,
            bhk_orient_hinged_body_action_copy_members(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00cb_9910,
            bhk_ragdoll_template_copy_members(Ptr, u32, u32)
        ),
        entry!(0x00cb_9920, bhkragdolltemplate_forward_extra_data_is_equal(Ptr, Ptr) -> u8),
        entry!(
            0x00cb_e210,
            hkp_hinge_constraint_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(0x00cb_f1d0, hk_memory_allocator_buf_free(Ptr, u32, u32)),
        entry!(0x00cb_f260, hk_memory_allocator_can_alloc_single_block(Ptr, u32) -> u32),
        entry!(0x00cc_1960, bhk_extra_data_process_clone(Ptr, u32) -> u32),
        entry!(
            0x00cc_5080,
            bhkprismaticconstraint_forward_cinfo_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00cc_7ce0, hk_fixed_constraint_cinfo_load_binary(Ptr, u32) -> u32),
        entry!(0x00cc_7cf0, hk_fixed_constraint_cinfo_save_binary(Ptr, u32) -> u32),
        entry!(0x00cc_9cd0, bhk_mopp_bv_tree_shape_link_object(Ptr, u32)),
        entry!(0x00cc_9ce0, bhk_mopp_bv_tree_shape_register_streamables(Ptr, u32) -> u32),
        entry!(0x00cc_9cf0, bhk_mopp_bv_tree_shape_is_equal(Ptr, u32) -> u32),
        entry!(0x00cd_2460, hkpphysicscontext_adjust_and_forward(Ptr, u32)),
        entry!(
            0x00cd_8040,
            hkp_sphere_shape_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(
            0x00cd_dcf0,
            hka_skeleton_utils_transform_local_pose_to_model_pose(i32, u32, u32, u32)
        ),
        entry!(
            0x00cd_def0,
            hka_skeleton_utils_transform_model_pose_to_local_pose(i32, u32, u32, u32)
        ),
        entry!(
            0x00cd_e940,
            hkaskeletonutils_forward_array_insert(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00ce_18d0,
            hkaragdollinstance_forward_pose_from_rigid_bodies(Ptr, Ptr)
        ),
        entry!(
            0x00ce_2f30,
            hkaskeletonmapper_forward_place_pose(Ptr, Ptr, Ptr, i32, Ptr)
        ),
        entry!(
            0x00cf_87a0,
            hkpsimulation_forward_invalidate_tim_in_agent(u32, u32, u32, u32)
        ),
        entry!(0x00cf_a400, hkpsimulation_forward(Ptr, u32, i32, u32, u32)),
        entry!(0x00d0_43b0, hkjobqueue_forward_semaphore_acquire(Ptr) -> u32),
        entry!(0x00d0_43c0, forward_semaphore_release(Ptr, u32) -> u32),
        entry!(0x00d0_4420, hk_job_queue_unlock_queue(Ptr, u32)),
        entry!(
            0x00d0_f2e0,
            hkpcontinuoussimulation_forward_base_simulation_callback_function(u32, u32, u32, u32)
        ),
        entry!(
            0x00d1_0710,
            hkpcontinuoussimulation_forward_array_insert_at(u32, u32, u32, u32)
        ),
        entry!(0x00d1_f1c0, jmp_forward(Ptr) -> u32),
        entry!(
            0x00d1_fee0,
            hkp_triangle_shape_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(0x00d2_1cc0, call_slot_30(u32, u32, u32) -> u32),
        entry!(
            0x00d2_7f50,
            hkpworldconstraintutil_forward_array_insert(Ptr, u32, Ptr)
        ),
        entry!(
            0x00d2_a600,
            hkp_multi_sphere_shape_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(0x00d2_b3d0, hk_default_error_enable_all(Ptr)),
        entry!(0x00d2_c020, hk_thread_memory_buf_free(Ptr, u32, u32)),
        entry!(0x00d2_c7d0, call_slot_0(Ptr) -> u32),
        entry!(0x00d2_caa0, hk_mem_util_mem_cpy(Ptr, Ptr, u32) -> u32),
        entry!(0x00d2_cab0, hk_mem_util_mem_set(Ptr, i32, u32) -> u32),
        entry!(
            0x00d2_dd30,
            hkp_bv_tree_stream_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d2_dd50,
            hkp_bv_tree_stream_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d2_dd70,
            hkp_bv_tree_stream_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d2_ddd0,
            hkp_bv_tree_stream_agent_invalidate_tim(Ptr, u32)
        ),
        entry!(
            0x00d2_ed70,
            hkp_symmetric_agent_linear_cast_shape_collection_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ),
        entry!(
            0x00d2_f3d0,
            hkp_symmetric_agent_linear_cast_mopp_agent_update_shape_collection_filter(
                u32, u32, u32, u32, u32
            )
        ),
        entry!(0x00d3_2bd0, hkpconvexlistagent3_forward_predicate_cleanup(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_4d60, hkpcollectioncollectionagent3_forward(u32, u32, u32) -> u32),
        entry!(0x00d3_4d80, hkpcollectioncollectionagent3_forward_2(u32, u32, f32, f32, u32) -> u32),
        entry!(0x00d3_6850, hkp_list_agent_invalidate_tim(Ptr, u32)),
        entry!(0x00d3_6870, hkp_list_agent_warp_time(Ptr, f32, f32, u32)),
        entry!(
            0x00d3_6930,
            hkplistagent_forward_linear_cast_body(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_6940,
            hkp_list_agent_get_closest_points(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_6b00,
            hkp_list_agent_get_penetrations(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00d4_18b0, hkppredgskagent3_forward(u32, u32, u32, u32) -> u32),
        entry!(
            0x00d4_2710,
            hkp_phantom_agent_get_penetrations(u32, u32, u32, u32, u32)
        ),
        entry!(0x00d4_2730, hkpphantomagent_call_slot_4(u32, u32, u32, Ptr) -> u32),
        entry!(0x00d4_79e0, hk_type_info_registry_get_type_info(Ptr, u32) -> u32),
        entry!(0x00d4_7a80, hk_dynamic_class_name_registry_get_class_by_name(Ptr, u32) -> u32),
        entry!(0x00d4_b380, forward_38(Ptr) -> u32),
        entry!(
            0x00d4_de30,
            hkpbreakableconstraintdata_forward_build_atoms(u32, u32)
        ),
        entry!(
            0x00d4_e560,
            hkp_wheel_constraint_data_get_constraint_info(Ptr, u32)
        ),
        entry!(
            0x00d4_f070,
            hkp_stiff_spring_constraint_data_get_constraint_info(Ptr, u32)
        ),
        entry!(0x00d4_f880, prismatic_get_constraint_info(Ptr, u32)),
        entry!(
            0x00d5_2f10,
            hkp_hinge_limits_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(
            0x00d5_4210,
            hkp_ball_and_socket_constraint_data_get_constraint_info(Ptr, u32)
        ),
        entry!(0x00d5_4f80, plane_shape_calc_content_statistics(Ptr, u32, u32) -> u32),
        entry!(
            0x00d5_71c0,
            hkp_cylinder_shape_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(0x00d5_a6a0, hk_geometry_utility_create_vertices_from_plane_equations(u32, u32) -> u32),
        entry!(
            0x00d5_eda0,
            hksolverallocator_forward_array_insert_at(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00d5_f950,
            hk_free_list_allocator_print_statistics(Ptr, u32)
        ),
        entry!(0x00d5_fc30, hk_free_list_allocator_release_unused_pages_to_system_memory(Ptr) -> u32),
        entry!(
            0x00d6_2630,
            hkstringbuf_forward_array_splice(Ptr, u32, i32, Ptr, i32)
        ),
        entry!(0x00d6_5fb0, adjust_and_forward_world_added(Ptr, Ptr)),
        entry!(0x00d7_3380, forward_decompose_4x4_col_transform(u32, u32)),
        entry!(0x00d8_4760, point_to_plane_get_constraint_info(Ptr, u32)),
        entry!(0x00d8_7a70, hk_thread_dtor(Ptr)),
        entry!(0x00d9_f6b0, call_slot_0_2(u32) -> u32),
        entry!(0x00da_4900, forward_visit_all_agents(u32, u32)),
        entry!(0x00da_6dc0, forward_39(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00da_6e10, forward_40(u32, u32, u32) -> u32),
        entry!(0x00da_6e30, forward_41(u32, u32, f32, f32, u32) -> u32),
        entry!(0x00db_da20, hkp_packfile_writer_get_current_version(u32, u32) -> u32),
        entry!(0x00dc_cb10, jmp_forward_to_member(Ptr) -> u32),
        entry!(0x00dc_e8d0, entity_selector_listed_is_entity_ok(Ptr, u32) -> u32),
        entry!(0x00dd_a730, hkdisplayserializeostream_forward_write_array_float32(Ptr, u32) -> u32),
        entry!(0x00dd_f020, hk_stream_statistics_collector_add_known(Ptr)),
        entry!(
            0x00dd_f030,
            hkstreamstatisticscollector_forward_to_member_map_clear(Ptr, u32)
        ),
        entry!(
            0x00dd_f040,
            hkstreamstatisticscollector_forward_to_member_map_clear_2(Ptr)
        ),
        entry!(0x00de_e820, point_to_path_calc_pivot(Ptr, u32, u32)),
        entry!(0x00de_ef40, pulley_get_constraint_info(Ptr, u32)),
        entry!(0x00df_0680, hk_export_impulses_and_rhs(u32, u32, u32, u32)),
        entry!(0x00df_b980, forward_42(Ptr) -> u32),
        entry!(0x00df_bc20, jmp_forward_2(Ptr) -> u32),
        entry!(0x00df_bc70, jmp_forward_to_member_2(Ptr) -> u32),
        entry!(0x00df_bca0, jmp_forward_3(Ptr) -> u32),
        entry!(0x00df_bdd0, call_slot_0_3(u32) -> u32),
        entry!(0x00df_c3a0, jmp_forward_4(Ptr) -> u32),
        entry!(0x00df_c3b0, jmp_forward_5(Ptr) -> u32),
        entry!(0x00df_cdb0, forward_43(Ptr)),
        entry!(0x00df_d7c0, forward_to_member_12(Ptr)),
        entry!(0x00df_db40, forward_to_member_13(Ptr) -> u32),
        entry!(0x00df_dd50, hkx_attribute_group_cleanup_loaded_object(Ptr)),
        entry!(
            0x00df_df90,
            hk_monitor_stream_string_map_string_map_cleanup_loaded_object(Ptr)
        ),
        entry!(
            0x00df_dfa0,
            hk_monitor_stream_color_table_color_pair_cleanup_loaded_object(Ptr)
        ),
        entry!(
            0x00df_dfd0,
            hk_monitor_stream_string_map_cleanup_loaded_object(Ptr)
        ),
        entry!(0x00df_e0c0, hk_geometry_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e4e0, call_slot_0_4(u32) -> u32),
        entry!(0x00df_e590, call_slot_0_5(u32) -> u32),
        entry!(0x00df_e670, call_slot_0_6(u32) -> u32),
        entry!(0x00df_f870, call_slot_0_7(u32) -> u32),
        entry!(0x00e0_17d0, call_slot_0_8(u32) -> u32),
        entry!(0x00e0_1c10, call_slot_0_9(u32) -> u32),
        entry!(0x00e2_df10, hk_memory_resource_handle_set_name(Ptr, u32) -> u32),
        entry!(0x00e2_df20, hk_memory_resource_handle_get_class(Ptr) -> u32),
        entry!(
            0x00e2_df30,
            hk_memory_resource_handle_set_object(Ptr, u32, u32)
        ),
        entry!(0x00e3_6aa0, wheel_collide_callback(Ptr, Ptr, u32, Ptr)),
        entry!(0x00e3_92f0, hkp_vehicle_instance_apply_action(Ptr, u32)),
        entry!(
            0x00e3_b500,
            hkp_rotational_constraint_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(0x00e3_c9c0, forward_calc_content_statistics(Ptr, u32, u32)),
        entry!(0x00e4_63c0, hkp_first_person_gun_quit_gun(Ptr, u32) -> u32),
        entry!(
            0x00e4_ae00,
            forward_splice_elements(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00e4_e3f0, forward_memory_router() -> u32),
        entry!(0x00e5_c650, forward_find_attribute_object(Ptr, u32) -> u32),
        entry!(0x00e5_c670, hkxattributegroup_forward_find_attribute_object_by_name(Ptr, u32) -> u32),
        entry!(0x00e5_c690, hkxattributegroup_forward_find_attribute_object_by_name_2(Ptr, u32) -> u32),
        entry!(0x00e7_52a0, forward_add_to_batch(Ptr, u32) -> u32),
        entry!(0x00e8_0570, forward_shader_interface_initialize(u32) -> u32),
        entry!(0x00e9_8e10, forward_to_member_clear_array(Ptr, u32)),
        entry!(0x00ec_3241, forward_44() -> u32),
        entry!(0x00ec_3acf, mtxinit(u32)),
        entry!(0x00ec_3adf, forward_delete_critical_section_2(u32)),
        entry!(0x00ec_3aef, mtxlock(u32)),
        entry!(0x00ec_3aff, mtxunlock(u32)),
        entry!(0x00ec_3d33, cxx_frame_handler(u32, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00ee_6d44, forward_45(u32) -> i32),
        entry!(0x00ee_6d4a, forward_46(u32, u32, u32) -> u32),
        entry!(0x00ee_6d50, forward_47() -> i32),
        entry!(0x00ee_6d56, forward_48(u32, Ptr, u32, u32) -> i32),
        entry!(0x00ee_6d5c, forward_49(u32, Ptr, u32, u32) -> i32),
        entry!(0x00ee_6d62, forward_50(u32, Ptr, u32) -> i32),
        entry!(0x00ee_6d68, forward_51(Ptr) -> Ptr),
        entry!(0x00ee_6d6e, forward_52(Ptr) -> u32),
        entry!(0x00ee_6d74, forward_53(u16) -> u16),
        entry!(0x00ee_6d7a, forward_54(u32, u32, u32, u32) -> i32),
        entry!(0x00ee_6d86, forward_55(u16, Ptr) -> i32),
        entry!(0x00ee_6d8c, forward_56(Ptr, u32) -> i32),
        entry!(0x00ee_6d92, forward_57(u32, u32) -> i32),
        entry!(0x00ee_6d98, forward_58(u32, Ptr, u32) -> i32),
        entry!(0x00ee_6d9e, forward_59(u32, u32, u32, Ptr, u32) -> i32),
        entry!(0x00ee_6da4, forward_60(u32) -> Ptr),
        entry!(0x00ee_6daa, forward_61(u16) -> u16),
        entry!(0x00ee_6db0, forward_62(u32, Ptr, Ptr) -> u32),
        entry!(0x00ee_6db6, forward_63(u32, Ptr) -> i32),
        entry!(0x00ee_6dbc, forward_64(u32, Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(0x00ee_6dc2, forward_65(Ptr, u32, u32, u32) -> u32),
        entry!(0x00ee_6e04, d3dxmath_forward(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ee_6e10, forward_66(u32, u32, u32, u32) -> u32),
        entry!(0x00ee_6e16, forward_67(u32, u32, u32, u32) -> u32),
        entry!(0x00ee_6e1c, forward_68(u32, u32, u32, u32) -> u32),
        entry!(0x00ee_6e22, forward_69(u32, u32, Ptr) -> i32),
        entry!(0x00ee_6e28, forward_70(u32) -> Ptr),
        entry!(0x00ee_6e34, forward_71(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ee_6e3a, forward_72(u32, Ptr) -> i32),
        entry!(0x00ee_6e4c, forward_73(u32, u32, u32, u32, u32, u32) -> i32),
        entry!(0x00ee_6e52, forward_74(u32, u32, u32, u32, u32, u32, u32) -> i32),
        entry!(0x00ee_7f10, forward_75(u32, u32, u32, Ptr, u32) -> i32),
        entry!(0x00ee_81e0, forward_76(u32, Ptr, u32) -> i32),
        entry!(0x00ee_81e6, forward_77(Ptr) -> i32),
        entry!(0x00ee_81ec, forward_78(Ptr, i32) -> u32),
        entry!(0x00ee_81f2, forward_79(Ptr) -> u32),
        entry!(0x00ee_81f8, forward_80(Ptr, i32) -> u32),
        entry!(0x00ee_8204, forward_81(Ptr, Ptr, u32, u32, u32, u32, Ptr) -> i32),
        entry!(0x00ee_8210, forward_82(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00fb_56c0, forward_ni_main_sdm_construct() -> u32),
        entry!(0x00fb_5860, forward_ni_pixel_format_construct() -> u32),
        entry!(0x00fb_97d0, forward_ni_plane_construct() -> u32),
        entry!(0x00fc_72d0, forward_renderer_sdm_construct() -> u32),
        entry!(0x00fc_791c, forward_83()),
        entry!(0x00fd_9bf0, forward_84()),
    ]
}
