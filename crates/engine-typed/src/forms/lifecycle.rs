//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00401680
pub fn tes_file_get_b_must_endian_convert(e: &mut Engine, file: Ptr) -> u8 {
    const B_MUST_ENDIAN_CONVERT: u32 = 0x299;
    e.mem.u8(file.addr() + B_MUST_ENDIAN_CONVERT)
}

// Typed from 0040ec00
pub fn extra_cell3_d_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 2;
    const EXTRA_CELL_3D_VTABLE: u32 = 0x0101_4204;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_ec80, crate::cell_refs::extra_list::extra_data_new(e, crate::word_as(this), crate::word_as(ARGUMENT_2)); words this, ARGUMENT_2);
    e.mem.set_u32(this.addr(), EXTRA_CELL_3D_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + FIELD_C),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_C),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 004300a0
pub fn initialize(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_f32(this.addr(), 0.0);
    this
}

// Typed from 00438bb0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_D: u32 = 0xd;
    const FIELD_E: u32 = 0xe;
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(this))
    );
    e.mem.set_u8(this.addr() + FIELD_C, 0);
    e.mem.set_u8(this.addr() + FIELD_D, 0);
    e.mem.set_u16(this.addr() + FIELD_E, 0);
    e.mem.set_u32(this.addr() + OFFSET_10, 0);
    this
}

// Typed from 00449c50
pub fn clear_string_on_destruction(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_72dc;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_c480, crate::lockfree::map::clear(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_c1e0,
        crate::lockfree::map::destroy_model_map(e, crate::word_as(this))
    );
}

// Typed from 00449d60
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_732c;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_c480, crate::lockfree::map::clear(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_c3f0,
        crate::lockfree::map::destroy(e, crate::word_as(this))
    );
}

// Typed from 00449ec0
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_737c;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_c480, crate::lockfree::map::clear(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_cae0,
        crate::lockfree::map::destroy_loaded_file_map(e, crate::word_as(this))
    );
}

// Typed from 0044fae0
pub fn initialize_critical_section_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x00fd_f054, &args![this]);
    this
}

// Typed from 0045dfc0
pub fn tesdatahandler_address_of_list_files(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_FILES: u32 = 0x210;
    this.byte_add(LIST_FILES)
}

// Typed from 00460090
pub fn tesdatahandler_address_of_list_music_types(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_MUSIC_TYPES: u32 = 0x1b8;
    this.byte_add(LIST_MUSIC_TYPES)
}

// Typed from 004600b0
pub fn tesdatahandler_address_of_list_media_sets(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_MEDIA_SETS: u32 = 0x1c8;
    this.byte_add(LIST_MEDIA_SETS)
}

// Typed from 004600d0
pub fn tesdatahandler_address_of_list_media_location_controllers(
    _e: &mut Engine,
    this: Ptr,
) -> Ptr {
    const LIST_MEDIA_LOCATION_CONTROLLERS: u32 = 0x1d0;
    this.byte_add(LIST_MEDIA_LOCATION_CONTROLLERS)
}

// Typed from 004600f0
pub fn tesdatahandler_get_b_master_save(e: &mut Engine, this: Ptr) -> u8 {
    const B_MASTER_SAVE: u32 = 0x618;
    e.mem.u8(this.addr() + B_MASTER_SAVE)
}

// Typed from 00460fd0
pub fn tesdatahandler_address_of_list_debris(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_DEBRIS: u32 = 0x170;
    this.byte_add(LIST_DEBRIS)
}

// Typed from 00461010
pub fn tesdatahandler_address_of_list_projectiles(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_PROJECTILES: u32 = 0x140;
    this.byte_add(LIST_PROJECTILES)
}

// Typed from 00461030
pub fn tesdatahandler_address_of_list_radiation(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_RADIATION: u32 = 0x150;
    this.byte_add(LIST_RADIATION)
}

// Typed from 00461050
pub fn tesdatahandler_address_of_list_sleep_deprevation(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_SLEEP_DEPREVATION: u32 = 0x168;
    this.byte_add(LIST_SLEEP_DEPREVATION)
}

// Typed from 00461090
pub fn tesdatahandler_address_of_anim_objects(_e: &mut Engine, this: Ptr) -> Ptr {
    const ANIM_OBJECTS: u32 = 0x1a0;
    this.byte_add(ANIM_OBJECTS)
}

// Typed from 004610b0
pub fn tesdatahandler_address_of_list_combat_styles(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_COMBAT_STYLES: u32 = 0x120;
    this.byte_add(LIST_COMBAT_STYLES)
}

// Typed from 00461170
pub fn tesdatahandler_address_of_list_acoustic_spaces(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_ACOUSTIC_SPACES: u32 = 0xd8;
    this.byte_add(LIST_ACOUSTIC_SPACES)
}

// Typed from 004611b0
pub fn tesdatahandler_address_of_list_voice_types(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_VOICE_TYPES: u32 = 0xf0;
    this.byte_add(LIST_VOICE_TYPES)
}

// Typed from 004611d0
pub fn tesdatahandler_address_of_list_impact_data(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_IMPACT_DATA: u32 = 0xf8;
    this.byte_add(LIST_IMPACT_DATA)
}

// Typed from 004611f0
pub fn tesdatahandler_address_of_list_notes(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_NOTES: u32 = 0x188;
    this.byte_add(LIST_NOTES)
}

// Typed from 00461210
pub fn tesdatahandler_address_of_list_menu_icons(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_MENU_ICONS: u32 = 0x198;
    this.byte_add(LIST_MENU_ICONS)
}

// Typed from 00461230
pub fn tesdatahandler_address_of_list_list_forms(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_LIST_FORMS: u32 = 0x190;
    this.byte_add(LIST_LIST_FORMS)
}

// Typed from 00461250
pub fn tesdatahandler_address_of_list_messages(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_MESSAGES: u32 = 0x1a8;
    this.byte_add(LIST_MESSAGES)
}

// Typed from 00461270
pub fn tesdatahandler_address_of_list_lighting_templates(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_LIGHTING_TEMPLATES: u32 = 0x1b0;
    this.byte_add(LIST_LIGHTING_TEMPLATES)
}

// Typed from 00461290
pub fn tesdatahandler_address_of_list_load_screen_types(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_LOAD_SCREEN_TYPES: u32 = 0x1c0;
    this.byte_add(LIST_LOAD_SCREEN_TYPES)
}

// Typed from 00461780
pub fn tesdatahandler_query_topic_list_function(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    const LIST_TOPICS: u32 = 0x108;
    e.call(
        0x0061_a380,
        &args![argument, this.byte_add(LIST_TOPICS), 1u32],
    )
    .u32()
}

// Typed from 004617b0
pub fn tesdatahandler_query_topic_info_list_function(
    e: &mut Engine,
    this: Ptr,
    argument: u32,
) -> u32 {
    const LIST_TOPIC_INFOS: u32 = 0x110;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_f360, crate::forms::unplaced_a_006::list_insert_ordered(e, crate::word_as(argument), crate::word_as(this.byte_add(LIST_TOPIC_INFOS))); registers argument, this.byte_add(LIST_TOPIC_INFOS))
    .u32()
}

// Typed from 00461960
pub fn tesdatahandler_query_cell_array_count(e: &mut Engine, this: Ptr) -> u32 {
    const ARRAY_INTERIOR_CELLS: u32 = 0x1dc;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0099_38b0, crate::dispatch::scene::esize(e, crate::word_as(this.byte_add(ARRAY_INTERIOR_CELLS))); registers this.byte_add(ARRAY_INTERIOR_CELLS))
        .u32()
}

// Typed from 00462230
pub fn tesdatahandler_invoke_swap_word(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(
            e,
            crate::word_as(this.addr() + OFFSET_4),
            0u32
        )
    );
}

// Typed from 00464f40
pub fn tesdatahandler_invoke_step_470110(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0110,
        crate::scene::containers::form_large_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 00464ff0
pub fn tesdatahandler_query_smart_pointer_set(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fd70,
        crate::extra_data::arrays::navmesh_ptr_set(e, crate::word_as(this), crate::word_as(value))
    );
    this
}

// Typed from 004694e0
pub fn tesdatahandler_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f800,
        crate::extra_data::arrays::navmesh_array_new(e, crate::word_as(this))
    );
    this
}

// Typed from 0046e880
pub fn tesdatahandler_set_b_checking_models(e: &mut Engine, this: Ptr, value: u8) {
    const B_CHECKING_MODELS: u32 = 0x61f;
    e.mem.set_u8(this.addr() + B_CHECKING_MODELS, value);
}

// Typed from 00470b90
pub fn tesfile_address_of_list_masters_data(_e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_MASTERS_DATA: u32 = 0x3f4;
    this.byte_add(LIST_MASTERS_DATA)
}

// Typed from 00471820
pub fn tes_file_set_b_has_groups(e: &mut Engine, this: Ptr, has_groups: u8) {
    const B_HAS_GROUPS: u32 = 0x298;
    e.mem.set_u8(this.addr() + B_HAS_GROUPS, has_groups);
}

// Typed from 004720d0
pub fn tesfile_clear_m_currentchunk_id(e: &mut Engine, this: Ptr) {
    const M_CURRENTCHUNK_ID: u32 = 0x258;
    const M_ACTUAL_CHUNK_SIZE: u32 = 0x25c;
    e.mem.set_u32(this.addr() + M_CURRENTCHUNK_ID, 0);
    e.mem.set_u32(this.addr() + M_ACTUAL_CHUNK_SIZE, 0);
}

// Typed from 004732f0
pub fn tesfile_address_of_m_grouplist(_e: &mut Engine, this: Ptr) -> Ptr {
    const M_GROUPLIST: u32 = 0x290;
    this.byte_add(M_GROUPLIST)
}

// Typed from 00473640
pub fn tesfile_get_b_has_groups(e: &mut Engine, this: Ptr) -> u8 {
    const B_HAS_GROUPS: u32 = 0x298;
    e.mem.u8(this.addr() + B_HAS_GROUPS)
}

// Typed from 00474460
pub fn tesfile_query_memory_manager_get(
    e: &mut Engine,
    _unused_opaque: u32,
    items: u32,
    size: u32,
) -> u32 {
    let manager = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    e.call(0x00aa_3e40, &args![manager, items.wrapping_mul(size)])
        .u32()
}

// Typed from 00474480
pub fn tesfile_invoke_memory_manager_get(e: &mut Engine, _unused_opaque: u32, block: u32) {
    let manager = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    e.call(0x00aa_4060, &args![manager, block]);
}

// Typed from 00474630
pub fn tesfile_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_POINTER_MAP_BASE: u32 = 0x0101_a364;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_POINTER_MAP_BASE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00474730
pub fn tesfile_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE_MAP_BASE: u32 = 0x0101_a384;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_MAP_BASE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00474760
pub fn tesfile_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE_KEY_ARRAY_BASE: u32 = 0x0101_a3a4;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE_KEY_ARRAY_BASE);
    let elements = e.mem.u32(this.addr() + M_P_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(elements))
    );
}

// Typed from 004748f0
pub fn bgs_ammo_form_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_a3b8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_6060,
        crate::ai::actor_package::null_instance_data(e, crate::word_as(this))
    );
    this
}

// Typed from 00474d10
pub fn base_form_component_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BIPED_MODEL_LIST_VTABLE: u32 = 0x0101_a4c4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BIPED_MODEL_LIST_VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_6060,
        crate::ai::actor_package::null_instance_data(e, crate::word_as(this))
    );
    this
}

// Typed from 00474d40
pub fn base_form_component_destruct(e: &mut Engine, this: Ptr) {
    const BIPED_MODEL_LIST_VTABLE: u32 = 0x0101_a4c4;
    e.mem.set_u32(this.addr(), BIPED_MODEL_LIST_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 004750b0
pub fn bgs_clip_rounds_form_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_a644;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5100,
        crate::forms::bgs_clip_rounds_form::initialize_data_component(e, crate::word_as(this))
    );
    this
}

// Typed from 004750e0
pub fn bgs_clip_rounds_form_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_a644;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 004751d0
pub fn bgsdestructibleobjectform_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const C_NUM_STAGES: u32 = 4;
    const C_FLAGS: u32 = 5;
    const P_STAGES_ARRAY: u32 = 8;
    const I_REPLACEMENT_MODEL_REF_COUNT: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u8(this.addr() + C_NUM_STAGES, 0);
    e.mem.set_u8(this.addr() + C_FLAGS, 0);
    e.mem.set_u32(this.addr() + P_STAGES_ARRAY, 0);
    e.mem
        .set_i32(this.addr() + I_REPLACEMENT_MODEL_REF_COUNT, 0);
    let preloaded = this.addr() + OFFSET_10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(e, crate::word_as(preloaded), 0u32)
    );
    this
}

// Typed from 00475350
pub fn bgs_destructible_object_form_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_a6a0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_6060,
        crate::ai::actor_package::null_instance_data(e, crate::word_as(this))
    );
    this
}

// Typed from 00475380
pub fn bgs_destructible_object_form_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_a6a0;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_8690,
        crate::forms::operations::bgsdestructibleobjectform_destruct(e, crate::word_as(this))
    );
}

// Typed from 004781b0
pub fn bgsdestructibleobjectform_initialize_field_4(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_5: u32 = 5;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u8(this.addr() + OFFSET_4, 0);
    e.mem.set_u8(this.addr() + OFFSET_5, 0);
    this
}

// Typed from 00478f70
pub fn bgsdestructibleobjectform_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const C_HEALTH_PERCENTAGE: u32 = 1;
    const C_FLAGS: u32 = 2;
    const I_SELF_DAMAGE_PER_SECOND: u32 = 4;
    const P_EXPLOSION: u32 = 8;
    const P_DEBRIS: u32 = 0xc;
    const I_DEBRIS_COUNT: u32 = 0x10;
    const P_REPLACEMENT_MODEL: u32 = 0x14;
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u8(this.addr() + C_HEALTH_PERCENTAGE, 0);
    e.mem.set_u8(this.addr() + C_FLAGS, 0);
    e.mem.set_u32(this.addr() + I_SELF_DAMAGE_PER_SECOND, 0);
    e.mem.set_u32(this.addr() + P_EXPLOSION, 0);
    e.mem.set_u32(this.addr() + P_DEBRIS, 0);
    e.mem.set_u32(this.addr() + I_DEBRIS_COUNT, 0);
    e.mem.set_u32(this.addr() + P_REPLACEMENT_MODEL, 0);
    this
}

// Typed from 00479110
pub fn bgsdestructibleobjectform_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_a8e8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00479140
pub fn bgsdestructibleobjectform_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_a8e8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 004792c0
pub fn bgsdestructibleobjectform_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_a91c;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00479320
pub fn bgs_equip_type_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_aa14;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_6060,
        crate::ai::actor_package::null_instance_data(e, crate::word_as(this))
    );
    this
}

// Typed from 00479790
pub fn bgs_idle_collection_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_aa98;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_97e0,
        crate::forms::bgs_idle_collection::initialize_data_component(e, crate::word_as(this))
    );
    this
}

// Typed from 004797c0
pub fn bgs_idle_collection_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_aa98;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9810,
        crate::forms::bgs_idle_collection::clear_data_component(e, crate::word_as(this))
    );
}

// Typed from 0047a130
pub fn bgs_message_icon_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_ab58;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(this.byte_add(OFFSET_4)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a200,
        crate::forms::inventory_updates::bgs_message_icon_initialize_data_component(
            e,
            crate::word_as(this)
        )
    );
    this
}

// Typed from 0047a1a0
pub fn bgs_message_icon_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_ab58;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a220,
        crate::forms::inventory_updates::bgs_message_icon_clear_data_component(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(
            e,
            crate::word_as(this.byte_add(OFFSET_4))
        )
    );
}

// Typed from 0047a290
pub fn bgsmessageicon_load_texture_chunk(e: &mut Engine, icon: Ptr, file: Ptr) {
    let texture = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(icon))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e3d0,
        crate::forms::record_loaders::load_texture(
            e,
            crate::word_as(texture),
            crate::word_as(file)
        )
    );
}

// Typed from 0047b4f0
pub fn bgs_pickup_putdown_sounds_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_abd8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b540,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_initialize_data_component(
            e,
            crate::word_as(this)
        )
    );
    this
}

// Typed from 0047b520
pub fn bgs_pickup_putdown_sounds_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_abd8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 0047b540
pub fn bgs_pickup_putdown_sounds_initialize_data_component(e: &mut Engine, this: Ptr) {
    const P_PICKUP_SOUND: u32 = 4;
    const P_PUTDOWN_SOUND: u32 = 8;
    e.mem.set_u32(this.addr() + P_PICKUP_SOUND, 0);
    e.mem.set_u32(this.addr() + P_PUTDOWN_SOUND, 0);
}

// Typed from 0047b850
pub fn bgs_repair_item_list_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_ade8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_6060,
        crate::ai::actor_package::null_instance_data(e, crate::word_as(this))
    );
    this
}

// Typed from 0047b880
pub fn bgs_repair_item_list_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_ade8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 0047bd40
pub fn bgs_touch_spell_form_initialize_field_4(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const VALUE: u16 = 0xff;
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u16(this.addr() + OFFSET_8, VALUE);
}

// Typed from 00481610
pub fn tes_container_tes_container(e: &mut Engine, this: Ptr) -> Ptr {
    const TES_CONTAINER_VTABLE: u32 = 0x0101_c130;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), TES_CONTAINER_VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + OFFSET_4))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    this
}

// Typed from 004818b0
pub fn tescontainer_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const P_OBJ: u32 = 4;
    const P_ITEM_EXTRA: u32 = 8;
    e.mem.set_i32(this.addr(), 1);
    e.mem.set_u32(this.addr() + P_OBJ, 0);
    e.mem.set_u32(this.addr() + P_ITEM_EXTRA, 0);
    this
}

// Typed from 00482c80
pub fn tes_description_initialize_data_component(e: &mut Engine, this: Ptr) {
    const DESCRIPTION_TEXT: u32 = 0x011c_5498;
    const DESCRIPTION_OWNER: u32 = 0x011c_5490;
    const DESCRIPTION_OFFSET: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(DESCRIPTION_TEXT),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(DESCRIPTION_OWNER, 0);
    e.mem
        .set_u32(this.addr().wrapping_add(DESCRIPTION_OFFSET), 0);
}

// Typed from 004830d0
pub fn tes_enchantable_form_initialize_data_component(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 4;
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u16(this.addr() + OFFSET_8, 0);
    e.mem.set_u32(this.addr() + FIELD_C, VALUE);
}

// Typed from 00489100
pub fn tessoundfile_set_sound_file(e: &mut Engine, this: Ptr, text: Ptr) {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr() + OFFSET_4),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00489860
pub fn tesmodel_construct(
    e: &mut Engine,
    this: Ptr,
    first: u8,
    second: u8,
    third: u8,
    fourth: u8,
    word: u32,
) -> Ptr {
    const OFFSET_1: u32 = 1;
    const OFFSET_2: u32 = 2;
    const OFFSET_3: u32 = 3;
    const OFFSET_4: u32 = 4;
    e.mem.set_u8(this.addr(), first);
    e.mem.set_u8(this.addr() + OFFSET_1, second);
    e.mem.set_u8(this.addr() + OFFSET_2, third);
    e.mem.set_u8(this.addr() + OFFSET_3, fourth);
    e.mem.set_u32(this.addr() + OFFSET_4, word);
    this
}

// Typed from 0048af10
pub fn tesmodeltextureswap_initialize_field_4(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const RECORD: u32 = 0xffff_ffff;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, RECORD);
    e.mem.set_u8(this.addr() + OFFSET_8, 0);
    this
}

// Typed from 0048af40
pub fn tesmodeltextureswap_initialize(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_ba60,
        crate::cell_refs::methods::modelloader_invoke_fixed_string_refcount(
            e,
            crate::word_as(source)
        )
    );
    let value = e.mem.u32(source.addr());
    e.mem.set_u32(this.addr(), value);
    this
}

// Typed from 0048b500
pub fn tesmodeltextureswap_clear(e: &mut Engine, _this: Ptr, item: Ptr) {
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(item.addr() + OFFSET_8, 0);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(item))
    );
}

// Typed from 0048b590
pub fn tes_produce_form_initialize_data_component(e: &mut Engine, this: Ptr) {
    const P_FORM_INGREDIENT: u32 = 4;
    const PRODUCE_CHANCE: u32 = 8;
    const ARGUMENT_3: u32 = 4;
    e.mem.set_u32(this.addr() + P_FORM_INGREDIENT, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr() + PRODUCE_CHANCE),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 004a46d0
pub fn destruct_6(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_4810,
        crate::forms::file_records::destruct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 004a4840
pub fn query_thread_memory_router(e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(router))
    )
}

// Typed from 004a4930
pub fn ni_pointer_invoke_ni_pointer_assign(e: &mut Engine, this: Ptr, node: u32) {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(node + OFFSET_8),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cee0,
        crate::game_update::tes_settings::free_node(
            e,
            crate::word_as(this.addr() + OFFSET_8),
            crate::word_as(node)
        )
    );
}

// Typed from 004a7c40
pub fn bgs_scene_info_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BGS_SCENE_INFO_VTABLE: u32 = 0x0101_ec68;
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 0x40;
    const P_ASSOCIATED_FORM: u32 = 0x44;
    let base = this.addr();
    e.mem.set_u32(base, BGS_SCENE_INFO_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_7c80,
        crate::forms::lifecycle::scene_info_data_struct_query_memset(
            e,
            crate::word_as(base + OFFSET_4)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + OFFSET_4),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_u32(this.addr() + P_ASSOCIATED_FORM, 0);
    this
}

// Typed from 004a7c80
pub fn scene_info_data_struct_query_memset(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_3: u32 = 0x40;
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
    this
}

// Typed from 004a8f50
pub fn ni_t_map_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const TEXTURE_MAP_BUCKETS: u32 = 0x25;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_95d0,
        crate::forms::operations::bgssceneinfo_construct(
            e,
            crate::word_as(this.addr() + OFFSET_4),
            crate::word_as(TEXTURE_MAP_BUCKETS)
        )
    );
    this
}

// Typed from 004a9970
pub fn bgssceneinfo_destruct(e: &mut Engine, this: Ptr) {
    const CELL_FLAG_MAP_VTABLE: u32 = 0x0101_ed0c;
    e.mem.set_u32(this.addr(), CELL_FLAG_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004a_99d0,
        crate::scene::string_maps::cell_map_base_destruct(e, crate::word_as(this))
    );
}

// Typed from 004a9d20
pub fn bgssceneinfo_destruct_2(e: &mut Engine, this: Ptr) {
    const TEXTURE_FLAG_MAP_BASE_VTABLE: u32 = 0x0101_ed8c;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), TEXTURE_FLAG_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 004a9d80
pub fn bgssceneinfo_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SCENE_DATA_ARRAY_VTABLE: u32 = 0x0101_edac;
    e.mem.set_u32(this.addr(), SCENE_DATA_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9e00,
        crate::forms::operations::bgssceneinfo_construct_4(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 004a9de0
pub fn bgssceneinfo_destruct_3(e: &mut Engine, this: Ptr) {
    const SCENE_DATA_ARRAY_VTABLE: u32 = 0x0101_edac;
    e.mem.set_u32(this.addr(), SCENE_DATA_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 004aa680
pub fn tex_user_data_destruct(e: &mut Engine, this: Ptr) {
    const USER_LIST: u32 = 8;
    let list = this.byte_add(USER_LIST);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this))
    );
}

// Typed from 004aa830
pub fn tex_user_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const USER_LIST: u32 = 8;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(this), engine_core::Ptr::new(0))
    );
    let list = this.byte_add(USER_LIST);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
    );
    this
}

// Typed from 004aff00
pub fn construct_2(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const VTABLE: u32 = 0x0101_fbd4;
    engine_core::typed_call!(crate::scene::FAMILY, 0x004b_0260, crate::scene::containers::object_array_new(e, crate::word_as(this), crate::word_as(first), crate::word_as(second)); words this, first, second);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 004b0000
pub fn ni_t_map_base_destruct(e: &mut Engine, this: Ptr) -> u32 {
    const MAP_VTABLE: u32 = 0x0101_fbdc;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr().wrapping_add(OFFSET_8));
    // The exe returns the free's EAX: the allocator's (00aa110a).
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table)); registers table
    )
    .u32()
}

// Typed from 004b0100
pub fn ni_t_map_base_destruct_2(e: &mut Engine, this: Ptr) -> u32 {
    const MAP_VTABLE: u32 = 0x0101_fbfc;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr().wrapping_add(OFFSET_8));
    // The exe returns the free's EAX: the allocator's (00aa110a).
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table)); registers table
    )
    .u32()
}

// Typed from 004b07b0
pub fn destruct_7(e: &mut Engine, this: Ptr) {
    const NOTE_RECEIVER_ARRAY_VTABLE: u32 = 0x0101_fc8c;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), NOTE_RECEIVER_ARRAY_VTABLE);
    let elements = e.mem.u32(this.addr() + M_P_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(elements))
    );
}

// Typed from 004b0880
pub fn construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this))
    );
    this
}

// Typed from 004b0fa0
pub fn construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_2: u32 = 2;
    e.mem.set_u16(this.addr(), 0);
    e.mem.set_u16(this.addr().wrapping_add(OFFSET_2), 0);
    this
}

// Typed from 004b1000
pub fn initialize_field_2(e: &mut Engine, this: Ptr, other: u32) -> Ptr {
    const OFFSET_2: u32 = 2;
    let first = e.mem.u16(other);
    e.mem.set_u16(this.addr(), first);
    let second = e.mem.u16(other.wrapping_add(OFFSET_2));
    e.mem.set_u16(this.addr().wrapping_add(OFFSET_2), second);
    this
}

// Typed from 004b5120
pub fn globalfunc_destruct(e: &mut Engine, this: Ptr) -> Ptr {
    const BHK_SERIALIZABLE_VTABLE: u32 = 0x0102_023c;
    const P_INFO: u32 = 0xc;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BHK_SERIALIZABLE_VTABLE);
    e.mem.set_u32(this.addr() + P_INFO, 0);
    this
}

// Typed from 004b9ca0
pub fn ni_t_map_base_vertex_dist_set_value(
    e: &mut Engine,
    _this: Ptr,
    item: Ptr,
    key: u32,
    word_0: u32,
    word_1: u32,
    word_2: u32,
) {
    const M_KEY: u32 = 4;
    const M_VAL_WORD_0: u32 = 8;
    const M_VAL_WORD_1: u32 = 0xc;
    const M_VAL_WORD_2: u32 = 0x10;
    e.mem.set_u32(item.addr() + M_KEY, key);
    e.mem.set_u32(item.addr() + M_VAL_WORD_0, word_0);
    e.mem.set_u32(item.addr() + M_VAL_WORD_1, word_1);
    e.mem.set_u32(item.addr() + M_VAL_WORD_2, word_2);
}

// Typed from 004b9d30
pub fn globalfunc_destruct_2(e: &mut Engine, this: Ptr) {
    const MAP_BASE_VTABLE: u32 = 0x0102_05d4;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 004b9d80
pub fn globalfunc_invoke_allocator_empty_constructor(e: &mut Engine, this: Ptr, item: u32) {
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_de30,
        crate::facegen::unplaced_a_007::allocator_copy_construct(
            e,
            crate::word_as(item.wrapping_add(OFFSET_8)),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_8310,
        crate::pathing::search::free_item(
            e,
            crate::word_as(this.addr().wrapping_add(FIELD_C)),
            crate::word_as(item)
        )
    );
}

// Typed from 004bc480
pub fn set_counter(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const COUNTER: u32 = 0x44;
    const OFFSET_1: u32 = 1;
    let counter = e.mem.u32(this.addr() + COUNTER);
    e.mem
        .set_u32(this.addr() + COUNTER, counter.wrapping_add(OFFSET_1));
}

// Typed from 004bc4a0
pub fn set_flag(e: &mut Engine, this: Ptr, value: u32) {
    const FLAG: u32 = 0x84;
    e.mem
        .set_u8(this.addr() + FLAG, crate::crt::low_byte(value));
}

// Typed from 004d4f10
pub fn inventorychanges_destruct(e: &mut Engine, this: Ptr) {
    const NI_MAP_BASE_VTABLE: u32 = 0x0102_0944;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), NI_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 004d6490
pub fn image_list_load_image_a_update_image_list_load_image_a(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u32 = 0xb4;
    const ARGUMENT_3: u32 = 0x10;
    const ARGUMENT_5: u32 = 0xff00_0000;
    const OFFSET_14: u32 = 0x14;
    let base = this.addr();
    let module = e.mem.u32(base);
    let list = e
        .call(
            0x00fd_f020,
            &args![module, ARGUMENT_2, ARGUMENT_3, 1u32, ARGUMENT_5, 0u32, 0u32],
        )
        .u32();
    e.mem.set_u32(base + OFFSET_14, list);
}

// Typed from 004d7440
pub fn destroy_window_invoke_destroy_window(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const OFFSET_8: u32 = 8;
    let tree = e.mem.u32(this.addr() + FIELD_C);
    e.call(0x00fd_f290, &args![tree]);
    let frame_window = e.mem.u32(this.addr() + OFFSET_8);
    e.call(0x00fd_f290, &args![frame_window]);
}

// Typed from 004d7470
pub fn image_list_destroy_invoke_image_list_destroy(e: &mut Engine, this: Ptr) {
    const OFFSET_14: u32 = 0x14;
    let images = e.mem.u32(this.addr() + OFFSET_14);
    e.call(0x00fd_f01c, &args![images]);
}

// Typed from 004d90d0
pub fn destruct_8(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_1004;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let block = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(block))
    );
}

// Typed from 004d91b0
pub fn destruct_9(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_102c;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.addr() + OFFSET_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(block))
    );
}

// Typed from 004de530
pub fn ini_pref_setting_collection_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const INI_PREF_SETTING_COLLECTION_VTABLE: u32 = 0x0102_2744;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f600,
        crate::cell_refs::operations::modelloader_construct_17(e, crate::word_as(this))
    );
    e.mem
        .set_u32(this.addr(), INI_PREF_SETTING_COLLECTION_VTABLE);
    this
}

// Typed from 004f91b0
pub fn bgs_addon_node_sound_handle_extra_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SOUND_HANDLE_EXTRA_VTABLE: u32 = 0x0102_43d4;
    const FIELD_C: u32 = 0xc;
    let tag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_9230,
        crate::forms::fields::read_sound_handle_extra_tag(e)
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b440,
        crate::nimain::extra_data::construct_with_name(e, this, tag)
    );
    e.mem.set_u32(this.addr(), SOUND_HANDLE_EXTRA_VTABLE);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(this.addr() + FIELD_C))
    );
    this
}

// Typed from 004f9220
pub fn bgs_addon_node_sound_handle_extra_get_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    const SOUND_HANDLE_EXTRA_RTTI: u32 = 0x011c_806c;
    Ptr::<()>::new(SOUND_HANDLE_EXTRA_RTTI)
}

// Typed from 004f9270
pub fn bgs_addon_node_sound_handle_extra_destruct(e: &mut Engine, this: Ptr) {
    const SOUND_HANDLE_EXTRA_VTABLE: u32 = 0x0102_43d4;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), SOUND_HANDLE_EXTRA_VTABLE);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_88f0,
        crate::bs_audio::handle::stop(e, crate::word_as(this.addr() + FIELD_C))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + FIELD_C))
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, this)
    );
}

// Typed from 004f9570
pub fn bgs_constructible_object_initialize_data(e: &mut Engine, this: Ptr) {
    const FIELD_AC: u32 = 0xac;
    const FIELD_B0: u32 = 0xb0;
    e.mem.set_u32(this.addr() + FIELD_AC, 0);
    e.mem.set_u32(this.addr() + FIELD_B0, 0);
}

// Typed from 004f9cd0
pub fn create_form_of_type_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0102_4834;
    const VTABLE_2: u32 = 0x0102_4818;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT_2: u32 = 0x52;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_9d90,
        crate::forms::lifecycle::bgs_preloadable_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_1C))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    this
}

// Typed from 004f9d90
pub fn bgs_preloadable_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_4970;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 004fa5e0
pub fn construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    const VALUE: u8 = 0xa;
    const OFFSET_1: u32 = 1;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u8(this.addr(), VALUE);
    e.mem.set_u8(this.addr() + OFFSET_1, 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8fd0,
        crate::forms::component_parts::counted_words_construct(
            e,
            crate::word_as(this.addr() + OFFSET_8)
        )
    );
    this
}

// Typed from 004fba00
pub fn create_form_of_type_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const OFFSET_14: u32 = 0x14;
    const VTABLE: u32 = 0x0102_4e84;
    const VTABLE_2: u32 = 0x0102_4e70;
    const VTABLE_3: u32 = 0x0102_4cec;
    const OFFSET_44: u32 = 0x44;
    const VTABLE_4: u32 = 0x0102_4cc8;
    const OFFSET_70: u32 = 0x70;
    const ARGUMENT_2: u32 = 0x22;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + FIELD_C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_b140,
        crate::forms::lifecycle::create_form_of_type_construct_23(
            e,
            crate::word_as(base + OFFSET_14)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FIELD_C, VTABLE_2);
    e.mem.set_u32(base + OFFSET_14, VTABLE_3);
    e.mem.set_u32(base + OFFSET_44, VTABLE_4);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4490,
        crate::save::load_form_buffer::construct_form_info(e, crate::word_as(base + OFFSET_70))
    );
    e.call(0x004f_15a0, &args![base + OFFSET_14, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_bb50,
        crate::forms::fields::write_u32_at_58(e, crate::word_as(base + OFFSET_14))
    );
    this
}

// Typed from 004fbac0
pub fn bgs_movable_static_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_4e84;
    const FIELD_C: u32 = 0xc;
    const VTABLE_2: u32 = 0x0102_4e70;
    const OFFSET_14: u32 = 0x14;
    const VTABLE_3: u32 = 0x0102_4cec;
    const OFFSET_44: u32 = 0x44;
    const VTABLE_4: u32 = 0x0102_4cc8;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FIELD_C, VTABLE_2);
    e.mem.set_u32(base + OFFSET_14, VTABLE_3);
    e.mem.set_u32(base + OFFSET_44, VTABLE_4);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_b200,
        crate::forms::component_queries::destruct_3(e, crate::word_as(base + OFFSET_14))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(base + FIELD_C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(this))
    );
}

// Typed from 004fc060
pub fn movable_static_data_set(e: &mut Engine, this: Ptr, source: Ptr) {
    let byte = e.mem.u8(source.addr());
    e.mem.set_u8(this.addr(), byte);
}

// Typed from 004fc1b0
pub fn bgsplaceablewater_bgsplaceablewater(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0102_4f4c;
    const VTABLE_2: u32 = 0x0102_4f28;
    const OFFSET_48: u32 = 0x48;
    const ARGUMENT_2: u32 = 0x23;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + OFFSET_30))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_19f0,
        crate::forms::unplaced_a_001::stage_data_construct(e, Ptr::new(base + OFFSET_48))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_c2e0,
        crate::forms::operations::bgsplaceablewater_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 004fc270
pub fn bgsplaceablewater_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_4f4c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_4f28;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 004fc790
pub fn bgsplaceablewater_clear_field_4(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    e.mem.set_u16(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    this
}

// Typed from 004fcc00
pub fn bgs_projectile_data_query_data_defaults(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_cc20,
        crate::forms::record_streams::initialize(e, crate::word_as(this))
    );
    this
}

// Typed from 004fe260
pub fn create_form_of_type_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0102_535c;
    const VTABLE_2: u32 = 0x0102_5334;
    const ARGUMENT_2: u32 = 0x21;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + OFFSET_30))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    this
}

// Typed from 004fe520
pub fn tes_form_start_form(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x4c44_4f4d;
    const ARGUMENT_3: u32 = 0x5444_4f4d;
    const ARGUMENT_4: u32 = 0x5344_4f4d;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(this.addr() + OFFSET_30),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 004fe640
pub fn create_form_of_type_construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_5594;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_557c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_5558;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_5544;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_5530;
    const OFFSET_70: u32 = 0x70;
    const VTABLE_6: u32 = 0x0102_5520;
    const ARGUMENT_2: u32 = 0x16;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_04f0,
        crate::forms::lifecycle::create_form_of_type_construct_16(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_70, VTABLE_6);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_e7a0,
        crate::forms::lifecycle::construct_6(e, crate::word_as(this))
    );
    this
}

// Typed from 004fe710
pub fn destruct_10(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_5594;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_557c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_5558;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_5544;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_5530;
    const OFFSET_70: u32 = 0x70;
    const VTABLE_6: u32 = 0x0102_5520;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_70, VTABLE_6);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0640,
        crate::forms::lifecycle::tes_object_acti_destruct(e, crate::word_as(this))
    );
}

// Typed from 004fe7a0
pub fn construct_6(e: &mut Engine, this: Ptr) {
    const OFFSET_94: u32 = 0x94;
    e.mem.set_u32(this.addr() + OFFSET_94, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0710,
        crate::forms::lifecycle::update_field_74(e, crate::word_as(this))
    );
}

// Typed from 004fedc0
pub fn bgstalkingactivator_query_form_call_4011_d0(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_11d0, crate::dispatch::form_words::flag_20000(e, crate::word_as(this)); registers this).u32()
}

// Typed from 004ffaa0
pub fn create_form_of_type_construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_90: u32 = 0x90;
    const VTABLE: u32 = 0x0102_5914;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_58fc;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_58d8;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_58c4;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_58b0;
    const OFFSET_70: u32 = 0x70;
    const VTABLE_6: u32 = 0x0102_58a0;
    const VTABLE_7: u32 = 0x0102_5888;
    const OFFSET_98: u32 = 0x98;
    const ARGUMENT_2: u32 = 0x17;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_04f0,
        crate::forms::lifecycle::create_form_of_type_construct_16(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + OFFSET_90))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_70, VTABLE_6);
    e.mem.set_u32(base + OFFSET_90, VTABLE_7);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + OFFSET_98))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_fc50,
        crate::forms::lifecycle::construct_7(e, crate::word_as(this))
    );
    this
}

// Typed from 004ffc50
pub fn construct_7(e: &mut Engine, this: Ptr) {
    const FIELD_A0: u32 = 0xa0;
    const FIELD_A4: u32 = 0xa4;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0710,
        crate::forms::lifecycle::update_field_74(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + FIELD_A0, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr() + FIELD_A4),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 004ffc90
pub fn pre_subclass_window_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_1050,
        crate::forms::terminal::clear_items(e, crate::word_as(this))
    );
}

// Typed from 00500910
pub fn script_referenced_object_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    this
}

// Typed from 005010f0
pub fn terminal_menu_item_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_64: u32 = 0x64;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_8: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(base + OFFSET_64))
    );
    e.call(0x005a_a1a0, &args![base + OFFSET_10]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + OFFSET_8))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base))
    );
}

// Typed from 00501c10
pub fn query(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8470,
        crate::extra_data::object_templates::bs_string_t_set(
            e,
            crate::word_as(this),
            crate::word_as(text)
        )
    );
    this
}

// Typed from 00501cd0
pub fn construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const RECORD: u32 = 0xffff_ffff;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + OFFSET_4, 0);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + OFFSET_10, RECORD);
    e.mem.set_u32(base + OFFSET_14, 0);
    e.mem.set_u32(base + OFFSET_8, 0);
    this
}

// Typed from 005026b0
pub fn tesammo_tesammo(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_78: u32 = 0x78;
    const OFFSET_80: u32 = 0x80;
    const OFFSET_88: u32 = 0x88;
    const OFFSET_90: u32 = 0x90;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_D4: u32 = 0xd4;
    const ARGUMENT_2: u32 = 0x29;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + OFFSET_68))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + OFFSET_78))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_50b0,
        crate::forms::lifecycle::bgs_clip_rounds_form_construct(
            e,
            crate::word_as(base + OFFSET_80)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + OFFSET_88)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(base + OFFSET_90)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + FIELD_9C)
        )
    );
    super::ammunition::install_vtables(e, this);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + FIELD_C4))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + FIELD_CC))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_D4))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_29f0,
        crate::forms::lifecycle::tesammo_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 005029f0
pub fn tesammo_construct(e: &mut Engine, this: Ptr) {
    const FIELD_A8: u32 = 0xa8;
    const ARGUMENT_3: u32 = 8;
    const FIELD_B0: u32 = 0xb0;
    const ARGUMENT_3_2: u32 = 0x14;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_CC: u32 = 0xcc;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + FIELD_A8),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + FIELD_B0),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(base + FIELD_C4),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(base + FIELD_CC),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00503a40
pub fn tesammo_invoke_field_78(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_78: u32 = 0x78;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(value))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea80,
        crate::forms::component_parts::weight_form_load_game(
            e,
            crate::word_as(this.addr() + OFFSET_78),
            crate::word_as(value)
        )
    );
}

// Typed from 00503bd0
pub fn create_form_of_type_construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_78: u32 = 0x78;
    const OFFSET_80: u32 = 0x80;
    const OFFSET_88: u32 = 0x88;
    const VTABLE: u32 = 0x0102_63dc;
    const VTABLE_2: u32 = 0x0102_63c4;
    const VTABLE_3: u32 = 0x0102_63a0;
    const VTABLE_4: u32 = 0x0102_6380;
    const VTABLE_5: u32 = 0x0102_636c;
    const VTABLE_6: u32 = 0x0102_634c;
    const VTABLE_7: u32 = 0x0102_6338;
    const VTABLE_8: u32 = 0x0102_6324;
    const OFFSET_94: u32 = 0x94;
    const ARGUMENT_2: u32 = 0x6c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + OFFSET_68))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + OFFSET_78))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + OFFSET_80)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(base + OFFSET_88)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_78, VTABLE_6);
    e.mem.set_u32(base + OFFSET_80, VTABLE_7);
    e.mem.set_u32(base + OFFSET_88, VTABLE_8);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + OFFSET_94))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0050_3e70,
        crate::dispatch::forward::forward_to_member_set_string(e, crate::word_as(this))
    );
    this
}

// Typed from 00504420
pub fn tescasinochips_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const OFFSET_78: u32 = 0x78;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c50,
        crate::forms::tesform::load_game(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea10,
        crate::forms::methods::tes_value_form_load_game(
            e,
            crate::word_as(this.addr() + OFFSET_78),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 00504450
pub fn tescasinochips_invoke_form(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_78: u32 = 0x78;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(value))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea40,
        crate::forms::component_parts::weight_form_save_game(
            e,
            crate::word_as(this.addr() + OFFSET_78),
            crate::word_as(value)
        )
    );
}

// Typed from 00504480
pub fn tescasinochips_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0102_6574;
    const VTABLE_2: u32 = 0x0102_6560;
    const OFFSET_24: u32 = 0x24;
    const ARGUMENT_2: u32 = 0x20;
    const ARGUMENT_3: u32 = 0xa;
    const ARGUMENT_4: u32 = 0x0048_a3d0;
    const ARGUMENT_5: u32 = 0x0048_a490;
    const OFFSET_164: u32 = 0x164;
    const ARGUMENT_2_2: u32 = 0xc;
    const ARGUMENT_3_2: u32 = 0xb;
    const ARGUMENT_4_2: u32 = 0x0048_e270;
    const ARGUMENT_5_2: u32 = 0x0048_e2e0;
    const ARGUMENT_2_3: u32 = 0x6d;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.call(
        0x00ec_782f,
        &args![
            base + OFFSET_24,
            ARGUMENT_2,
            ARGUMENT_3,
            ARGUMENT_4,
            ARGUMENT_5
        ],
    );
    e.call(
        0x00ec_782f,
        &args![
            base + OFFSET_164,
            ARGUMENT_2_2,
            ARGUMENT_3_2,
            ARGUMENT_4_2,
            ARGUMENT_5_2
        ],
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2_3]);
    this
}

// Typed from 005046e0
pub fn tescasinochips_add_compile_index(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u32 = 0xffff_ffff;
    const OFFSET_214: u32 = 0x214;
    let file = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(ARGUMENT_2))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5d50,
        crate::forms::tesform::add_compile_index(
            e,
            crate::word_as(this.addr() + OFFSET_214),
            crate::word_as(file)
        )
    );
}

// Typed from 00504e40
pub fn query_lookup_form(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_218: u32 = 0x218;
    let id = e.mem.u32(this.addr() + OFFSET_218);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    )
}

// Typed from 00505010
pub fn create_form_of_type_construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_66e4;
    const ARGUMENT_2: u32 = 0x4a;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_50d0,
        crate::forms::operations::initialize_data_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 005050b0
pub fn tes_combat_style_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_66e4;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00505c40
pub fn teseffectshader_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_685c;
    const OFFSET_18: u32 = 0x18;
    const FIELD_14C: u32 = 0x14c;
    const OFFSET_158: u32 = 0x158;
    const OFFSET_164: u32 = 0x164;
    const ARGUMENT_2: u32 = 0x4f;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_64d0,
        crate::forms::operations::teseffectshader_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + FIELD_14C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + OFFSET_158))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + OFFSET_164))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_5db0,
        crate::forms::operations::initialize_data_invoke_data(e, crate::word_as(this))
    );
    this
}

// Typed from 00507590
pub fn teseffectshader_initialize_field_90(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32) {
    const OFFSET_90: u32 = 0x90;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    let at = this.addr() + OFFSET_90;
    e.mem.set_u32(at, x);
    e.mem.set_u32(at + OFFSET_4, y);
    e.mem.set_u32(at + OFFSET_8, z);
}

// Typed from 005075c0
pub fn teseffectshader_initialize_field_9c(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32) {
    const FIELD_9C: u32 = 0x9c;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    let at = this.addr() + FIELD_9C;
    e.mem.set_u32(at, x);
    e.mem.set_u32(at + OFFSET_4, y);
    e.mem.set_u32(at + OFFSET_8, z);
}

// Typed from 00508450
pub fn create_form_of_type_construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const VTABLE: u32 = 0x0102_6bd0;
    const VTABLE_2: u32 = 0x0102_6a4c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_6a34;
    const OFFSET_48: u32 = 0x48;
    const VTABLE_4: u32 = 0x0102_6a10;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_69fc;
    const OFFSET_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_69e8;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_7: u32 = 0x0102_69d8;
    const ARGUMENT_2: u32 = 0x26;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_b560,
        crate::forms::component_parts::produce_form_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_04f0,
        crate::forms::lifecycle::create_form_of_type_construct_16(
            e,
            crate::word_as(base + FIELD_C)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FIELD_C, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + OFFSET_48, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_74, VTABLE_6);
    e.mem.set_u32(base + FIELD_7C, VTABLE_7);
    e.call(0x004f_15a0, &args![base + FIELD_C, ARGUMENT_2]);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(base + FIELD_C), true); words base + FIELD_C, 1u32);
    this
}

// Typed from 00508510
pub fn destruct_11(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_6bd0;
    const FIELD_C: u32 = 0xc;
    const VTABLE_2: u32 = 0x0102_6a4c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_6a34;
    const OFFSET_48: u32 = 0x48;
    const VTABLE_4: u32 = 0x0102_6a10;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_69fc;
    const OFFSET_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_69e8;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_7: u32 = 0x0102_69d8;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FIELD_C, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + OFFSET_48, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_74, VTABLE_6);
    e.mem.set_u32(base + FIELD_7C, VTABLE_7);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(base + FIELD_C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0640,
        crate::forms::lifecycle::tes_object_acti_destruct(e, crate::word_as(base + FIELD_C))
    );
}

// Typed from 00508920
pub fn tesflora_invoke_form_start(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const ARGUMENT_2: u32 = 0x4c44_4f4d;
    const ARGUMENT_3: u32 = 0x5444_4f4d;
    const ARGUMENT_4: u32 = 0x5344_4f4d;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const VALUE: u32 = 0xc;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(base + FIELD_3C),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(base + FIELD_5C))
    );
    {
        let arg0 = base + OFFSET_68;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7f20, crate::forms::impact_records::bgs_destructible_object_form_save(e, crate::word_as(arg0)); registers arg0)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_b5c0,
        crate::forms::object_records::save_produce(e, Ptr::new(base.wrapping_sub(VALUE)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00508e00
pub fn create_form_of_type_construct_9(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_6d0c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_6cf4;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_6cd0;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_6cbc;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_6ca8;
    const OFFSET_70: u32 = 0x70;
    const VTABLE_6: u32 = 0x0102_6c98;
    const ARGUMENT_2: u32 = 0x27;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_04f0,
        crate::forms::lifecycle::create_form_of_type_construct_16(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_70, VTABLE_6);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8f70,
        crate::forms::lifecycle::construct_9(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    this
}

// Typed from 00508ee0
pub fn destruct_12(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_6d0c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_6cf4;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_6cd0;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_6cbc;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_6ca8;
    const OFFSET_70: u32 = 0x70;
    const VTABLE_6: u32 = 0x0102_6c98;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_70, VTABLE_6);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0640,
        crate::forms::lifecycle::tes_object_acti_destruct(e, crate::word_as(this))
    );
}

// Typed from 00508f70
pub fn construct_9(e: &mut Engine, this: Ptr) {
    const OFFSET_90: u32 = 0x90;
    e.mem.set_u32(this.addr() + OFFSET_90, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0710,
        crate::forms::lifecycle::update_field_74(e, crate::word_as(this))
    );
}

// Typed from 00509280
pub fn tesfurniture_invoke_start_form(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const I_FURN_FLAGS: u32 = 0x90;
    const CHUNK_MNAM: u32 = 0x4d41_4e4d;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(base + FIELD_3C),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT),
            crate::word_as(CHUNK_MODS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(base + FIELD_5C))
    );
    {
        let arg0 = base + OFFSET_68;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7f20, crate::forms::impact_records::bgs_destructible_object_form_save(e, crate::word_as(arg0)); registers arg0)
    };
    let flags = e.mem.u32(this.addr() + I_FURN_FLAGS);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_MNAM), crate::word_as(flags))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00509490
pub fn tesfurniture_query_forward(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_38b0,
        crate::dispatch::scene::esize(e, crate::word_as(this.addr() + FIELD_C))
    )
}

// Typed from 005098c0
pub fn tesfurniture_set_field_6e4(e: &mut Engine, this: Ptr) {
    const FIELD_6E4: u32 = 0x6e4;
    e.mem.set_f32(this.addr() + FIELD_6E4, 0.0);
}

// Typed from 00509a10
pub fn create_form_of_type_construct_10(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0102_814c;
    const VTABLE_2: u32 = 0x0102_8128;
    const ARGUMENT_2: u32 = 0x24;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + OFFSET_30))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_9ee0,
        crate::forms::inventory_updates::construct(e, crate::word_as(this))
    );
    this
}

// Typed from 00509cc0
pub fn destruct_13(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_814c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_8128;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0050a5a0
pub fn create_form_of_type_construct_11(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_8444;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_842c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_8408;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_83e8;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_83d4;
    const OFFSET_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_83b4;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_7: u32 = 0x0102_83a0;
    const OFFSET_84: u32 = 0x84;
    const VTABLE_8: u32 = 0x0102_838c;
    const FIELD_8C: u32 = 0x8c;
    const VTABLE_9: u32 = 0x0102_8378;
    const FIELD_9C: u32 = 0x9c;
    const VTABLE_10: u32 = 0x0102_8364;
    const ARGUMENT_2: u32 = 0x2e;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a6a0,
        crate::forms::lifecycle::create_form_of_type_construct_22(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_74, VTABLE_6);
    e.mem.set_u32(base + FIELD_7C, VTABLE_7);
    e.mem.set_u32(base + OFFSET_84, VTABLE_8);
    e.mem.set_u32(base + FIELD_8C, VTABLE_9);
    e.mem.set_u32(base + FIELD_9C, VTABLE_10);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    this
}

// Typed from 0050a6a0
pub fn destruct_14(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_8444;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_842c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_8408;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_83e8;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_83d4;
    const OFFSET_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_83b4;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_7: u32 = 0x0102_83a0;
    const OFFSET_84: u32 = 0x84;
    const VTABLE_8: u32 = 0x0102_838c;
    const FIELD_8C: u32 = 0x8c;
    const VTABLE_9: u32 = 0x0102_8378;
    const FIELD_9C: u32 = 0x9c;
    const VTABLE_10: u32 = 0x0102_8364;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_74, VTABLE_6);
    e.mem.set_u32(base + FIELD_7C, VTABLE_7);
    e.mem.set_u32(base + OFFSET_84, VTABLE_8);
    e.mem.set_u32(base + FIELD_8C, VTABLE_9);
    e.mem.set_u32(base + FIELD_9C, VTABLE_10);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a840,
        crate::forms::component_queries::destructor_vtables_0051_a840_destruct(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 0050a770
pub fn create_form_of_type_construct_12(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_4C: u32 = 0x4c;
    const VTABLE: u32 = 0x0102_864c;
    const VTABLE_2: u32 = 0x0102_862c;
    const VTABLE_3: u32 = 0x0102_8608;
    const ARGUMENT_2: u32 = 0x2d;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f6f0,
        crate::forms::object::bound_anim_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7650,
        crate::forms::leveled_list::construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_4C))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_4C, VTABLE_3);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    this
}

// Typed from 0050a850
pub fn destruct_15(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_864c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_862c;
    const FIELD_4C: u32 = 0x4c;
    const VTABLE_3: u32 = 0x0102_8608;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_4C, VTABLE_3);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(
            e,
            crate::word_as(base + FIELD_4C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_76d0,
        crate::forms::leveled_list::destruct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f740,
        crate::forms::object::bound_anim_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0050a8e0
pub fn tes_form_start_form_2(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    const FIELD_4C: u32 = 0x4c;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8400,
        crate::forms::leveled_list::save(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(base + FIELD_4C),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT),
            crate::word_as(CHUNK_MODS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0050adb0
pub fn invoke_form_copy(e: &mut Engine, this: Ptr, other: u32) {
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8c50,
        crate::forms::unplaced_members::save_leveled_list(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET_30)),
            crate::word_as(other)
        )
    );
}

// Typed from 0050adf0
pub fn create_form_of_type_construct_13(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_4C: u32 = 0x4c;
    const VTABLE: u32 = 0x0102_886c;
    const VTABLE_2: u32 = 0x0102_884c;
    const VTABLE_3: u32 = 0x0102_8828;
    const ARGUMENT_2: u32 = 0x2c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7650,
        crate::forms::leveled_list::construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_4C))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_4C, VTABLE_3);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    this
}

// Typed from 0050aed0
pub fn tes_lev_creature_destruct(e: &mut Engine, this: Ptr) {
    const LEV_CREATURE_VTABLE: u32 = 0x0102_886c;
    const OFFSET_30: u32 = 0x30;
    const LEV_CREATURE_LIST_VTABLE: u32 = 0x0102_884c;
    const FIELD_4C: u32 = 0x4c;
    const LEV_CREATURE_MODEL_VTABLE: u32 = 0x0102_8828;
    let base = this.addr();
    e.mem.set_u32(base, LEV_CREATURE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(OFFSET_30), LEV_CREATURE_LIST_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(FIELD_4C), LEV_CREATURE_MODEL_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(
            e,
            crate::word_as(base.wrapping_add(FIELD_4C))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_76d0,
        crate::forms::leveled_list::destruct(e, crate::word_as(base.wrapping_add(OFFSET_30)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0050b390
pub fn tes_leveled_list_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8d70,
        crate::forms::component_queries::tes_leveled_list_load_game(
            e,
            crate::word_as(this.addr() + OFFSET_30),
            crate::word_as(buffer)
        )
    );
}

// Typed from 0050b3c0
pub fn invoke_field_30(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f10,
        crate::forms::component_parts::leveled_list_revert(
            e,
            crate::word_as(this.addr() + OFFSET_30),
            crate::word_as(buffer)
        )
    );
}

// Typed from 0050b400
pub fn create_form_of_type_construct_14(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0102_8a64;
    const VTABLE_2: u32 = 0x0102_8a44;
    const ARGUMENT_2: u32 = 0x34;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7650,
        crate::forms::leveled_list::construct(e, crate::word_as(base + OFFSET_30))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    this
}

// Typed from 0050b4c0
pub fn tes_lev_item_destruct(e: &mut Engine, this: Ptr) {
    const LEV_ITEM_VTABLE: u32 = 0x0102_8a64;
    const OFFSET_30: u32 = 0x30;
    const LEV_ITEM_LIST_VTABLE: u32 = 0x0102_8a44;
    let base = this.addr();
    e.mem.set_u32(base, LEV_ITEM_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(OFFSET_30), LEV_ITEM_LIST_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_76d0,
        crate::forms::leveled_list::destruct(e, crate::word_as(base.wrapping_add(OFFSET_30)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0050b530
pub fn tes_form_start_form_3(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8400,
        crate::forms::leveled_list::save(e, crate::word_as(this.addr() + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0050b8f0
pub fn create_form_of_type_construct_15(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0102_8c5c;
    const VTABLE_2: u32 = 0x0102_8c38;
    const ARGUMENT_2: u32 = 0x4c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7650,
        crate::forms::leveled_list::construct(e, crate::word_as(base + OFFSET_30))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    this
}

// Typed from 0050b9b0
pub fn destruct_16(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_8c5c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_8c38;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_76d0,
        crate::forms::leveled_list::destruct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0050e550
pub fn invoke_field_8c(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_8C: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c20,
        crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    let component = this.addr().wrapping_add(FIELD_8C);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9e0,
        crate::forms::methods::tes_value_form_save_game(
            e,
            crate::word_as(component),
            crate::word_as(argument)
        )
    );
}

// Typed from 0050e580
pub fn invoke_field_8c_2(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const FIELD_8C: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c50,
        crate::forms::tesform::load_game(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let component = this.addr().wrapping_add(FIELD_8C);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea10,
        crate::forms::methods::tes_value_form_load_game(
            e,
            crate::word_as(component),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0050e5c0
pub fn invoke_field_8c_3(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_8C: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    let component = this.addr().wrapping_add(FIELD_8C);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea40,
        crate::forms::component_parts::weight_form_save_game(
            e,
            crate::word_as(component),
            crate::word_as(argument)
        )
    );
}

// Typed from 0050e5f0
pub fn invoke_field_8c_4(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_8C: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    let component = this.addr().wrapping_add(FIELD_8C);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea80,
        crate::forms::component_parts::weight_form_load_game(
            e,
            crate::word_as(component),
            crate::word_as(argument)
        )
    );
}

// Typed from 005104f0
pub fn create_form_of_type_construct_16(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_70: u32 = 0x70;
    const VTABLE: u32 = 0x0102_9d5c;
    const VTABLE_2: u32 = 0x0102_9d44;
    const VTABLE_3: u32 = 0x0102_9d20;
    const VTABLE_4: u32 = 0x0102_9d0c;
    const VTABLE_5: u32 = 0x0102_9cf8;
    const VTABLE_6: u32 = 0x0102_9ce8;
    const OFFSET_88: u32 = 0x88;
    const ARGUMENT_2: u32 = 0x15;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f6f0,
        crate::forms::object::bound_anim_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + FIELD_5C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + OFFSET_68)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0620,
        crate::forms::fields::install_vtable_1(e, crate::word_as(base + OFFSET_70))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_70, VTABLE_6);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + OFFSET_88))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0710,
        crate::forms::lifecycle::update_field_74(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    this
}

// Typed from 00510640
pub fn tes_object_acti_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_9d5c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_9d44;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_9d20;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_9d0c;
    const OFFSET_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_9cf8;
    const OFFSET_70: u32 = 0x70;
    const VTABLE_6: u32 = 0x0102_9ce8;
    const OFFSET_88: u32 = 0x88;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_70, VTABLE_6);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + OFFSET_88))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(base + OFFSET_68)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(
            e,
            crate::word_as(base + FIELD_3C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f740,
        crate::forms::object::bound_anim_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00510710
pub fn update_field_74(e: &mut Engine, this: Ptr) {
    const OFFSET_74: u32 = 0x74;
    const OFFSET_78: u32 = 0x78;
    const OFFSET_80: u32 = 0x80;
    const OFFSET_84: u32 = 0x84;
    const FIELD_7C: u32 = 0x7c;
    const OFFSET_88: u32 = 0x88;
    const ARGUMENT_2: u32 = 0x0101_1584;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_74, 0);
    e.mem.set_u32(base + OFFSET_78, 0);
    e.mem.set_u32(base + OFFSET_80, 0);
    e.mem.set_u32(base + OFFSET_84, 0);
    e.mem.set_u32(base + FIELD_7C, 0);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(base + OFFSET_88),
            crate::word_as(ARGUMENT_2)
        )
    );
}

// Typed from 005110e0
pub fn query_string_copy(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const OFFSET_88: u32 = 0x88;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_47f0,
        crate::magic::methods::effectitem_query_in_order(
            e,
            crate::word_as(result),
            crate::word_as(this.addr() + OFFSET_88)
        )
    );
    result
}

// Typed from 00511950
pub fn create_form_of_type_construct_17(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0102_a0a4;
    const VTABLE_2: u32 = 0x0102_a07c;
    const ARGUMENT_2: u32 = 0x4d;
    const OFFSET_38: u32 = 0x38;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u32(base + OFFSET_38, 0);
    this
}

// Typed from 00511a10
pub fn destruct_17(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_a0a4;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0102_a07c;
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(at))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(
            e,
            crate::word_as(at + OFFSET_18)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(at))
    );
}

// Typed from 00512e10
pub fn non_actor_magic_caster_construct(e: &mut Engine, this: Ptr) {
    const OFFSET_178: u32 = 0x178;
    const ARGUMENT_3: u32 = 0xc;
    const FIELD_18C: u32 = 0x18c;
    const OFFSET_188: u32 = 0x188;
    const OFFSET_48: u32 = 0x48;
    const ARGUMENT_2: u32 = 3;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + OFFSET_178),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_u8(base + FIELD_18C, 0);
    e.mem.set_u32(base + OFFSET_188, 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(base + OFFSET_48),
            crate::word_as(ARGUMENT_2)
        )
    );
}

// Typed from 00513d60
pub fn tesobjectarmo_clear_field_4(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u8(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    this
}

// Typed from 005144c0
pub fn invoke_field_58(e: &mut Engine, this: Ptr, argument: u32) {
    const OFFSET_58: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    let component = this.addr().wrapping_add(OFFSET_58);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea40,
        crate::forms::component_parts::weight_form_save_game(
            e,
            crate::word_as(component),
            crate::word_as(argument)
        )
    );
}

// Typed from 00514500
pub fn create_form_of_type_construct_18(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_74: u32 = 0x74;
    const OFFSET_84: u32 = 0x84;
    const FIELD_8C: u32 = 0x8c;
    const OFFSET_94: u32 = 0x94;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_B4: u32 = 0xb4;
    const VTABLE: u32 = 0x0102_a9c4;
    const VTABLE_2: u32 = 0x0102_a9b0;
    const VTABLE_3: u32 = 0x0102_a98c;
    const VTABLE_4: u32 = 0x0102_a96c;
    const VTABLE_5: u32 = 0x0102_a958;
    const VTABLE_6: u32 = 0x0102_a940;
    const VTABLE_7: u32 = 0x0102_a920;
    const VTABLE_8: u32 = 0x0102_a90c;
    const VTABLE_9: u32 = 0x0102_a8f4;
    const VTABLE_10: u32 = 0x0102_a8e0;
    const VTABLE_11: u32 = 0x0102_a8cc;
    const VTABLE_12: u32 = 0x0102_a8b8;
    const ARGUMENT_2: u32 = 0x19;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + OFFSET_68)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_30a0,
        crate::forms::component_members::construct_enchantable(e, crate::word_as(base + OFFSET_74))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + OFFSET_84))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(base + FIELD_8C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + OFFSET_94))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + FIELD_9C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + FIELD_A4))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(base + FIELD_B4)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_74, VTABLE_6);
    e.mem.set_u32(base + OFFSET_84, VTABLE_7);
    e.mem.set_u32(base + FIELD_8C, VTABLE_8);
    e.mem.set_u32(base + OFFSET_94, VTABLE_9);
    e.mem.set_u32(base + FIELD_9C, VTABLE_10);
    e.mem.set_u32(base + FIELD_A4, VTABLE_11);
    e.mem.set_u32(base + FIELD_B4, VTABLE_12);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_4830,
        crate::forms::lifecycle::non_actor_magic_caster_construct_2(e, crate::word_as(this))
    );
    this
}

// Typed from 00514830
pub fn non_actor_magic_caster_construct_2(e: &mut Engine, this: Ptr) {
    const FIELD_C0: u32 = 0xc0;
    const ARGUMENT_3: u32 = 2;
    const FIELD_C1: u32 = 0xc1;
    const VALUE: u8 = 0xff;
    const OFFSET_74: u32 = 0x74;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + FIELD_C0),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_u8(base + FIELD_C1, VALUE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(base + OFFSET_74),
            0u32
        )
    );
}

// Typed from 00515440
pub fn create_form_of_type_construct_19(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_48: u32 = 0x48;
    const OFFSET_58: u32 = 0x58;
    const OFFSET_60: u32 = 0x60;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_144: u32 = 0x144;
    const FIELD_14C: u32 = 0x14c;
    const VTABLE: u32 = 0x0102_ac0c;
    const VTABLE_2: u32 = 0x0102_abf8;
    const VTABLE_3: u32 = 0x0102_abe4;
    const VTABLE_4: u32 = 0x0102_abcc;
    const VTABLE_5: u32 = 0x0102_abac;
    const VTABLE_6: u32 = 0x0102_ab98;
    const VTABLE_7: u32 = 0x0102_ab84;
    const VTABLE_8: u32 = 0x0102_ab70;
    const VTABLE_9: u32 = 0x0102_ab5c;
    const ARGUMENT_2: u32 = 0x1a;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + FIELD_3C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_30a0,
        crate::forms::component_members::construct_enchantable(e, crate::word_as(base + OFFSET_48))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + OFFSET_58))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(base + OFFSET_60))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_02f0,
        crate::forms::attributes::construct_biped_model_form(e, crate::word_as(base + OFFSET_68))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + OFFSET_144)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9320,
        crate::forms::lifecycle::bgs_equip_type_construct(e, crate::word_as(base + FIELD_14C))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + OFFSET_48, VTABLE_4);
    e.mem.set_u32(base + OFFSET_58, VTABLE_5);
    e.mem.set_u32(base + OFFSET_60, VTABLE_6);
    e.mem.set_u32(base + OFFSET_68, VTABLE_7);
    e.mem.set_u32(base + OFFSET_144, VTABLE_8);
    e.mem.set_u32(base + FIELD_14C, VTABLE_9);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0051_56b0,
        crate::dispatch::forward::run_forward_to_member(e, crate::word_as(this))
    );
    this
}

// Typed from 00516040
pub fn invoke_field_58_2(e: &mut Engine, this: Ptr, argument: u32) {
    const OFFSET_58: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c20,
        crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9e0,
        crate::forms::methods::tes_value_form_save_game(
            e,
            crate::word_as(this.addr() + OFFSET_58),
            crate::word_as(argument)
        )
    );
}

// Typed from 00516070
pub fn invoke_field_58_3(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const OFFSET_58: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c50,
        crate::forms::tesform::load_game(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea10,
        crate::forms::methods::tes_value_form_load_game(
            e,
            crate::word_as(this.addr() + OFFSET_58),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005160a0
pub fn invoke_field_58_4(e: &mut Engine, this: Ptr, argument: u32) {
    const OFFSET_58: u32 = 0x58;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea80,
        crate::forms::component_parts::weight_form_load_game(
            e,
            crate::word_as(this.addr() + OFFSET_58),
            crate::word_as(argument)
        )
    );
}

// Typed from 005160f0
pub fn tesobjectcont_tesobjectcont(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_48: u32 = 0x48;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_74: u32 = 0x74;
    const FIELD_7C: u32 = 0x7c;
    const OFFSET_84: u32 = 0x84;
    const VTABLE: u32 = 0x0102_aeb4;
    const VTABLE_2: u32 = 0x0102_ae9c;
    const VTABLE_3: u32 = 0x0102_ae88;
    const VTABLE_4: u32 = 0x0102_ae64;
    const VTABLE_5: u32 = 0x0102_ae50;
    const VTABLE_6: u32 = 0x0102_ae3c;
    const VTABLE_7: u32 = 0x0102_ae28;
    const VTABLE_8: u32 = 0x0102_ae18;
    const ARGUMENT_2: u32 = 0x1b;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f6f0,
        crate::forms::object::bound_anim_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1610,
        crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + OFFSET_48))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + OFFSET_68)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(base + OFFSET_74))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + FIELD_7C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0620,
        crate::forms::fields::install_vtable_1(e, crate::word_as(base + OFFSET_84))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + OFFSET_48, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_74, VTABLE_6);
    e.mem.set_u32(base + FIELD_7C, VTABLE_7);
    e.mem.set_u32(base + OFFSET_84, VTABLE_8);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_6330,
        crate::forms::lifecycle::tesobjectcont_initialize_field_98(e, crate::word_as(this))
    );
    this
}

// Typed from 00516330
pub fn tesobjectcont_initialize_field_98(e: &mut Engine, this: Ptr) {
    const OFFSET_98: u32 = 0x98;
    const FIELD_8C: u32 = 0x8c;
    const OFFSET_90: u32 = 0x90;
    const OFFSET_94: u32 = 0x94;
    let base = this.addr();
    e.mem.set_u8(base + OFFSET_98, 0);
    e.mem.set_u32(base + FIELD_8C, 0);
    e.mem.set_u32(base + OFFSET_90, 0);
    e.mem.set_u32(base + OFFSET_94, 0);
}

// Typed from 00517360
pub fn tesobjectcont_query_field_c(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    let lock = e.mem.u32(this.addr() + FIELD_C);
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_0a90, crate::extra_data::objects::lock_set_locked(e, crate::word_as(lock), false); registers lock, 0u32).u32()
}

// Typed from 005173e0
pub fn create_form_of_type_construct_20(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_70: u32 = 0x70;
    const VTABLE: u32 = 0x0102_b1fc;
    const VTABLE_2: u32 = 0x0102_b1e4;
    const VTABLE_3: u32 = 0x0102_b1c0;
    const VTABLE_4: u32 = 0x0102_b1ac;
    const VTABLE_5: u32 = 0x0102_b198;
    const VTABLE_6: u32 = 0x0102_b188;
    const OFFSET_88: u32 = 0x88;
    const ARGUMENT_2: u32 = 0x1c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f6f0,
        crate::forms::object::bound_anim_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + FIELD_5C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + OFFSET_68)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0620,
        crate::forms::fields::install_vtable_1(e, crate::word_as(base + OFFSET_70))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_70, VTABLE_6);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + OFFSET_88))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_75d0,
        crate::forms::lifecycle::initialize_field_78(e, crate::word_as(this))
    );
    this
}

// Typed from 005175d0
pub fn initialize_field_78(e: &mut Engine, this: Ptr) {
    const OFFSET_78: u32 = 0x78;
    const FIELD_7C: u32 = 0x7c;
    const OFFSET_80: u32 = 0x80;
    const OFFSET_84: u32 = 0x84;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_78, 0);
    e.mem.set_u32(base + FIELD_7C, 0);
    e.mem.set_u32(base + OFFSET_80, 0);
    e.mem.set_u8(base + OFFSET_84, 0);
}

// Typed from 00519550
pub fn call_member_callee(e: &mut Engine, this: Ptr) {
    const OFFSET_88: u32 = 0x88;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.byte_add(OFFSET_88)))
    );
}

// Typed from 00519b20
pub fn construct_10(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const VTABLE: u32 = 0x0102_b3d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_9b80,
        crate::forms::methods::tesobjectdoor_construct(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00519c50
pub fn tesobjectdoor_destruct(e: &mut Engine, this: Ptr) {
    const MAP_BASE_VTABLE: u32 = 0x0102_b3f0;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00519cc0
pub fn create_form_of_type_construct_21(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_74: u32 = 0x74;
    const FIELD_7C: u32 = 0x7c;
    const OFFSET_84: u32 = 0x84;
    const FIELD_8C: u32 = 0x8c;
    const OFFSET_94: u32 = 0x94;
    const FIELD_A4: u32 = 0xa4;
    const VTABLE: u32 = 0x0102_b5ac;
    const VTABLE_2: u32 = 0x0102_b594;
    const VTABLE_3: u32 = 0x0102_b570;
    const VTABLE_4: u32 = 0x0102_b550;
    const VTABLE_5: u32 = 0x0102_b53c;
    const VTABLE_6: u32 = 0x0102_b524;
    const VTABLE_7: u32 = 0x0102_b504;
    const VTABLE_8: u32 = 0x0102_b4f0;
    const VTABLE_9: u32 = 0x0102_b4dc;
    const VTABLE_10: u32 = 0x0102_b4c8;
    const VTABLE_11: u32 = 0x0102_b4b4;
    const ARGUMENT_2: u32 = 0x67;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + OFFSET_68)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + OFFSET_74))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + FIELD_7C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(base + OFFSET_84))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + FIELD_8C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + OFFSET_94))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(base + FIELD_A4)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_74, VTABLE_6);
    e.mem.set_u32(base + FIELD_7C, VTABLE_7);
    e.mem.set_u32(base + OFFSET_84, VTABLE_8);
    e.mem.set_u32(base + FIELD_8C, VTABLE_9);
    e.mem.set_u32(base + OFFSET_94, VTABLE_10);
    e.mem.set_u32(base + FIELD_A4, VTABLE_11);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    this
}

// Typed from 0051a420
pub fn tes_object_imod_save(e: &mut Engine, this: Ptr) {
    const FULL_NAME: u32 = 0x30;
    const MODEL: u32 = 0x3c;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const ICON: u32 = 0x5c;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const MESSAGE_ICON: u32 = 0x94;
    const CHUNK_MICO: u32 = 0x4f43_494d;
    const SCRIPT: u32 = 0x68;
    const DESCRIPTION: u32 = 0x74;
    const DESTRUCTIBLE: u32 = 0x8c;
    const SOUNDS: u32 = 0xa4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FULL_NAME))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(base + MODEL),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT),
            crate::word_as(CHUNK_MODS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(base + ICON),
            crate::word_as(CHUNK_ICON)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a240,
        crate::forms::methods::bgs_message_icon_save(
            e,
            crate::word_as(base + MESSAGE_ICON),
            crate::word_as(CHUNK_MICO)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(base + SCRIPT))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2cb0,
        crate::forms::operations::tes_description_save(e, crate::word_as(base + DESCRIPTION))
    );
    {
        let arg0 = base + DESTRUCTIBLE;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7f20, crate::forms::impact_records::bgs_destructible_object_form_save(e, crate::word_as(arg0)); registers arg0)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b560,
        crate::forms::methods::bgs_pickup_putdown_sounds_save(e, crate::word_as(base + SOUNDS))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e00,
        crate::forms::tesform::save_data(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0051a5a0
pub fn invoke_field_7c(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_7C: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c20,
        crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9e0,
        crate::forms::methods::tes_value_form_save_game(
            e,
            crate::word_as(this.addr() + FIELD_7C),
            crate::word_as(argument)
        )
    );
}

// Typed from 0051a5d0
pub fn invoke_field_7c_2(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const FIELD_7C: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c50,
        crate::forms::tesform::load_game(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea10,
        crate::forms::methods::tes_value_form_load_game(
            e,
            crate::word_as(this.addr() + FIELD_7C),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0051a600
pub fn invoke_field_7c_3(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_7C: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea40,
        crate::forms::component_parts::weight_form_save_game(
            e,
            crate::word_as(this.addr() + FIELD_7C),
            crate::word_as(argument)
        )
    );
}

// Typed from 0051a630
pub fn invoke_field_7c_4(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_7C: u32 = 0x7c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea80,
        crate::forms::component_parts::weight_form_load_game(
            e,
            crate::word_as(this.addr() + FIELD_7C),
            crate::word_as(argument)
        )
    );
}

// Typed from 0051a6a0
pub fn create_form_of_type_construct_22(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_74: u32 = 0x74;
    const FIELD_7C: u32 = 0x7c;
    const OFFSET_84: u32 = 0x84;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_9C: u32 = 0x9c;
    const VTABLE: u32 = 0x0102_b844;
    const VTABLE_2: u32 = 0x0102_b82c;
    const VTABLE_3: u32 = 0x0102_b808;
    const VTABLE_4: u32 = 0x0102_b7e8;
    const VTABLE_5: u32 = 0x0102_b7d4;
    const VTABLE_6: u32 = 0x0102_b7b4;
    const VTABLE_7: u32 = 0x0102_b7a0;
    const VTABLE_8: u32 = 0x0102_b78c;
    const VTABLE_9: u32 = 0x0102_b778;
    const VTABLE_10: u32 = 0x0102_b764;
    const ARGUMENT_2: u32 = 0x1f;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + OFFSET_68)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + OFFSET_74))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(base + FIELD_7C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + OFFSET_84)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + FIELD_8C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(base + FIELD_9C)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_74, VTABLE_6);
    e.mem.set_u32(base + FIELD_7C, VTABLE_7);
    e.mem.set_u32(base + OFFSET_84, VTABLE_8);
    e.mem.set_u32(base + FIELD_8C, VTABLE_9);
    e.mem.set_u32(base + FIELD_9C, VTABLE_10);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a980,
        crate::forms::fields::write_u32_at_a8(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    this
}

// Typed from 0051b070
pub fn invoke_field_74(e: &mut Engine, this: Ptr, argument: u32) {
    const OFFSET_74: u32 = 0x74;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c20,
        crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9e0,
        crate::forms::methods::tes_value_form_save_game(
            e,
            crate::word_as(this.addr() + OFFSET_74),
            crate::word_as(argument)
        )
    );
}

// Typed from 0051b0a0
pub fn invoke_field_74_2(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const OFFSET_74: u32 = 0x74;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c50,
        crate::forms::tesform::load_game(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea10,
        crate::forms::methods::tes_value_form_load_game(
            e,
            crate::word_as(this.addr() + OFFSET_74),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 0051b0d0
pub fn invoke_field_74_3(e: &mut Engine, this: Ptr, argument: u32) {
    const OFFSET_74: u32 = 0x74;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea40,
        crate::forms::component_parts::weight_form_save_game(
            e,
            crate::word_as(this.addr() + OFFSET_74),
            crate::word_as(argument)
        )
    );
}

// Typed from 0051b100
pub fn invoke_field_74_4(e: &mut Engine, this: Ptr, argument: u32) {
    const OFFSET_74: u32 = 0x74;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea80,
        crate::forms::component_parts::weight_form_load_game(
            e,
            crate::word_as(this.addr() + OFFSET_74),
            crate::word_as(argument)
        )
    );
}

// Typed from 0051b140
pub fn create_form_of_type_construct_23(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0102_ba2c;
    const VTABLE_2: u32 = 0x0102_ba04;
    const ARGUMENT_2: u32 = 0x20;
    const OFFSET_50: u32 = 0x50;
    const VALUE: u8 = 0xff;
    const OFFSET_54: u32 = 0x54;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + OFFSET_30))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u8(base + OFFSET_50, VALUE);
    e.mem.set_u32(base + OFFSET_54, 0);
    this
}

// Typed from 0051d190
pub fn tesobjecttree_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const TEXTURE_SET_VTABLE: u32 = 0x0102_c0ec;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(this.addr(), TEXTURE_SET_VTABLE);
    this
}

// Typed from 0051d400
pub fn tesobjecttree_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    let points = e.mem.u32(this.addr() + OFFSET_14);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(points))
    );
    let words = e.mem.u32(this.addr() + OFFSET_18);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(words))
    );
}

// Typed from 00523080
pub fn tes_form_invoke_form_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    const VALUE_FORM: u32 = 0x84;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c20,
        crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9e0,
        crate::forms::methods::tes_value_form_save_game(
            e,
            crate::word_as(this.addr() + VALUE_FORM),
            crate::word_as(argument)
        )
    );
}

// Typed from 005230b0
pub fn tes_form_invoke_form_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const VALUE_FORM: u32 = 0x84;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c50,
        crate::forms::tesform::load_game(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea10,
        crate::forms::methods::tes_value_form_load_game(
            e,
            crate::word_as(this.addr() + VALUE_FORM),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 005230f0
pub fn tes_form_invoke_form_vtable_entry_570(e: &mut Engine, this: Ptr, argument: u32) {
    const VALUE_FORM: u32 = 0x84;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea40,
        crate::forms::component_parts::weight_form_save_game(
            e,
            crate::word_as(this.addr() + VALUE_FORM),
            crate::word_as(argument)
        )
    );
}

// Typed from 00523120
pub fn tes_form_invoke_form_vtable_entry_578(e: &mut Engine, this: Ptr, argument: u32) {
    const VALUE_FORM: u32 = 0x84;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(argument))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ea80,
        crate::forms::component_parts::weight_form_load_game(
            e,
            crate::word_as(this.addr() + VALUE_FORM),
            crate::word_as(argument)
        )
    );
}

// Typed from 00525750
pub fn tesobjectweap_query_rt_cast(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    object: u32,
    flag: u8,
    third: u32,
    fourth: u32,
) -> u32 {
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const TYPE_ACTOR: u32 = 0x0118_46d4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_ACTOR),
            0u32
        )
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0050_f670, crate::forms::object::cast_and_call(e, crate::word_as(this), crate::word_as(first), crate::word_as(object), crate::word_as(flag), crate::word_as(third), crate::word_as(fourth)); registers this, first, object, flag, third, fourth)
    .u32()
}

// Typed from 00527b70
pub fn bgs_world_location_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const ARGUMENT_3: u32 = 0xc;
    const P_SPACE: u32 = 0xc;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    let space = e.mem.u32(this.addr() + P_SPACE);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(space), 0u32)
    );
}

// Typed from 0052b310
pub fn tesimagespace_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_d7f4;
    const ARGUMENT_2: u32 = 0x53;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0052_b410,
        crate::dispatch::forward::initialize_data_forward_to_member_memset(e, crate::word_as(this))
    );
    this
}

// Typed from 0052b3b0
pub fn tes_image_space_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_d7f4;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 0052bb10
pub fn tesimagespacemodifier_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + OFFSET_10))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_ca30,
        crate::animation::key_based_interp::destruct(e, crate::word_as(this))
    );
}

// Typed from 0052bb70
pub fn tesimagespacemodifier_destruct_2(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + FIELD_1C))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_ca30,
        crate::animation::key_based_interp::destruct(e, crate::word_as(this))
    );
}

// Typed from 0052cf30
pub fn tesimagespacemodifier_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FLOAT_DATA_VTABLE: u32 = 0x0102_dabc;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    let at = this.addr();
    e.mem.set_u32(at, FLOAT_DATA_VTABLE);
    e.mem.set_u32(at + OFFSET_8, 0);
    e.mem.set_u32(at + FIELD_C, 0);
    e.mem.set_u32(at + OFFSET_10, 0);
    e.mem.set_u8(at + OFFSET_14, 0);
    this
}

// Typed from 0052d0e0
pub fn tesimagespacemodifier_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const COLOR_DATA_VTABLE: u32 = 0x0102_db4c;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    let at = this.addr();
    e.mem.set_u32(at, COLOR_DATA_VTABLE);
    e.mem.set_u32(at + OFFSET_8, 0);
    e.mem.set_u32(at + FIELD_C, 0);
    e.mem.set_u32(at + OFFSET_10, 0);
    this
}

// Typed from 0052d200
pub fn tesimagespacemodifier_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_40d0,
        crate::havok::collision_listener::construct_record(e, crate::word_as(this))
    );
    this
}

// Typed from 0052d240
pub fn tesimagespacemodifier_invoke_tes_form_empty(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 00540c50
pub fn teslandtexture_teslandtexture(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_e6c4;
    const OFFSET_20: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x12;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + OFFSET_20))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0054_0d80,
        crate::forms::lifecycle::teslandtexture_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 00540d80
pub fn teslandtexture_construct(e: &mut Engine, this: Ptr) {
    const P_TEXTURE_SET: u32 = 0x18;
    const C_MATERIAL_TYPE: u32 = 0x1c;
    const VALUE: u8 = 2;
    const C_FRICTION: u32 = 0x1d;
    const VALUE_2: u8 = 0x1e;
    const C_RESTITUTION: u32 = 0x1e;
    const C_SPECULAR_EXPONENT: u32 = 0x1f;
    e.mem.set_u32(this.addr() + P_TEXTURE_SET, 0);
    e.mem.set_u8(this.addr() + C_MATERIAL_TYPE, VALUE);
    e.mem.set_u8(this.addr() + C_FRICTION, VALUE_2);
    e.mem.set_u8(this.addr() + C_RESTITUTION, VALUE_2);
    e.mem.set_u8(this.addr() + C_SPECULAR_EXPONENT, VALUE_2);
}

// Typed from 00540dc0
pub fn teslandtexture_invoke_grass_list(e: &mut Engine, this: Ptr) {
    let list = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
}

// Typed from 0057e9a0
pub fn teswaterform_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0057_e9c0,
        crate::forms::fallout_shared::water_shader_defaults(e, crate::word_as(this))
    );
    this
}

// Typed from 0057eba0
pub fn teswaterform_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const VTABLE: u32 = 0x0103_140c;
    const VTABLE_2: u32 = 0x0103_13f4;
    const VTABLE_3: u32 = 0x0103_13dc;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const OFFSET_44: u32 = 0x44;
    const OFFSET_54: u32 = 0x54;
    const OFFSET_64: u32 = 0x64;
    const OFFSET_74: u32 = 0x74;
    const OFFSET_84: u32 = 0x84;
    const FIELD_17C: u32 = 0x17c;
    const ARGUMENT_2: u32 = 0x4e;
    const OFFSET_154: u32 = 0x154;
    const OFFSET_158: u32 = 0x158;
    const FIELD_15C: u32 = 0x15c;
    const VALUE: u32 = 9;
    const OFFSET_160: u32 = 0x160;
    const OFFSET_164: u32 = 0x164;
    const VALUE_2: u32 = 4;
    const GLOBAL: u32 = 0x0101_6248;
    const OFFSET_168: u32 = 0x168;
    const GLOBAL_2: u32 = 0x0101_62c0;
    const FIELD_16C: u32 = 0x16c;
    const OFFSET_170: u32 = 0x170;
    const OFFSET_174: u32 = 0x174;
    const OFFSET_178: u32 = 0x178;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_190: u32 = 0x190;
    const OFFSET_180: u32 = 0x180;
    const OFFSET_184: u32 = 0x184;
    const OFFSET_188: u32 = 0x188;
    const FIELD_18C: u32 = 0x18c;
    const OFFSET_80: u32 = 0x80;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_fdc0,
        crate::forms::component_members::construct_attack_damage(
            e,
            crate::word_as(base + OFFSET_24)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + OFFSET_30),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(base + OFFSET_34),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(base + OFFSET_44),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(base + OFFSET_54),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + OFFSET_64))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + OFFSET_74))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0057_e9a0,
        crate::forms::lifecycle::teswaterform_construct(e, crate::word_as(base + OFFSET_84))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_17C),
            engine_core::Ptr::new(0)
        )
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0057_ef10,
        crate::forms::water_form::init_values(e, crate::word_as(this))
    );
    e.mem.set_u32(base + OFFSET_154, 0);
    e.mem.set_u32(base + OFFSET_158, 0);
    e.mem.set_u32(base + FIELD_15C, VALUE);
    e.mem.set_u32(base + OFFSET_160, VALUE);
    e.mem.set_u32(base + OFFSET_164, VALUE_2);
    let f1 = engine_core::x87::x87_quiet(e.mem.f32(GLOBAL));
    e.mem.set_f32(base + OFFSET_168, f1);
    let f2 = engine_core::x87::x87_quiet(e.mem.f32(GLOBAL_2));
    e.mem.set_f32(base + FIELD_16C, f2);
    let f3 = engine_core::x87::x87_quiet(e.mem.f32(GLOBAL));
    e.mem.set_f32(base + OFFSET_170, f3);
    let f4 = engine_core::x87::x87_quiet(e.mem.f32(GLOBAL));
    e.mem.set_f32(base + OFFSET_174, f4);
    e.mem.set_u32(base + OFFSET_178, 0);
    e.mem.set_u8(base + FIELD_2C, 1);
    e.mem.set_u8(base + OFFSET_190, 0);
    e.mem.set_u32(base + OFFSET_180, 0);
    e.mem.set_u32(base + OFFSET_184, 0);
    e.mem.set_u32(base + OFFSET_188, 0);
    e.mem.set_u32(base + FIELD_18C, 0);
    e.mem.set_u32(base + OFFSET_80, 0);
    this
}

// Typed from 0057ee10
pub fn teswaterform_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_140c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0103_13f4;
    const OFFSET_24: u32 = 0x24;
    const VTABLE_3: u32 = 0x0103_13dc;
    const FIELD_17C: u32 = 0x17c;
    const WATER_MATERIAL_ID: u32 = 0x74;
    const WATER_NOISE_TEXTURE: u32 = 0x64;
    const OFFSET_30: u32 = 0x30;
    const WATER_ATTACK_DAMAGE: u32 = 0x24;
    const WATER_FULL_NAME: u32 = 0x18;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_17C),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_17C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + WATER_MATERIAL_ID))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(
            e,
            crate::word_as(base + WATER_NOISE_TEXTURE)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_fdf0,
        crate::forms::component_members::destruct_attack_damage(
            e,
            crate::word_as(base + WATER_ATTACK_DAMAGE)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(
            e,
            crate::word_as(base + WATER_FULL_NAME)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005807f0
pub fn create_form_of_type_construct_24(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0103_168c;
    const VTABLE_2: u32 = 0x0103_1674;
    const OFFSET_34: u32 = 0x34;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_4: u32 = 0x0051_b9b0;
    const ARGUMENT_5: u32 = 0x0040_2c40;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_1F8: u32 = 0x1f8;
    const ARGUMENT_2_2: u32 = 0x35;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_1fd0,
        crate::forms::operations::base_form_component_construct_2(
            e,
            crate::word_as(base + OFFSET_18)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.call(
        0x00ec_782f,
        &args![
            base + OFFSET_34,
            ARGUMENT_2,
            ARGUMENT_3,
            ARGUMENT_4,
            ARGUMENT_5
        ],
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + FIELD_C8))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(base + FIELD_1F8))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_1b40,
        crate::forms::inventory_updates::tes_weather_initialize_data(e, crate::word_as(this))
    );
    this
}

// Typed from 005808e0
pub fn tes_form_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_168c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0103_1674;
    const FIELD_1F8: u32 = 0x1f8;
    const FIELD_C8: u32 = 0xc8;
    const OFFSET_34: u32 = 0x34;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_4: u32 = 0x0040_2c40;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_1be0,
        crate::forms::operations::tes_weather_clear_data(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_9000,
        crate::interface::roulette_menu::fn_007b9000(e, crate::word_as(base + FIELD_1F8))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(base + FIELD_C8))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + OFFSET_34),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005813b0
pub fn tesweather_load(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_3: u32 = 8;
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
    this
}

// Typed from 005822c0
pub fn construct_11(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_2780,
        crate::forms::record_values::tesweatherlist_invoke_operator_delete(e, crate::word_as(this))
    );
    this
}

// Typed from 00582320
pub fn destruct_18(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_2780,
        crate::forms::record_values::tesweatherlist_invoke_operator_delete(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this))
    );
}

// Typed from 00582570
pub fn tesweatherlist_initialize_field_8(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 00583330
pub fn test_string_set(e: &mut Engine, this: Ptr, name: u32) -> bool {
    const FIELD_C0: u32 = 0xc0;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr().wrapping_add(FIELD_C0)),
            crate::word_as(name),
            crate::word_as(0u32)
        )
    );
    true
}

// Typed from 00589500
pub fn destruct_19(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + FIELD_2C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(this))
    );
}

// Typed from 005898c0
pub fn create_form_of_type_construct_25(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0103_20fc;
    const ARGUMENT_2: u32 = 0xe;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_9980,
        crate::forms::actor_forms::initialize_offset_2(e, crate::word_as(this))
    );
    this
}

// Typed from 00589960
pub fn destruct_20(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_20fc;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0058a200
pub fn get_b_is_interior(e: &mut Engine, this: Ptr) -> u8 {
    const B_IS_INTERIOR: u32 = 0x30;
    e.mem.u8(this.addr() + B_IS_INTERIOR)
}

// Typed from 0058b3f0
pub fn ni_form_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const NI_FORM_ARRAY_VTABLE: u32 = 0x0103_26fc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_01d0,
        crate::forms::operations::construct_form_array(e, crate::word_as(this), 0u32, 1u32)
    );
    e.mem.set_u32(this.addr(), NI_FORM_ARRAY_VTABLE);
    this
}

// Typed from 0058b770
pub fn construct_12(e: &mut Engine, this: Ptr) -> Ptr {
    const MEMBER: u32 = 0x18;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_b3f0,
        crate::forms::lifecycle::ni_form_array_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_bc30,
        crate::forms::operations::ni_t_array_construct(
            e,
            crate::word_as(this.addr() + MEMBER),
            0u32,
            1u32
        )
    );
    this
}

// Typed from 0058bc00
pub fn destruct_21(e: &mut Engine, this: Ptr) {
    const CAMERA_PATH_ARRAY_VTABLE: u32 = 0x0103_2748;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), CAMERA_PATH_ARRAY_VTABLE);
    let elements = e.mem.u32(this.addr() + M_P_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(elements))
    );
}

// Typed from 0058bd30
pub fn create_form_of_type_construct_26(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0103_27f4;
    const VTABLE_2: u32 = 0x0103_27cc;
    const VTABLE_3: u32 = 0x0103_27b8;
    const OFFSET_60: u32 = 0x60;
    const OFFSET_64: u32 = 0x64;
    const FIELD_6C: u32 = 0x6c;
    const OFFSET_70: u32 = 0x70;
    const ARGUMENT_2: u32 = 0x5b;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_74: u32 = 0x74;
    const VALUE: u8 = 0xff;
    const OFFSET_75: u32 = 0x75;
    const OFFSET_76: u32 = 0x76;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7420,
        crate::forms::form_components::construct_image_space_form(
            e,
            crate::word_as(base + OFFSET_30)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_30, VTABLE_3);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + OFFSET_60),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + OFFSET_64),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_6C),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + OFFSET_70),
            engine_core::Ptr::new(0)
        )
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_bf50,
        crate::forms::bgs_camera_shot::data_defaults(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + OFFSET_60),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + OFFSET_64),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_6C),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(base + OFFSET_68, 0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + OFFSET_70),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(base + OFFSET_74, VALUE);
    e.mem.set_u8(base + OFFSET_75, 0);
    e.mem.set_u8(base + OFFSET_76, 0);
    this
}

// Typed from 0058db40
pub fn create_form_of_type_construct_27(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0103_2f6c;
    const VTABLE_2: u32 = 0x0103_2f44;
    const OFFSET_54: u32 = 0x54;
    const ARGUMENT_2: u32 = 0x5e;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_3240,
        crate::forms::components::construct_4(e, crate::word_as(base + OFFSET_54))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_dc90,
        crate::forms::methods::bgs_impact_data_update_memset(e, crate::word_as(this))
    );
    this
}

// Typed from 0058dc10
pub fn tes_form_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_2f6c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0103_2f44;
    const DECAL_DATA: u32 = 0x54;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(base + DECAL_DATA))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 0058e810
pub fn bgsimpactdataset_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0103_323c;
    const VTABLE_2: u32 = 0x0103_3224;
    const ARGUMENT_2: u32 = 0x5f;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_9d90,
        crate::forms::lifecycle::bgs_preloadable_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0058_eb10,
        crate::dispatch::forward::bgs_impact_data_set_forward_to_member_memset(
            e,
            crate::word_as(this)
        )
    );
    this
}

// Typed from 0058e8c0
pub fn bgs_impact_data_set_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_323c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0103_3224;
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 0058efd0
pub fn impact_swap_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_3: u32 = 0x30;
    const SWAP_NAMES: u32 = 0x30;
    const SWAP_NAMES_SIZE: u32 = 0x12c;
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
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr() + SWAP_NAMES),
            crate::word_as(0u32),
            crate::word_as(SWAP_NAMES_SIZE)
        )
    );
    this
}

// Typed from 0058f9d0
pub fn bgslistform_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const LIST_FORM_VTABLE: u32 = 0x0103_34b4;
    const OFFSET_18: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x55;
    const OFFSET_20: u32 = 0x20;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, LIST_FORM_VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u32(base + OFFSET_20, 0);
    this
}

// Typed from 00590210
pub fn bgsmenuicon_bgsmenuicon(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0103_3654;
    const VTABLE_2: u32 = 0x0103_3634;
    const ARGUMENT_2: u32 = 5;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    this
}

// Typed from 005902d0
pub fn bgsmenuicon_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_3654;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0103_3634;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00590470
pub fn bgs_menu_icon_save(e: &mut Engine, this: Ptr) {
    const TEXTURE_OFFSET: u32 = 0x18;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(this.addr() + TEXTURE_OFFSET),
            crate::word_as(CHUNK_ICON)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00590530
pub fn create_form_of_type_construct_28(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const VTABLE: u32 = 0x0103_37c4;
    const VTABLE_2: u32 = 0x0103_37ac;
    const VTABLE_3: u32 = 0x0103_3794;
    const OFFSET_30: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x62;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + OFFSET_24))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + OFFSET_30))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_06a0,
        crate::forms::lifecycle::bgs_message_initialize_field_2c(e, crate::word_as(this))
    );
    this
}

// Typed from 005906a0
pub fn bgs_message_initialize_field_2c(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const VALUE: u32 = 2;
    e.mem.set_u32(this.addr() + FIELD_2C, 0);
    e.mem.set_u32(this.addr() + OFFSET_38, 1);
    e.mem.set_u32(this.addr() + FIELD_3C, VALUE);
}

// Typed from 005906d0
pub fn clear_data_invoke_in_order(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_cf00,
        crate::main_unit::unit::fn_0086cf00(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_10d0,
        crate::forms::fallout_shared::clear_message_items(e, crate::word_as(this))
    );
}

// Typed from 00590b60
pub fn bgsmessage_load(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(this.addr() + OFFSET_8))
    );
    this
}

// Typed from 005922e0
pub fn bgstextureset_bgstextureset(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0103_3d1c;
    const VTABLE_2: u32 = 0x0103_3c7c;
    const OFFSET_38: u32 = 0x38;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_3: u32 = 6;
    const ARGUMENT_4: u32 = 0x0048_e270;
    const ARGUMENT_5: u32 = 0x0048_e2e0;
    const ARGUMENT_2_2: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_d190,
        crate::forms::lifecycle::tesobjecttree_construct(e, crate::word_as(base + OFFSET_30))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.call(
        0x00ec_782f,
        &args![
            base + OFFSET_38,
            ARGUMENT_2,
            ARGUMENT_3,
            ARGUMENT_4,
            ARGUMENT_5
        ],
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_2450,
        crate::forms::entry_conditions::initialize_data_construct(e, crate::word_as(this))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2_2]);
    this
}

// Typed from 0059a720
pub fn tes_caravan_card_save(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const FIELD_5C: u32 = 0x5c;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const OFFSET_68: u32 = 0x68;
    const CHUNK_MICO: u32 = 0x4f43_494d;
    const OFFSET_80: u32 = 0x80;
    const FIELD_8C: u32 = 0x8c;
    const CHUNK_TX00: u32 = 0x3030_5854;
    const CHUNK_TX01: u32 = 0x3130_5854;
    const FIELD_B8: u32 = 0xb8;
    const CHUNK_INTV: u32 = 0x5654_4e49;
    const FIELD_B4: u32 = 0xb4;
    let at = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(at + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(at + FIELD_3C),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT),
            crate::word_as(CHUNK_MODS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(at + FIELD_5C),
            crate::word_as(CHUNK_ICON)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a240,
        crate::forms::methods::bgs_message_icon_save(
            e,
            crate::word_as(at + OFFSET_68),
            crate::word_as(CHUNK_MICO)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(at + OFFSET_80))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b560,
        crate::forms::methods::bgs_pickup_putdown_sounds_save(e, crate::word_as(at + FIELD_8C))
    );
    let texture = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_d100,
        crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(texture),
            crate::word_as(CHUNK_TX00)
        )
    );
    let texture = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_3650,
        crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(this))
    )
    .addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(texture),
            crate::word_as(CHUNK_TX01)
        )
    );
    let value = e.mem.u32(at + FIELD_B8);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_INTV), crate::word_as(value))
    );
    let value = e.mem.u32(at + FIELD_B4);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_INTV), crate::word_as(value))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e00,
        crate::forms::tesform::save_data(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0059adb0
pub fn tescaravan_invoke_forward_target(e: &mut Engine, this: Ptr, argument: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c20,
        crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(argument))
    );
}

// Typed from 0059ae60
pub fn tescaravan_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_68: u32 = 0x68;
    const OFFSET_78: u32 = 0x78;
    const OFFSET_80: u32 = 0x80;
    const VTABLE: u32 = 0x0103_49b4;
    const VTABLE_2: u32 = 0x0103_499c;
    const VTABLE_3: u32 = 0x0103_4978;
    const VTABLE_4: u32 = 0x0103_4958;
    const VTABLE_5: u32 = 0x0103_4944;
    const VTABLE_6: u32 = 0x0103_4924;
    const VTABLE_7: u32 = 0x0103_4910;
    const FIELD_8C: u32 = 0x8c;
    const ARGUMENT_2: u32 = 0x20;
    const ARGUMENT_3: u32 = 2;
    const ARGUMENT_4: u32 = 0x0048_a3d0;
    const ARGUMENT_5: u32 = 0x0048_a490;
    const ARGUMENT_2_2: u32 = 0x74;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + OFFSET_68))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + OFFSET_78))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(base + OFFSET_80)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_5C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_68, VTABLE_5);
    e.mem.set_u32(base + OFFSET_78, VTABLE_6);
    e.mem.set_u32(base + OFFSET_80, VTABLE_7);
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_8C,
            ARGUMENT_2,
            ARGUMENT_3,
            ARGUMENT_4,
            ARGUMENT_5
        ],
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_b120,
        crate::forms::entry_conditions::tes_caravan_money_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 0059b850
pub fn save_game_invoke_field_78(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_78: u32 = 0x78;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4c20,
        crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9e0,
        crate::forms::methods::tes_value_form_save_game(
            e,
            crate::word_as(this.addr() + OFFSET_78),
            crate::word_as(buffer)
        )
    );
}

// Typed from 0059b880
pub fn create_form_of_type_construct_29(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0103_4b4c;
    const VTABLE_2: u32 = 0x0103_4b38;
    const ARGUMENT_2: u32 = 0x75;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_b9f0,
        crate::forms::methods::tes_caravan_deck_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 0059b9c0
pub fn tes_caravan_deck_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_24: u32 = 0x24;
    const OFFSET_28: u32 = 0x28;
    const ARGUMENT_3: u32 = 4;
    let base = this.addr();
    let list = e.mem.u32(base + OFFSET_24);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + OFFSET_28),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 005a66e0
pub fn tesloadscreen_tesloadscreen(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const VTABLE: u32 = 0x0103_66cc;
    const VTABLE_2: u32 = 0x0103_66ac;
    const VTABLE_3: u32 = 0x0103_6694;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_38: u32 = 0x38;
    const ARGUMENT_2: u32 = 0x4b;
    const OFFSET_34: u32 = 0x34;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + OFFSET_24))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_2C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + OFFSET_38))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
    e.mem.set_u32(base + OFFSET_34, 0);
    this
}

// Typed from 005a68b0
pub fn tesloadscreen_invoke_start_form(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005e2b70
pub fn tessound_tessound(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0104_4ffc;
    const VTABLE_2: u32 = 0x0104_4fe4;
    const FIELD_3C: u32 = 0x3c;
    const ARGUMENT_2: u32 = 0xd;
    const OFFSET_68: u32 = 0x68;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f6f0,
        crate::forms::object::bound_anim_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_12d0,
        crate::forms::fallout_shared::construct_music_component(
            e,
            crate::word_as(base + OFFSET_30)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + FIELD_3C))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u8(base + OFFSET_68, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_2ef0,
        crate::forms::lifecycle::tessound_initialize_field_48(e, crate::word_as(this))
    );
    this
}

// Typed from 005e2c10
pub fn tessound_test_string_set(e: &mut Engine, this: Ptr, text: Ptr) -> bool {
    const FIELD_3C: u32 = 0x3c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr() + FIELD_3C),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
    true
}

// Typed from 005e2ca0
pub fn tes_sound_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0104_4ffc;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0104_4fe4;
    const FIELD_3C: u32 = 0x3c;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f740,
        crate::forms::object::bound_anim_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 005e2ef0
pub fn tessound_initialize_field_48(e: &mut Engine, this: Ptr) {
    const OFFSET_48: u32 = 0x48;
    const OFFSET_45: u32 = 0x45;
    const OFFSET_44: u32 = 0x44;
    const OFFSET_46: u32 = 0x46;
    const FIELD_4C: u32 = 0x4c;
    const OFFSET_47: u32 = 0x47;
    const FIELD_4E: u32 = 0x4e;
    const OFFSET_50: u32 = 0x50;
    const VALUE: u16 = 0x64;
    const OFFSET_52: u32 = 0x52;
    const VALUE_2: u16 = 0x32;
    const OFFSET_54: u32 = 0x54;
    const VALUE_3: u16 = 0x14;
    const OFFSET_56: u32 = 0x56;
    const VALUE_4: u16 = 5;
    const OFFSET_58: u32 = 0x58;
    const FIELD_5A: u32 = 0x5a;
    const VALUE_5: u16 = 0x50;
    const OFFSET_60: u32 = 0x60;
    const OFFSET_64: u32 = 0x64;
    const FIELD_5C: u32 = 0x5c;
    const VALUE_6: u32 = 0x80;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_48, 0);
    e.mem.set_u8(base + OFFSET_45, 0);
    e.mem.set_u8(base + OFFSET_44, 0);
    e.mem.set_u8(base + OFFSET_46, 0);
    e.mem.set_u16(base + FIELD_4C, 0);
    e.mem.set_u8(base + OFFSET_47, 0);
    e.mem.set_u16(base + FIELD_4E, 0);
    e.mem.set_u16(base + OFFSET_50, VALUE);
    e.mem.set_u16(base + OFFSET_52, VALUE_2);
    e.mem.set_u16(base + OFFSET_54, VALUE_3);
    e.mem.set_u16(base + OFFSET_56, VALUE_4);
    e.mem.set_u16(base + OFFSET_58, 0);
    e.mem.set_u16(base + FIELD_5A, VALUE_5);
    e.mem.set_u32(base + OFFSET_60, 0);
    e.mem.set_u32(base + OFFSET_64, 0);
    e.mem.set_u32(base + FIELD_5C, VALUE_6);
}

// Typed from 005e3510
pub fn tessound_invoke_swap_u32(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_A: u32 = 0xa;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(
            e,
            crate::word_as(base.wrapping_add(OFFSET_4)),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7a90,
        crate::magic::effect_setting::swap_half(
            e,
            crate::word_as(base.wrapping_add(OFFSET_8)),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7a90,
        crate::magic::effect_setting::swap_half(
            e,
            crate::word_as(base.wrapping_add(FIELD_A)),
            0u32
        )
    );
}

// Typed from 005e63f0
pub fn bgsentrypointfunction_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ONE_VALUE_VTABLE: u32 = 0x0104_62c0;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6420,
        crate::forms::fields::bgsentrypointfunction_write_function_data_vtable_1(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), ONE_VALUE_VTABLE);
    e.mem.set_f32(this.addr() + OFFSET_4, 0.0);
    this
}

// Typed from 005e64b0
pub fn bgsentrypointfunction_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const TWO_VALUE_VTABLE: u32 = 0x0104_6300;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6420,
        crate::forms::fields::bgsentrypointfunction_write_function_data_vtable_1(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), TWO_VALUE_VTABLE);
    e.mem.set_f32(this.addr() + OFFSET_4, 0.0);
    e.mem.set_f32(this.addr() + OFFSET_8, 0.0);
    this
}

// Typed from 005e6510
pub fn bgsentrypointfunction_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const LEVELED_LIST_VTABLE: u32 = 0x0104_6320;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6420,
        crate::forms::fields::bgsentrypointfunction_write_function_data_vtable_1(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), LEVELED_LIST_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    this
}

// Typed from 005e6c30
pub fn bgsentrypointfunction_clear(e: &mut Engine, this: Ptr) {
    const FIELD_5C: u32 = 0x5c;
    const OFFSET_8: u32 = 8;
    e.mem.set_u16(this.addr() + FIELD_5C, 0);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this.addr() + OFFSET_8), false); words this.addr() + OFFSET_8, 0u32);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(this.addr() + OFFSET_8))
    );
}

// Typed from 005e9530
pub fn bgsperk_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PERK_ENTRY_VTABLE: u32 = 0x0104_6b48;
    const OFFSET_4: u32 = 4;
    const OFFSET_5: u32 = 5;
    e.mem.set_u32(this.addr(), PERK_ENTRY_VTABLE);
    e.mem.set_u8(this.addr() + OFFSET_4, 0);
    e.mem.set_u8(this.addr() + OFFSET_5, 0);
    this
}

// Typed from 005e95b0
pub fn bgs_perk_entry_copy(e: &mut Engine, this: Ptr, other: Ptr) {
    const OFFSET_4: u32 = 4;
    const OFFSET_5: u32 = 5;
    let rank = e.mem.u8(other.addr() + OFFSET_4);
    e.mem.set_u8(this.addr() + OFFSET_4, rank);
    let priority = e.mem.u8(other.addr() + OFFSET_5);
    e.mem.set_u8(this.addr() + OFFSET_5, priority);
}

// Typed from 005e96b0
pub fn bgsperk_initialize_field_1(e: &mut Engine, this: Ptr, header: Ptr) {
    const OFFSET_1: u32 = 1;
    const OFFSET_4: u32 = 4;
    const OFFSET_2: u32 = 2;
    const OFFSET_5: u32 = 5;
    let first = e.mem.u8(header.addr() + OFFSET_1);
    e.mem.set_u8(this.addr() + OFFSET_4, first);
    let second = e.mem.u8(header.addr() + OFFSET_2);
    e.mem.set_u8(this.addr() + OFFSET_5, second);
}

// Typed from 005eaab0
pub fn bgsperk_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const VTABLE: u32 = 0x0104_6ec4;
    const VTABLE_2: u32 = 0x0104_6eac;
    const VTABLE_3: u32 = 0x0104_6e94;
    const VTABLE_4: u32 = 0x0104_6e74;
    const OFFSET_40: u32 = 0x40;
    const OFFSET_48: u32 = 0x48;
    const ARGUMENT_2: u32 = 0x56;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + OFFSET_24))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_2C))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.mem.set_u32(base + FIELD_2C, VTABLE_4);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(base + OFFSET_40))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + OFFSET_48))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ac70,
        crate::forms::lifecycle::bgsperk_initialize_field_38(e, crate::word_as(this))
    );
    this
}

// Typed from 005eac70
pub fn bgsperk_initialize_field_38(e: &mut Engine, this: Ptr) {
    const OFFSET_38: u32 = 0x38;
    const OFFSET_39: u32 = 0x39;
    const FIELD_3A: u32 = 0x3a;
    const FIELD_3B: u32 = 0x3b;
    const FIELD_3C: u32 = 0x3c;
    let base = this.addr();
    e.mem.set_u8(base + OFFSET_38, 0);
    e.mem.set_u8(base + OFFSET_39, 0);
    e.mem.set_u8(base + FIELD_3A, 1);
    e.mem.set_u8(base + FIELD_3B, 1);
    e.mem.set_u8(base + FIELD_3C, 0);
}

// Typed from 005ec140
pub fn bgsquestobjective_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0104_7088;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005e_c1f0,
        crate::dispatch::forward::bgsquestobjective_forward(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + OFFSET_14))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.addr() + OFFSET_8))
    );
}

// Typed from 005ec1b0
pub fn bgsquestobjective_construct(e: &mut Engine, this: Ptr) {
    const I_INDEX: u32 = 4;
    const C_DISPLAY_TEXT: u32 = 8;
    const EMPTY_STRING: u32 = 0x0101_1584;
    const B_INITIALIZED: u32 = 0x1c;
    const E_STATE: u32 = 0x20;
    const P_OWNER_QUEST: u32 = 0x10;
    e.mem.set_u32(this.addr() + I_INDEX, 0);
    let text = this.byte_add(C_DISPLAY_TEXT);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(text),
            crate::word_as(EMPTY_STRING)
        )
    );
    e.mem.set_u8(this.addr() + B_INITIALIZED, 0);
    e.mem.set_u32(this.addr() + E_STATE, 0);
    e.mem.set_u32(this.addr() + P_OWNER_QUEST, 0);
}

// Typed from 005ec310
pub fn bgsquestobjective_query_string_length(e: &mut Engine, this: Ptr) -> u32 {
    const C_DISPLAY_TEXT: u32 = 8;
    let text = this.byte_add(C_DISPLAY_TEXT);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(text))
    )
}

// Typed from 005ec440
pub fn bgsquestobjective_call_member_string_set(e: &mut Engine, this: Ptr, text: u32) {
    const C_DISPLAY_TEXT: u32 = 8;
    let string = this.byte_add(C_DISPLAY_TEXT);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(string),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
}

// Typed from 005ed680
pub fn create_form_of_type_construct_30(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0104_70ec;
    const VTABLE_2: u32 = 0x0104_70c4;
    const OFFSET_40: u32 = 0x40;
    const OFFSET_90: u32 = 0x90;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_F4: u32 = 0xf4;
    const OFFSET_118: u32 = 0x118;
    const ARGUMENT_2: u32 = 0x63;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_d760,
        crate::forms::operations::construct_6(e, crate::word_as(base + OFFSET_40))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_d850,
        crate::forms::operations::construct_7(e, crate::word_as(base + OFFSET_90))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_d910,
        crate::forms::lifecycle::construct_13(e, crate::word_as(base + FIELD_D0))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_d980,
        crate::forms::lifecycle::construct_14(e, crate::word_as(base + FIELD_F4))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_d9f0,
        crate::forms::operations::construct_8(e, crate::word_as(base + OFFSET_118))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_dd00,
        crate::forms::ragdoll::reset(e, crate::word_as(this))
    );
    this
}

// Typed from 005ed910
pub fn construct_13(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_14: u32 = 0x14;
    e.mem.set_u8(this.addr(), 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ede0,
        crate::forms::unplaced_a_005::recipes_ragdoll::string_array_construct(
            e,
            crate::word_as(this.addr() + OFFSET_4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_f1a0,
        crate::forms::operations::bgsragdoll_construct(e, crate::word_as(this.addr() + OFFSET_14))
    );
    this
}

// Typed from 005ed980
pub fn construct_14(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_14: u32 = 0x14;
    e.mem.set_u8(this.addr(), 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ede0,
        crate::forms::unplaced_a_005::recipes_ragdoll::string_array_construct(
            e,
            crate::word_as(this.addr() + OFFSET_4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_f380,
        crate::forms::operations::bgsragdoll_construct_2(
            e,
            crate::word_as(this.addr() + OFFSET_14)
        )
    );
    this
}

// Typed from 005edb10
pub fn destruct_22(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    const OFFSET_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_eff0,
        crate::forms::unplaced_a_005::recipes_ragdoll::leg_array_destruct(
            e,
            crate::word_as(this.addr() + OFFSET_30)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ee10,
        crate::forms::unplaced_a_005::recipes_ragdoll::string_array_destruct(
            e,
            crate::word_as(this.addr() + OFFSET_20)
        )
    );
}

// Typed from 005edb70
pub fn destruct_23(e: &mut Engine, this: Ptr) {
    const OFFSET_14: u32 = 0x14;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_f1d0,
        crate::forms::lifecycle::bgsragdoll_destruct(e, crate::word_as(this.addr() + OFFSET_14))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ee10,
        crate::forms::unplaced_a_005::recipes_ragdoll::string_array_destruct(
            e,
            crate::word_as(this.addr() + OFFSET_4)
        )
    );
}

// Typed from 005edbd0
pub fn destruct_24(e: &mut Engine, this: Ptr) {
    const OFFSET_14: u32 = 0x14;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_f3b0,
        crate::forms::lifecycle::bgsragdoll_destruct_2(e, crate::word_as(this.addr() + OFFSET_14))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ee10,
        crate::forms::unplaced_a_005::recipes_ragdoll::string_array_destruct(
            e,
            crate::word_as(this.addr() + OFFSET_4)
        )
    );
}

// Typed from 005ef1d0
pub fn bgsragdoll_destruct(e: &mut Engine, this: Ptr) {
    const LOOK_IK_ARRAY_VTABLE: u32 = 0x0104_730c;
    e.mem.set_u32(this.addr(), LOOK_IK_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 005ef3b0
pub fn bgsragdoll_destruct_2(e: &mut Engine, this: Ptr) {
    const GRAB_IK_ARRAY_VTABLE: u32 = 0x0104_7320;
    e.mem.set_u32(this.addr(), GRAB_IK_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 005effc0
pub fn bgsvoicetype_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0104_733c;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT_2: u32 = 0x5d;
    const OFFSET_18: u32 = 0x18;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + FIELD_1C))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u8(base + OFFSET_18, 0);
    this
}

// Typed from 005f5780
pub fn invoke_field_6c(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_6C: u32 = 0x6c;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_70: u32 = 0x70;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_6C),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_70),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
}

// Typed from 005f57c0
pub fn invoke_field_6c_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_6C: u32 = 0x6c;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_70: u32 = 0x70;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_6C),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_70),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 005f6610
pub fn create_form_of_type_construct_31(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_38: u32 = 0x38;
    const VTABLE: u32 = 0x0104_8bb4;
    const VTABLE_2: u32 = 0x0104_8ba0;
    const VTABLE_3: u32 = 0x0104_8b88;
    const VTABLE_4: u32 = 0x0104_8b68;
    const VTABLE_5: u32 = 0x0104_8b54;
    const ARGUMENT_2: u32 = 7;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + OFFSET_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + FIELD_2C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_ff70,
        crate::forms::component_members::construct_attributes(e, crate::word_as(base + OFFSET_38))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.mem.set_u32(base + FIELD_2C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_38, VTABLE_5);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_67c0,
        crate::forms::actor_forms::invoke_memset(e, crate::word_as(this))
    );
    this
}

// Typed from 005f6710
pub fn tes_form_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0104_8bb4;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0104_8ba0;
    const OFFSET_24: u32 = 0x24;
    const VTABLE_3: u32 = 0x0104_8b88;
    const FIELD_2C: u32 = 0x2c;
    const VTABLE_4: u32 = 0x0104_8b68;
    const OFFSET_38: u32 = 0x38;
    const VTABLE_5: u32 = 0x0104_8b54;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.mem.set_u32(base + FIELD_2C, VTABLE_4);
    e.mem.set_u32(base + OFFSET_38, VTABLE_5);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_ffa0,
        crate::forms::component_members::destruct_attributes(e, crate::word_as(base + OFFSET_38))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(e, crate::word_as(base + FIELD_2C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005f90c0
pub fn tescreature_test_form_flags_test(e: &mut Engine, this: Ptr) -> bool {
    const FLAGS_OBJECT_OFFSET_30: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x0100_0000;
    let flags_object = this.addr().wrapping_add(FLAGS_OBJECT_OFFSET_30);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(flags_object),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 005f90e0
pub fn tescreature_test_form_flags_test_2(e: &mut Engine, this: Ptr) -> bool {
    const FLAGS_OBJECT_OFFSET_30: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x0200_0000;
    let flags_object = this.addr().wrapping_add(FLAGS_OBJECT_OFFSET_30);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(flags_object),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 005fc050
pub fn teseyes_teseyes(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const VTABLE: u32 = 0x0104_973c;
    const VTABLE_2: u32 = 0x0104_9724;
    const VTABLE_3: u32 = 0x0104_9704;
    const ARGUMENT_2: u32 = 0xb;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + OFFSET_24))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_c1b0,
        crate::forms::fields::teseyes_write_u8_at_30(e, crate::word_as(this))
    );
    this
}

// Typed from 005fc120
pub fn tes_form_destruct_4(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0104_973c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0104_9724;
    const OFFSET_24: u32 = 0x24;
    const VTABLE_3: u32 = 0x0104_9704;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(e, crate::word_as(base + OFFSET_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005fc680
pub fn create_form_of_type_construct_32(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const VTABLE: u32 = 0x0104_98dc;
    const VTABLE_2: u32 = 0x0104_98c8;
    const VTABLE_3: u32 = 0x0104_98b4;
    const FIELD_3C: u32 = 0x3c;
    const ARGUMENT_2: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ba00,
        crate::forms::component_parts::reaction_form_construct(e, crate::word_as(base + OFFSET_24))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_c800,
        crate::forms::lifecycle::tes_faction_update_field_44(e, crate::word_as(this))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    this
}

// Typed from 005fc760
pub fn tes_full_name_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0104_98dc;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0104_98c8;
    const OFFSET_24: u32 = 0x24;
    const VTABLE_3: u32 = 0x0104_98b4;
    const FIELD_3C: u32 = 0x3c;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005f_c840,
        crate::dispatch::forward::forward_9(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ba70,
        crate::forms::component_parts::reaction_form_destruct(e, crate::word_as(base + OFFSET_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005fc800
pub fn tes_faction_update_field_44(e: &mut Engine, this: Ptr) {
    const OFFSET_44: u32 = 0x44;
    const OFFSET_48: u32 = 0x48;
    const OFFSET_38: u32 = 0x38;
    const OFFSET_34: u32 = 0x34;
    const ARGUMENT_3: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_44, 0);
    e.mem.set_u32(base + OFFSET_48, 0);
    e.mem.set_u32(base + OFFSET_38, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + OFFSET_34),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 005fc900
pub fn bs_string_t_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_10: u32 = 0x10;
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(e, crate::word_as(this.addr() + OFFSET_10))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.addr() + OFFSET_8))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 005fcf10
pub fn construct_15(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.addr() + OFFSET_8)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(
            e,
            crate::word_as(this.addr() + OFFSET_10)
        )
    );
    this
}

// Typed from 005fd660
pub fn tesfaction_invoke_form(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const OFFSET_24: u32 = 0x24;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_c930,
        crate::forms::reaction_io::resolve_loaded(
            e,
            Ptr::new(this.addr() + OFFSET_24),
            first,
            second
        )
    );
}

// Typed from 005fd7d0
pub fn tesfaction_invoke_form_2(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_24: u32 = 0x24;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(value))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cb40,
        crate::forms::component_parts::resolve_form_list(
            e,
            crate::word_as(this.addr() + OFFSET_24),
            crate::word_as(value)
        )
    );
}

// Typed from 005fdaa0
pub fn create_form_of_type_construct_33(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE: u32 = 0x0104_9b9c;
    const VTABLE_2: u32 = 0x0104_9b88;
    const VTABLE_3: u32 = 0x0104_9b64;
    const VTABLE_4: u32 = 0x0104_9b44;
    const ARGUMENT_2: u32 = 0xa;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + OFFSET_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + FIELD_3C))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.mem.set_u32(base + FIELD_3C, VTABLE_4);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_dc30,
        crate::forms::fields::write_u8_at_48(e, crate::word_as(this))
    );
    this
}

// Typed from 005fdb90
pub fn tes_hair_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0104_9b9c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0104_9b88;
    const OFFSET_24: u32 = 0x24;
    const VTABLE_3: u32 = 0x0104_9b64;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_4: u32 = 0x0104_9b44;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.mem.set_u32(base + FIELD_3C, VTABLE_4);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(base + OFFSET_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005fe040
pub fn create_form_of_type_construct_34(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0104_9d0c;
    const VTABLE_2: u32 = 0x0104_9ce8;
    const OFFSET_30: u32 = 0x30;
    const FIELD_4C: u32 = 0x4c;
    const ARGUMENT_2: u32 = 0x48;
    const OFFSET_40: u32 = 0x40;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_e160,
        crate::forms::lifecycle::tes_model_anim_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + FIELD_4C))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u32(base + OFFSET_40, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_e3b0,
        crate::forms::lifecycle::initialize_field_38(e, crate::word_as(this))
    );
    this
}

// Typed from 005fe160
pub fn tes_model_anim_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const MODEL_ANIM_VTABLE: u32 = 0x0104_9e48;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), MODEL_ANIM_VTABLE);
    this
}

// Typed from 005fe3b0
pub fn initialize_field_38(e: &mut Engine, this: Ptr) {
    const OFFSET_38: u32 = 0x38;
    const VALUE: u8 = 7;
    const OFFSET_39: u32 = 0x39;
    const FIELD_3A: u32 = 0x3a;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_3E: u32 = 0x3e;
    const OFFSET_44: u32 = 0x44;
    const OFFSET_48: u32 = 0x48;
    let base = this.addr();
    e.mem.set_u8(base + OFFSET_38, VALUE);
    e.mem.set_u8(base + OFFSET_39, 0);
    e.mem.set_u8(base + FIELD_3A, 0);
    e.mem.set_u16(base + FIELD_3C, 0);
    e.mem.set_u8(base + FIELD_3E, 0);
    e.mem.set_u32(base + OFFSET_44, 0);
    e.mem.set_u32(base + OFFSET_48, 0);
}

// Typed from 005ff890
pub fn idle_anim_root_construct(e: &mut Engine, this: Ptr, path: Ptr) -> Ptr {
    const ROOT_LOOSE_IDLE_ARRAY: u32 = 0x18;
    const ROOT_IDLE_DIR: u32 = 0x30;
    const ROOT_KF_FILE_LISTS: u32 = 0x38;
    const ARGUMENT_3: u32 = 0x30;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_b3f0,
        crate::forms::lifecycle::ni_form_array_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_b3f0,
        crate::forms::lifecycle::ni_form_array_construct(
            e,
            crate::word_as(base + ROOT_LOOSE_IDLE_ARRAY)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + ROOT_IDLE_DIR))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(base + ROOT_IDLE_DIR),
            crate::word_as(path),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_4280,
        crate::dispatch::unplaced_b_g2::large_array_set_size(e, crate::word_as(this), 1u32)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0ab0, crate::forms::unplaced_a_006::set_word_14(e, crate::word_as(this), crate::word_as(1u32)); registers this, 1u32);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_4280,
        crate::dispatch::unplaced_b_g2::large_array_set_size(
            e,
            crate::word_as(base + ROOT_LOOSE_IDLE_ARRAY),
            1u32
        )
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0ab0, crate::forms::unplaced_a_006::set_word_14(e, crate::word_as(base + ROOT_LOOSE_IDLE_ARRAY), crate::word_as(1u32)); registers base + ROOT_LOOSE_IDLE_ARRAY, 1u32);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + ROOT_KF_FILE_LISTS),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 005fffc0
pub fn idle_anim_root_destruct(e: &mut Engine, this: Ptr) {
    const ROOT_IDLE_DIR: u32 = 0x30;
    const ROOT_LOOSE_IDLE_ARRAY: u32 = 0x18;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + ROOT_IDLE_DIR))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0058_b450,
        crate::dispatch::forward::forward_7(e, crate::word_as(base + ROOT_LOOSE_IDLE_ARRAY))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0058_b450,
        crate::dispatch::forward::forward_7(e, crate::word_as(this))
    );
}

// Typed from 00600ad0
pub fn ni_t_string_map_copy_construct(e: &mut Engine, this: Ptr, size: u32, copy: u8) -> Ptr {
    const ROOT_MAP_VTABLE: u32 = 0x0104_a040;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0fd0, crate::forms::operations::ni_t_string_template_map_copy_construct(e, crate::word_as(this), crate::word_as(size), crate::word_as(u32::from(copy))); words this, size, u32::from(copy));
    e.mem.set_u32(this.addr(), ROOT_MAP_VTABLE);
    this
}

// Typed from 00600d10
pub fn ni_t_array_construct(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const IDLE_FORM_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0104_a068;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_1000, crate::forms::methods::construct_4(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem.set_u32(this.addr(), IDLE_FORM_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 00600eb0
pub fn tesidlemanager_destruct(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_BASE_VTABLE: u32 = 0x0104_a0b0;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), NI_T_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 00603bb0
pub fn tesnpc_invoke_field_1c4(e: &mut Engine, this: Ptr) {
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_1C8: u32 = 0x1c8;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_1C4),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_1C8),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 0060b9b0
pub fn tesnpc_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_NI_T_ARRAY: u32 = 0x0104_aae0;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE_NI_T_ARRAY);
    let buffer = e.mem.u32(this.addr() + M_P_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(buffer))
    );
}

// Typed from 0060bac0
pub fn tesnpc_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE_BS_SIMPLE_ARRAY: u32 = 0x0104_ab04;
    e.mem.set_u32(this.addr(), VTABLE_BS_SIMPLE_ARRAY);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0060bdd0
pub fn tesnpc_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_BS_SIMPLE_ARRAY: u32 = 0x0104_ab04;
    e.mem.set_u32(this.addr(), VTABLE_BS_SIMPLE_ARRAY);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00613850
pub fn tesrace_invoke_hair_list(e: &mut Engine, this: Ptr) {
    let list = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
}

// Typed from 00613950
pub fn tesrace_invoke_eye_list(e: &mut Engine, this: Ptr) {
    let list = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_3650,
        crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(this))
    )
    .addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
}

// Typed from 006153c0
pub fn create_form_of_type_construct_35(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_24: u32 = 0x24;
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0104_ba24;
    const VTABLE_2: u32 = 0x0104_ba0c;
    const VTABLE_3: u32 = 0x0104_b9ec;
    const VTABLE_4: u32 = 0x0104_b9d8;
    const ARGUMENT_2: u32 = 0x68;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + OFFSET_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + OFFSET_30))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.mem.set_u32(base + OFFSET_30, VTABLE_4);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_5560,
        crate::forms::entry_conditions::construct_2(e, crate::word_as(this))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    this
}

// Typed from 006154b0
pub fn tes_reputation_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0104_ba24;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0104_ba0c;
    const OFFSET_24: u32 = 0x24;
    const VTABLE_3: u32 = 0x0104_b9ec;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_4: u32 = 0x0104_b9d8;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.mem.set_u32(base + OFFSET_30, VTABLE_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a1a0,
        crate::forms::lifecycle::bgs_message_icon_destruct(e, crate::word_as(base + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(base + OFFSET_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00615720
pub fn interface_initialize_globals(e: &mut Engine) {
    const GLOBAL: u32 = 0x0119_a0bc;
    let result = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3fa0,
        crate::interface::interface_cpp::interface_get_message_menu_result(e)
    );
    e.mem.set_u8(GLOBAL, result);
}

// Typed from 00616640
pub fn tesreputation_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4c50, crate::forms::tesform::load_game(e, crate::word_as(this), crate::word_as(first), crate::word_as(second)); registers this, first, second).u32()
}

// Typed from 00616d70
pub fn response_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const I_EMOTION_VALUE: u32 = 4;
    const DEFAULT_EMOTION_VALUE: u32 = 0x32;
    const P_CONVERSATION_TOPIC: u32 = 8;
    const UC_RESPONSE_ID: u32 = 0xc;
    const P_VOICE_SOUND: u32 = 0x10;
    const B_USE_EMOTION: u32 = 0x14;
    e.mem.set_u32(this.addr(), 0);
    e.mem
        .set_u32(this.addr() + I_EMOTION_VALUE, DEFAULT_EMOTION_VALUE);
    e.mem.set_u32(this.addr() + P_CONVERSATION_TOPIC, 0);
    e.mem.set_u8(this.addr() + UC_RESPONSE_ID, 0);
    e.mem.set_u32(this.addr() + P_VOICE_SOUND, 0);
    e.mem.set_u8(this.addr() + B_USE_EMOTION, 1);
    this
}

// Typed from 00617da0
pub fn create_form_of_type_construct_36(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_20: u32 = 0x20;
    const VTABLE: u32 = 0x0104_cc0c;
    const VTABLE_2: u32 = 0x0104_cbf4;
    const VTABLE_3: u32 = 0x0104_cbd4;
    const OFFSET_40: u32 = 0x40;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_4: u32 = 0x0048_2c50;
    const ARGUMENT_2_2: u32 = 0xf;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(base + OFFSET_20))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_20, VTABLE_3);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(base + OFFSET_40),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_2_2]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0061_7e80,
        crate::dispatch::forward::forward_10(e, crate::word_as(this))
    );
    this
}

// Typed from 00617f40
pub fn tes_form_destruct_5(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0104_cc0c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0104_cbf4;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_3: u32 = 0x0104_cbd4;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_20, VTABLE_3);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(e, crate::word_as(base + OFFSET_20))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00618580
pub fn tes_form_construct(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const VTABLE: u32 = 0x0104_d19c;
    const VTABLE_2: u32 = 0x0104_d188;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_34: u32 = 0x34;
    const OFFSET_40: u32 = 0x40;
    const OFFSET_24: u32 = 0x24;
    const ARGUMENT_3: u32 = 2;
    const FIELD_3C: u32 = 0x3c;
    const GLOBAL: u32 = 0x0101_b268;
    const OFFSET_28: u32 = 0x28;
    const ARGUMENT_2: u32 = 0x45;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + OFFSET_18))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_2C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + OFFSET_34))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + OFFSET_40))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + OFFSET_24),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_u32(base + FIELD_3C, 0);
    let value = engine_core::x87::x87_quiet(e.mem.f32(GLOBAL));
    e.mem.set_f32(base + OFFSET_28, value);
    e.mem.set_u8(base + OFFSET_24, crate::crt::low_byte(flag));
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    this
}

// Typed from 00618960
pub fn tes_form_start_form_4(e: &mut Engine, this: Ptr) {
    const FIELD_3C: u32 = 0x3c;
    const SIG_XIDX: u32 = 0x5844_4958;
    const LAST_LOADED_TOPIC: u32 = 0x011c_beb0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    let index = e.mem.u32(this.addr() + FIELD_3C);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(SIG_XIDX), crate::word_as(index))
    );
    e.mem.set_u32(LAST_LOADED_TOPIC, this.addr());
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0061bef0
pub fn testopic_construct(e: &mut Engine, this: Ptr, size: u32, grow: u32) -> Ptr {
    const VTABLE: u32 = 0x0104_d450;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_c120,
        crate::forms::methods::construct_6(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(grow)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 0061bf20
pub fn testopic_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0104_d458;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3f40,
        crate::pathing::search::init_nodes(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0061c190
pub fn testopicinfo_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_10: u32 = 0x10;
    const OFFSET_8: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_c330,
        crate::forms::lifecycle::invoke_field_8(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + OFFSET_10))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + OFFSET_8))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this))
    );
}

// Typed from 0061c330
pub fn invoke_field_8(e: &mut Engine, this: Ptr) {
    const OFFSET_8: u32 = 8;
    const OFFSET_10: u32 = 0x10;
    let base = this.addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base + OFFSET_8))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base + OFFSET_10))
    );
}

// Typed from 0061ce40
pub fn testopicinfo_query_list_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    const OFFSET_10: u32 = 0x10;
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + OFFSET_8))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + OFFSET_10))
    );
    this
}

// Typed from 0061f150
pub fn tes_topic_info_add_topic_list(e: &mut Engine, this: Ptr) {
    const PLAYER: u32 = 0x011d_ea3c;
    let list = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(this))
    )
    .addr();
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_27b0,
        crate::ai::player_character_p2::fn_009527b0(
            e,
            crate::word_as(player),
            crate::word_as(list)
        )
    );
}

// Typed from 006444e0
pub fn construct_16(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u32(base, first);
    e.mem.set_u32(base.wrapping_add(OFFSET_4), second);
    e.mem.set_u32(base.wrapping_add(OFFSET_8), third);
    e.mem.set_u32(base.wrapping_add(FIELD_C), fourth);
    this
}

// Typed from 00666050
pub fn ni_t_pointer_map_unsigned_int_change_data_p_delete_item(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
) {
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(item.addr() + OFFSET_8, 0);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cee0,
        crate::game_update::tes_settings::free_node(
            e,
            crate::word_as(this.byte_add(FIELD_C)),
            crate::word_as(item)
        )
    );
}

// Typed from 00670760
pub fn invoke_field_6(e: &mut Engine, this: Ptr) {
    const OFFSET_6: u32 = 6;
    const OFFSET_8: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(base), 0u32)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7a90,
        crate::magic::effect_setting::swap_half(e, crate::word_as(base + OFFSET_6), 0u32)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7a90,
        crate::magic::effect_setting::swap_half(e, crate::word_as(base + OFFSET_8), 0u32)
    );
}

// Typed from 0067bc60
pub fn tes_package_data_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const TES_ESCORT_PACKAGE_DATA_VTABLE: u32 = 0x0106_8960;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_ad20,
        crate::forms::package_data::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), TES_ESCORT_PACKAGE_DATA_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    let value = e.mem.u32(source.addr());
    e.mem.set_u32(this.addr() + OFFSET_8, value);
    this
}

// Typed from 0067c5e0
pub fn tes_patrol_package_data_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_4: u32 = 4;
    const OFFSET_5: u32 = 5;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_4),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_5),
            1u32,
            0u32
        )
    );
}

// Typed from 0067c620
pub fn tes_patrol_package_data_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_4: u32 = 4;
    const OFFSET_5: u32 = 5;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_4),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_5),
            1u32
        )
    );
}

// Typed from 0067c650
pub fn packagedatapatrol_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_da40,
        crate::forms::package_data::event_action_construct(
            e,
            crate::word_as(this.addr() + OFFSET_4)
        )
    );
    this
}

// Typed from 0067c6c0
pub fn packagedatapatrol_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_2: u32 = 3;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(this.addr() + OFFSET_4),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_e190,
        crate::forms::packageeventaction::package_event_action_init_item(
            e,
            crate::word_as(this.addr() + OFFSET_4),
            crate::word_as(owner)
        )
    );
}

// Typed from 0067d9c0
pub fn packagedatauseweapon_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0106_8a88;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d970,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 0067f030
pub fn package_location_package_location(e: &mut Engine, this: Ptr) -> Ptr {
    const VALUE: i8 = 3;
    const I_RAD: u32 = 4;
    const P_OBJECT: u32 = 8;
    e.mem.set_i8(this.addr(), VALUE);
    e.mem.set_u32(this.addr() + I_RAD, 0);
    e.mem.set_u32(this.addr() + P_OBJECT, 0);
    this
}

// Typed from 0067f3c0
pub fn package_location_set_loc_reference(e: &mut Engine, this: Ptr, reference: Ptr) {
    const P_REF: u32 = 8;
    e.mem.set_i8(this.addr(), 0);
    e.mem.set_u32(this.addr() + P_REF, reference.addr());
}

// Typed from 0067f410
pub fn package_location_set_loc_cell(e: &mut Engine, this: Ptr, cell: Ptr) {
    const P_CELL: u32 = 8;
    e.mem.set_i8(this.addr(), 1);
    e.mem.set_u32(this.addr() + P_CELL, cell.addr());
}

// Typed from 0067f460
pub fn packagelocation_initialize_loc_type_object(e: &mut Engine, this: Ptr, object: Ptr) {
    const LOC_TYPE_OBJECT: i8 = 4;
    const P_OBJECT: u32 = 8;
    e.mem.set_i8(this.addr(), LOC_TYPE_OBJECT);
    e.mem.set_u32(this.addr() + P_OBJECT, object.addr());
}

// Typed from 0067f4b0
pub fn packagelocation_initialize_loc_type_object_type(
    e: &mut Engine,
    this: Ptr,
    object_type: u32,
) {
    const LOC_TYPE_OBJECT_TYPE: i8 = 5;
    const E_OBJ_TYPE: u32 = 8;
    e.mem.set_i8(this.addr(), LOC_TYPE_OBJECT_TYPE);
    e.mem.set_u32(this.addr() + E_OBJ_TYPE, object_type);
}

// Typed from 0076b630
pub fn item_change_item_change_ov3(e: &mut Engine, this: Ptr) -> Ptr {
    const I_NUMBER: u32 = 4;
    const P_CONTAINER_OBJ: u32 = 8;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_i32(this.addr() + I_NUMBER, 0);
    e.mem.set_u32(this.addr() + P_CONTAINER_OBJ, 0);
    this
}

// Typed from 00824340
pub fn weather_entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    this
}

// Typed from 00854ea0
pub fn changes_map_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const HASH_SIZE: u32 = 0x13af;
    const CHANGES_MAP_VTABLE: u32 = 0x0108_04a8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3360,
        crate::forms::operations::tessaveloadgame_destruct(
            e,
            crate::word_as(this),
            crate::word_as(HASH_SIZE)
        )
    );
    e.mem.set_u32(this.addr(), CHANGES_MAP_VTABLE);
    this
}

// Typed from 008552b0
pub fn tessaveloadgame_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const HASH_SIZE: u32 = 0x25;
    const INTERIOR_MAP_VTABLE: u32 = 0x0108_0514;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3390,
        crate::forms::operations::tessaveloadgame_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(HASH_SIZE)
        )
    );
    e.mem.set_u32(this.addr(), INTERIOR_MAP_VTABLE);
    this
}

// Typed from 008553e0
pub fn tessaveloadgame_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const HASH_SIZE: u32 = 0x25;
    const EXTERIOR_MAP_VTABLE: u32 = 0x0108_0534;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_33c0,
        crate::forms::operations::tessaveloadgame_construct_3(
            e,
            crate::word_as(this),
            crate::word_as(HASH_SIZE)
        )
    );
    e.mem.set_u32(this.addr(), EXTERIOR_MAP_VTABLE);
    this
}

// Typed from 00855550
pub fn tessaveloadgame_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const HASH_SIZE: u32 = 0x25;
    const NUMERIC_ID_MAP_VTABLE: u32 = 0x0108_0554;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_33f0,
        crate::forms::operations::tessaveloadgame_construct_4(
            e,
            crate::word_as(this),
            crate::word_as(HASH_SIZE)
        )
    );
    e.mem.set_u32(this.addr(), NUMERIC_ID_MAP_VTABLE);
    this
}

// Typed from 008562c0
pub fn tessaveloadgame_initialize_i_max_size(e: &mut Engine, this: Ptr) -> Ptr {
    const I_MAX_SIZE: u32 = 0xa;
    const I_TOTAL_SIZE: u32 = 4;
    const I_MIN_SIZE: u32 = 8;
    const VALUE: u16 = 0xffff;
    e.mem.set_u16(this.addr() + I_MAX_SIZE, 0);
    e.mem.set_i32(this.addr() + I_TOTAL_SIZE, 0);
    e.mem.set_i32(this.addr(), 0);
    e.mem.set_u16(this.addr() + I_MIN_SIZE, VALUE);
    this
}

// Typed from 00856850
pub fn set_m_c_minor_version(e: &mut Engine, this: Ptr) {
    const M_C_MINOR_VERSION: u32 = 0x75;
    const M_C_CURRENT_VERSION: u32 = 0x80;
    let minor = e.mem.u8(this.addr() + M_C_MINOR_VERSION);
    e.mem.set_u8(this.addr() + M_C_CURRENT_VERSION, minor);
}

// Typed from 00857280
pub fn tessaveloadgame_initialize_i_flags(
    e: &mut Engine,
    this: Ptr,
    form: Ptr,
    flags: u32,
    old_flags: u32,
    version: u8,
) -> Ptr {
    const I_FLAGS: u32 = 4;
    const I_OLD_FLAGS: u32 = 8;
    const C_VERSION: u32 = 0xc;
    e.mem.set_u32(this.addr(), form.addr());
    e.mem.set_u32(this.addr() + I_FLAGS, flags);
    e.mem.set_u32(this.addr() + I_OLD_FLAGS, old_flags);
    e.mem.set_u8(this.addr() + C_VERSION, version);
    this
}

// Typed from 008572c0
pub fn reference_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_72f0,
        crate::forms::methods::tessaveloadgame_construct(
            e,
            crate::word_as(this.byte_add(OFFSET_8))
        )
    );
    this
}

// Typed from 00858aa0
pub fn tessaveloadgame_initialize_i_flags_2(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    form_id: u32,
    flags: u32,
) -> Ptr {
    const I_FLAGS: u32 = 5;
    const OFFSET_2: u32 = 2;
    const C_FORM_TYPE: u32 = 4;
    const OFFSET_3: u32 = 3;
    const C_VERSION: u32 = 9;
    const I_SIZE: u32 = 0xa;
    e.mem.set_u32(this.addr(), form_id);
    e.mem.set_u32(this.addr() + I_FLAGS, flags);
    let form_type = e.mem.u8(source.addr() + OFFSET_2);
    e.mem.set_u8(this.addr() + C_FORM_TYPE, form_type);
    let version = e.mem.u8(source.addr() + OFFSET_3);
    e.mem.set_u8(this.addr() + C_VERSION, version);
    let size = e.mem.u16(source.addr());
    e.mem.set_u16(this.addr() + I_SIZE, size);
    this
}

// Typed from 0085fe50
pub fn tessaveloadgame_initialize_file_time_low(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FILE_TIME_LOW: u32 = 0x15c;
    const FILE_TIME_HIGH: u32 = 0x160;
    const OFFSET_4: u32 = 4;
    let low = e.mem.u32(this.addr() + FILE_TIME_LOW);
    let high = e.mem.u32(this.addr() + FILE_TIME_HIGH);
    e.mem.set_u32(out.addr(), low);
    e.mem.set_u32(out.addr() + OFFSET_4, high);
    out
}

// Typed from 0085feb0
pub fn tessaveloadgame_get_b_has_file_time(e: &mut Engine, this: Ptr) -> u8 {
    const B_HAS_FILE_TIME: u32 = 0x158;
    e.mem.u8(this.addr() + B_HAS_FILE_TIME)
}

// Typed from 008620f0
pub fn tessaveloadgame_initialize_m_c_major_version(e: &mut Engine, this: Ptr) {
    const M_C_MAJOR_VERSION: u32 = 0x74;
    const M_C_MINOR_VERSION: u32 = 0x75;
    const VALUE: u8 = 0x7d;
    e.mem.set_u8(this.addr() + M_C_MAJOR_VERSION, 0);
    e.mem.set_u8(this.addr() + M_C_MINOR_VERSION, VALUE);
}

// Typed from 00863450
pub fn tessaveloadgame_construct_4(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const LOCAL_MAP_VTABLE: u32 = 0x0108_1ed0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3e30,
        crate::forms::record_streams::tessaveloadgame_construct_5(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), LOCAL_MAP_VTABLE);
    this
}

// Typed from 00863cb0
pub fn ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_set_value(
    e: &mut Engine,
    _this: Ptr,
    item: Ptr,
    key: u8,
    value: u32,
) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u8(item.addr() + OFFSET_4, key);
    e.mem.set_u32(item.addr() + OFFSET_8, value);
}

// Typed from 00863d60
pub fn tessaveloadgame_destruct(e: &mut Engine, this: Ptr) {
    const FORM_ARRAY_VTABLE: u32 = 0x0108_1f98;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), FORM_ARRAY_VTABLE);
    let base = e.mem.u32(this.addr() + M_P_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(base))
    );
}

// Typed from 00863d90
pub fn tessaveloadgame_query_array_add_at(e: &mut Engine, this: Ptr, item: u32) -> u32 {
    const M_UI_SIZE: u32 = 0xc;
    let size = e.mem.u32(this.addr() + M_UI_SIZE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_4240,
        crate::dispatch::operations::set_at_grow_query_array_set_at(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(item)
        )
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1680, tes_file_get_b_must_endian_convert(Ptr) -> u8),
        entry!(0x0040_ec00, extra_cell3_d_construct(Ptr) -> Ptr),
        entry!(0x0043_00a0, initialize(Ptr) -> Ptr),
        entry!(0x0043_8bb0, construct(Ptr) -> Ptr),
        entry!(0x0044_9c50, clear_string_on_destruction(Ptr)),
        entry!(0x0044_9d60, destruct_2(Ptr)),
        entry!(0x0044_9ec0, destruct_3(Ptr)),
        entry!(0x0044_fae0, initialize_critical_section_construct(Ptr) -> Ptr),
        entry!(0x0045_dfc0, tesdatahandler_address_of_list_files(Ptr) -> Ptr),
        entry!(0x0046_0090, tesdatahandler_address_of_list_music_types(Ptr) -> Ptr),
        entry!(0x0046_00b0, tesdatahandler_address_of_list_media_sets(Ptr) -> Ptr),
        entry!(0x0046_00d0, tesdatahandler_address_of_list_media_location_controllers(Ptr) -> Ptr),
        entry!(0x0046_00f0, tesdatahandler_get_b_master_save(Ptr) -> u8),
        entry!(0x0046_0fd0, tesdatahandler_address_of_list_debris(Ptr) -> Ptr),
        entry!(0x0046_1010, tesdatahandler_address_of_list_projectiles(Ptr) -> Ptr),
        entry!(0x0046_1030, tesdatahandler_address_of_list_radiation(Ptr) -> Ptr),
        entry!(0x0046_1050, tesdatahandler_address_of_list_sleep_deprevation(Ptr) -> Ptr),
        entry!(0x0046_1090, tesdatahandler_address_of_anim_objects(Ptr) -> Ptr),
        entry!(0x0046_10b0, tesdatahandler_address_of_list_combat_styles(Ptr) -> Ptr),
        entry!(0x0046_1170, tesdatahandler_address_of_list_acoustic_spaces(Ptr) -> Ptr),
        entry!(0x0046_11b0, tesdatahandler_address_of_list_voice_types(Ptr) -> Ptr),
        entry!(0x0046_11d0, tesdatahandler_address_of_list_impact_data(Ptr) -> Ptr),
        entry!(0x0046_11f0, tesdatahandler_address_of_list_notes(Ptr) -> Ptr),
        entry!(0x0046_1210, tesdatahandler_address_of_list_menu_icons(Ptr) -> Ptr),
        entry!(0x0046_1230, tesdatahandler_address_of_list_list_forms(Ptr) -> Ptr),
        entry!(0x0046_1250, tesdatahandler_address_of_list_messages(Ptr) -> Ptr),
        entry!(0x0046_1270, tesdatahandler_address_of_list_lighting_templates(Ptr) -> Ptr),
        entry!(0x0046_1290, tesdatahandler_address_of_list_load_screen_types(Ptr) -> Ptr),
        entry!(0x0046_1780, tesdatahandler_query_topic_list_function(Ptr, u32) -> u32),
        entry!(0x0046_17b0, tesdatahandler_query_topic_info_list_function(Ptr, u32) -> u32),
        entry!(0x0046_1960, tesdatahandler_query_cell_array_count(Ptr) -> u32),
        entry!(0x0046_2230, tesdatahandler_invoke_swap_word(Ptr)),
        entry!(0x0046_4f40, tesdatahandler_invoke_step_470110(Ptr)),
        entry!(0x0046_4ff0, tesdatahandler_query_smart_pointer_set(Ptr, u32) -> Ptr),
        entry!(0x0046_94e0, tesdatahandler_construct(Ptr) -> Ptr),
        entry!(0x0046_e880, tesdatahandler_set_b_checking_models(Ptr, u8)),
        entry!(0x0047_0b90, tesfile_address_of_list_masters_data(Ptr) -> Ptr),
        entry!(0x0047_1820, tes_file_set_b_has_groups(Ptr, u8)),
        entry!(0x0047_20d0, tesfile_clear_m_currentchunk_id(Ptr)),
        entry!(0x0047_32f0, tesfile_address_of_m_grouplist(Ptr) -> Ptr),
        entry!(0x0047_3640, tesfile_get_b_has_groups(Ptr) -> u8),
        entry!(0x0047_4460, tesfile_query_memory_manager_get(u32, u32, u32) -> u32),
        entry!(0x0047_4480, tesfile_invoke_memory_manager_get(u32, u32)),
        entry!(0x0047_4630, tesfile_destruct(Ptr)),
        entry!(0x0047_4730, tesfile_destruct_2(Ptr)),
        entry!(0x0047_4760, tesfile_destruct_3(Ptr)),
        entry!(0x0047_48f0, bgs_ammo_form_construct(Ptr) -> Ptr),
        entry!(0x0047_4d10, base_form_component_construct(Ptr) -> Ptr),
        entry!(0x0047_4d40, base_form_component_destruct(Ptr)),
        entry!(0x0047_50b0, bgs_clip_rounds_form_construct(Ptr) -> Ptr),
        entry!(0x0047_50e0, bgs_clip_rounds_form_destruct(Ptr)),
        entry!(0x0047_51d0, bgsdestructibleobjectform_construct(Ptr) -> Ptr),
        entry!(0x0047_5350, bgs_destructible_object_form_construct(Ptr) -> Ptr),
        entry!(0x0047_5380, bgs_destructible_object_form_destruct(Ptr)),
        entry!(0x0047_81b0, bgsdestructibleobjectform_initialize_field_4(Ptr) -> Ptr),
        entry!(0x0047_8f70, bgsdestructibleobjectform_construct_2(Ptr) -> Ptr),
        entry!(0x0047_9110, bgsdestructibleobjectform_construct_3(Ptr) -> Ptr),
        entry!(0x0047_9140, bgsdestructibleobjectform_destruct(Ptr)),
        entry!(0x0047_92c0, bgsdestructibleobjectform_destruct_2(Ptr)),
        entry!(0x0047_9320, bgs_equip_type_construct(Ptr) -> Ptr),
        entry!(0x0047_9790, bgs_idle_collection_construct(Ptr) -> Ptr),
        entry!(0x0047_97c0, bgs_idle_collection_destruct(Ptr)),
        entry!(0x0047_a130, bgs_message_icon_construct(Ptr) -> Ptr),
        entry!(0x0047_a1a0, bgs_message_icon_destruct(Ptr)),
        entry!(0x0047_a290, bgsmessageicon_load_texture_chunk(Ptr, Ptr)),
        entry!(0x0047_b4f0, bgs_pickup_putdown_sounds_construct(Ptr) -> Ptr),
        entry!(0x0047_b520, bgs_pickup_putdown_sounds_destruct(Ptr)),
        entry!(
            0x0047_b540,
            bgs_pickup_putdown_sounds_initialize_data_component(Ptr)
        ),
        entry!(0x0047_b850, bgs_repair_item_list_construct(Ptr) -> Ptr),
        entry!(0x0047_b880, bgs_repair_item_list_destruct(Ptr)),
        entry!(0x0047_bd40, bgs_touch_spell_form_initialize_field_4(Ptr)),
        entry!(0x0048_1610, tes_container_tes_container(Ptr) -> Ptr),
        entry!(0x0048_18b0, tescontainer_construct(Ptr) -> Ptr),
        entry!(0x0048_2c80, tes_description_initialize_data_component(Ptr)),
        entry!(
            0x0048_30d0,
            tes_enchantable_form_initialize_data_component(Ptr)
        ),
        entry!(0x0048_9100, tessoundfile_set_sound_file(Ptr, Ptr)),
        entry!(0x0048_9860, tesmodel_construct(Ptr, u8, u8, u8, u8, u32) -> Ptr),
        entry!(0x0048_af10, tesmodeltextureswap_initialize_field_4(Ptr) -> Ptr),
        entry!(0x0048_af40, tesmodeltextureswap_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x0048_b500, tesmodeltextureswap_clear(Ptr, Ptr)),
        entry!(0x0048_b590, tes_produce_form_initialize_data_component(Ptr)),
        entry!(0x004a_46d0, destruct_6(Ptr)),
        entry!(0x004a_4840, query_thread_memory_router(Ptr, u32) -> u32),
        entry!(0x004a_4930, ni_pointer_invoke_ni_pointer_assign(Ptr, u32)),
        entry!(0x004a_7c40, bgs_scene_info_construct(Ptr) -> Ptr),
        entry!(0x004a_7c80, scene_info_data_struct_query_memset(Ptr) -> Ptr),
        entry!(0x004a_8f50, ni_t_map_construct(Ptr) -> Ptr),
        entry!(0x004a_9970, bgssceneinfo_destruct(Ptr)),
        entry!(0x004a_9d20, bgssceneinfo_destruct_2(Ptr)),
        entry!(0x004a_9d80, bgssceneinfo_construct(Ptr) -> Ptr),
        entry!(0x004a_9de0, bgssceneinfo_destruct_3(Ptr)),
        entry!(0x004a_a680, tex_user_data_destruct(Ptr)),
        entry!(0x004a_a830, tex_user_data_construct(Ptr) -> Ptr),
        entry!(0x004a_ff00, construct_2(Ptr, u32, u32) -> Ptr),
        entry!(0x004b_0000, ni_t_map_base_destruct(Ptr) -> u32),
        entry!(0x004b_0100, ni_t_map_base_destruct_2(Ptr) -> u32),
        entry!(0x004b_07b0, destruct_7(Ptr)),
        entry!(0x004b_0880, construct_3(Ptr) -> Ptr),
        entry!(0x004b_0fa0, construct_4(Ptr) -> Ptr),
        entry!(0x004b_1000, initialize_field_2(Ptr, u32) -> Ptr),
        entry!(0x004b_5120, globalfunc_destruct(Ptr) -> Ptr),
        entry!(
            0x004b_9ca0,
            ni_t_map_base_vertex_dist_set_value(Ptr, Ptr, u32, u32, u32, u32)
        ),
        entry!(0x004b_9d30, globalfunc_destruct_2(Ptr)),
        entry!(
            0x004b_9d80,
            globalfunc_invoke_allocator_empty_constructor(Ptr, u32)
        ),
        entry!(0x004b_c480, set_counter(Ptr, u32)),
        entry!(0x004b_c4a0, set_flag(Ptr, u32)),
        entry!(0x004d_4f10, inventorychanges_destruct(Ptr)),
        entry!(
            0x004d_6490,
            image_list_load_image_a_update_image_list_load_image_a(Ptr)
        ),
        entry!(0x004d_7440, destroy_window_invoke_destroy_window(Ptr)),
        entry!(
            0x004d_7470,
            image_list_destroy_invoke_image_list_destroy(Ptr)
        ),
        entry!(0x004d_90d0, destruct_8(Ptr)),
        entry!(0x004d_91b0, destruct_9(Ptr)),
        entry!(0x004d_e530, ini_pref_setting_collection_construct(Ptr) -> Ptr),
        entry!(0x004f_91b0, bgs_addon_node_sound_handle_extra_construct(Ptr) -> Ptr),
        entry!(0x004f_9220, bgs_addon_node_sound_handle_extra_get_rtti(Ptr) -> Ptr),
        entry!(0x004f_9270, bgs_addon_node_sound_handle_extra_destruct(Ptr)),
        entry!(0x004f_9570, bgs_constructible_object_initialize_data(Ptr)),
        entry!(0x004f_9cd0, create_form_of_type_construct(Ptr) -> Ptr),
        entry!(0x004f_9d90, bgs_preloadable_construct(Ptr) -> Ptr),
        entry!(0x004f_a5e0, construct_5(Ptr) -> Ptr),
        entry!(0x004f_ba00, create_form_of_type_construct_2(Ptr) -> Ptr),
        entry!(0x004f_bac0, bgs_movable_static_destruct(Ptr)),
        entry!(0x004f_c060, movable_static_data_set(Ptr, Ptr)),
        entry!(0x004f_c1b0, bgsplaceablewater_bgsplaceablewater(Ptr) -> Ptr),
        entry!(0x004f_c270, bgsplaceablewater_destruct(Ptr)),
        entry!(0x004f_c790, bgsplaceablewater_clear_field_4(Ptr) -> Ptr),
        entry!(0x004f_cc00, bgs_projectile_data_query_data_defaults(Ptr) -> Ptr),
        entry!(0x004f_e260, create_form_of_type_construct_3(Ptr) -> Ptr),
        entry!(0x004f_e520, tes_form_start_form(Ptr)),
        entry!(0x004f_e640, create_form_of_type_construct_4(Ptr) -> Ptr),
        entry!(0x004f_e710, destruct_10(Ptr)),
        entry!(0x004f_e7a0, construct_6(Ptr)),
        entry!(0x004f_edc0, bgstalkingactivator_query_form_call_4011_d0(Ptr) -> u32),
        entry!(0x004f_faa0, create_form_of_type_construct_5(Ptr) -> Ptr),
        entry!(0x004f_fc50, construct_7(Ptr)),
        entry!(0x004f_fc90, pre_subclass_window_destruct(Ptr)),
        entry!(0x0050_0910, script_referenced_object_initialize(Ptr) -> Ptr),
        entry!(0x0050_10f0, terminal_menu_item_destruct(Ptr)),
        entry!(0x0050_1c10, query(Ptr, u32) -> Ptr),
        entry!(0x0050_1cd0, construct_8(Ptr) -> Ptr),
        entry!(0x0050_26b0, tesammo_tesammo(Ptr) -> Ptr),
        entry!(0x0050_29f0, tesammo_construct(Ptr)),
        entry!(0x0050_3a40, tesammo_invoke_field_78(Ptr, u32)),
        entry!(0x0050_3bd0, create_form_of_type_construct_6(Ptr) -> Ptr),
        entry!(0x0050_4420, tescasinochips_load_game(Ptr, u32, u32)),
        entry!(0x0050_4450, tescasinochips_invoke_form(Ptr, u32)),
        entry!(0x0050_4480, tescasinochips_construct(Ptr) -> Ptr),
        entry!(0x0050_46e0, tescasinochips_add_compile_index(Ptr)),
        entry!(0x0050_4e40, query_lookup_form(Ptr) -> u32),
        entry!(0x0050_5010, create_form_of_type_construct_7(Ptr) -> Ptr),
        entry!(0x0050_50b0, tes_combat_style_destruct(Ptr)),
        entry!(0x0050_5c40, teseffectshader_construct(Ptr) -> Ptr),
        entry!(
            0x0050_7590,
            teseffectshader_initialize_field_90(Ptr, u32, u32, u32)
        ),
        entry!(
            0x0050_75c0,
            teseffectshader_initialize_field_9c(Ptr, u32, u32, u32)
        ),
        entry!(0x0050_8450, create_form_of_type_construct_8(Ptr) -> Ptr),
        entry!(0x0050_8510, destruct_11(Ptr)),
        entry!(0x0050_8920, tesflora_invoke_form_start(Ptr)),
        entry!(0x0050_8e00, create_form_of_type_construct_9(Ptr) -> Ptr),
        entry!(0x0050_8ee0, destruct_12(Ptr)),
        entry!(0x0050_8f70, construct_9(Ptr)),
        entry!(0x0050_9280, tesfurniture_invoke_start_form(Ptr)),
        entry!(0x0050_9490, tesfurniture_query_forward(Ptr) -> u16),
        entry!(0x0050_98c0, tesfurniture_set_field_6e4(Ptr)),
        entry!(0x0050_9a10, create_form_of_type_construct_10(Ptr) -> Ptr),
        entry!(0x0050_9cc0, destruct_13(Ptr)),
        entry!(0x0050_a5a0, create_form_of_type_construct_11(Ptr) -> Ptr),
        entry!(0x0050_a6a0, destruct_14(Ptr)),
        entry!(0x0050_a770, create_form_of_type_construct_12(Ptr) -> Ptr),
        entry!(0x0050_a850, destruct_15(Ptr)),
        entry!(0x0050_a8e0, tes_form_start_form_2(Ptr)),
        entry!(0x0050_adb0, invoke_form_copy(Ptr, u32)),
        entry!(0x0050_adf0, create_form_of_type_construct_13(Ptr) -> Ptr),
        entry!(0x0050_aed0, tes_lev_creature_destruct(Ptr)),
        entry!(0x0050_b390, tes_leveled_list_load_game(Ptr, u32)),
        entry!(0x0050_b3c0, invoke_field_30(Ptr, u32)),
        entry!(0x0050_b400, create_form_of_type_construct_14(Ptr) -> Ptr),
        entry!(0x0050_b4c0, tes_lev_item_destruct(Ptr)),
        entry!(0x0050_b530, tes_form_start_form_3(Ptr)),
        entry!(0x0050_b8f0, create_form_of_type_construct_15(Ptr) -> Ptr),
        entry!(0x0050_b9b0, destruct_16(Ptr)),
        entry!(0x0050_e550, invoke_field_8c(Ptr, u32)),
        entry!(0x0050_e580, invoke_field_8c_2(Ptr, u32, u32)),
        entry!(0x0050_e5c0, invoke_field_8c_3(Ptr, u32)),
        entry!(0x0050_e5f0, invoke_field_8c_4(Ptr, u32)),
        entry!(0x0051_04f0, create_form_of_type_construct_16(Ptr) -> Ptr),
        entry!(0x0051_0640, tes_object_acti_destruct(Ptr)),
        entry!(0x0051_0710, update_field_74(Ptr)),
        entry!(0x0051_10e0, query_string_copy(Ptr, Ptr) -> Ptr),
        entry!(0x0051_1950, create_form_of_type_construct_17(Ptr) -> Ptr),
        entry!(0x0051_1a10, destruct_17(Ptr)),
        entry!(0x0051_2e10, non_actor_magic_caster_construct(Ptr)),
        entry!(0x0051_3d60, tesobjectarmo_clear_field_4(Ptr) -> Ptr),
        entry!(0x0051_44c0, invoke_field_58(Ptr, u32)),
        entry!(0x0051_4500, create_form_of_type_construct_18(Ptr) -> Ptr),
        entry!(0x0051_4830, non_actor_magic_caster_construct_2(Ptr)),
        entry!(0x0051_5440, create_form_of_type_construct_19(Ptr) -> Ptr),
        entry!(0x0051_6040, invoke_field_58_2(Ptr, u32)),
        entry!(0x0051_6070, invoke_field_58_3(Ptr, u32, u32)),
        entry!(0x0051_60a0, invoke_field_58_4(Ptr, u32)),
        entry!(0x0051_60f0, tesobjectcont_tesobjectcont(Ptr) -> Ptr),
        entry!(0x0051_6330, tesobjectcont_initialize_field_98(Ptr)),
        entry!(0x0051_7360, tesobjectcont_query_field_c(Ptr) -> u32),
        entry!(0x0051_73e0, create_form_of_type_construct_20(Ptr) -> Ptr),
        entry!(0x0051_75d0, initialize_field_78(Ptr)),
        entry!(0x0051_9550, call_member_callee(Ptr)),
        entry!(0x0051_9b20, construct_10(Ptr, u32) -> Ptr),
        entry!(0x0051_9c50, tesobjectdoor_destruct(Ptr)),
        entry!(0x0051_9cc0, create_form_of_type_construct_21(Ptr) -> Ptr),
        entry!(0x0051_a420, tes_object_imod_save(Ptr)),
        entry!(0x0051_a5a0, invoke_field_7c(Ptr, u32)),
        entry!(0x0051_a5d0, invoke_field_7c_2(Ptr, u32, u32)),
        entry!(0x0051_a600, invoke_field_7c_3(Ptr, u32)),
        entry!(0x0051_a630, invoke_field_7c_4(Ptr, u32)),
        entry!(0x0051_a6a0, create_form_of_type_construct_22(Ptr) -> Ptr),
        entry!(0x0051_b070, invoke_field_74(Ptr, u32)),
        entry!(0x0051_b0a0, invoke_field_74_2(Ptr, u32, u32)),
        entry!(0x0051_b0d0, invoke_field_74_3(Ptr, u32)),
        entry!(0x0051_b100, invoke_field_74_4(Ptr, u32)),
        entry!(0x0051_b140, create_form_of_type_construct_23(Ptr) -> Ptr),
        entry!(0x0051_d190, tesobjecttree_construct(Ptr) -> Ptr),
        entry!(0x0051_d400, tesobjecttree_destruct(Ptr)),
        entry!(0x0052_3080, tes_form_invoke_form_save_game(Ptr, u32)),
        entry!(0x0052_30b0, tes_form_invoke_form_load_game(Ptr, u32, u32)),
        entry!(0x0052_30f0, tes_form_invoke_form_vtable_entry_570(Ptr, u32)),
        entry!(0x0052_3120, tes_form_invoke_form_vtable_entry_578(Ptr, u32)),
        entry!(0x0052_5750, tesobjectweap_query_rt_cast(Ptr, u32, u32, u8, u32, u32) -> u32),
        entry!(0x0052_7b70, bgs_world_location_save_game(Ptr, Ptr)),
        entry!(0x0052_b310, tesimagespace_construct(Ptr) -> Ptr),
        entry!(0x0052_b3b0, tes_image_space_destruct(Ptr)),
        entry!(0x0052_bb10, tesimagespacemodifier_destruct(Ptr)),
        entry!(0x0052_bb70, tesimagespacemodifier_destruct_2(Ptr)),
        entry!(0x0052_cf30, tesimagespacemodifier_construct(Ptr) -> Ptr),
        entry!(0x0052_d0e0, tesimagespacemodifier_construct_2(Ptr) -> Ptr),
        entry!(0x0052_d200, tesimagespacemodifier_construct_3(Ptr) -> Ptr),
        entry!(
            0x0052_d240,
            tesimagespacemodifier_invoke_tes_form_empty(Ptr)
        ),
        entry!(0x0054_0c50, teslandtexture_teslandtexture(Ptr) -> Ptr),
        entry!(0x0054_0d80, teslandtexture_construct(Ptr)),
        entry!(0x0054_0dc0, teslandtexture_invoke_grass_list(Ptr)),
        entry!(0x0057_e9a0, teswaterform_construct(Ptr) -> Ptr),
        entry!(0x0057_eba0, teswaterform_construct_2(Ptr) -> Ptr),
        entry!(0x0057_ee10, teswaterform_destruct(Ptr)),
        entry!(0x0058_07f0, create_form_of_type_construct_24(Ptr) -> Ptr),
        entry!(0x0058_08e0, tes_form_destruct(Ptr)),
        entry!(0x0058_13b0, tesweather_load(Ptr) -> Ptr),
        entry!(0x0058_22c0, construct_11(Ptr) -> Ptr),
        entry!(0x0058_2320, destruct_18(Ptr)),
        entry!(0x0058_2570, tesweatherlist_initialize_field_8(Ptr) -> Ptr),
        entry!(0x0058_3330, test_string_set(Ptr, u32) -> bool),
        entry!(0x0058_9500, destruct_19(Ptr)),
        entry!(0x0058_98c0, create_form_of_type_construct_25(Ptr) -> Ptr),
        entry!(0x0058_9960, destruct_20(Ptr)),
        entry!(0x0058_a200, get_b_is_interior(Ptr) -> u8),
        entry!(0x0058_b3f0, ni_form_array_construct(Ptr) -> Ptr),
        entry!(0x0058_b770, construct_12(Ptr) -> Ptr),
        entry!(0x0058_bc00, destruct_21(Ptr)),
        entry!(0x0058_bd30, create_form_of_type_construct_26(Ptr) -> Ptr),
        entry!(0x0058_db40, create_form_of_type_construct_27(Ptr) -> Ptr),
        entry!(0x0058_dc10, tes_form_destruct_2(Ptr)),
        entry!(0x0058_e810, bgsimpactdataset_construct(Ptr) -> Ptr),
        entry!(0x0058_e8c0, bgs_impact_data_set_destruct(Ptr)),
        entry!(0x0058_efd0, impact_swap_construct(Ptr) -> Ptr),
        entry!(0x0058_f9d0, bgslistform_construct(Ptr) -> Ptr),
        entry!(0x0059_0210, bgsmenuicon_bgsmenuicon(Ptr) -> Ptr),
        entry!(0x0059_02d0, bgsmenuicon_destruct(Ptr)),
        entry!(0x0059_0470, bgs_menu_icon_save(Ptr)),
        entry!(0x0059_0530, create_form_of_type_construct_28(Ptr) -> Ptr),
        entry!(0x0059_06a0, bgs_message_initialize_field_2c(Ptr)),
        entry!(0x0059_06d0, clear_data_invoke_in_order(Ptr)),
        entry!(0x0059_0b60, bgsmessage_load(Ptr) -> Ptr),
        entry!(0x0059_22e0, bgstextureset_bgstextureset(Ptr) -> Ptr),
        entry!(0x0059_a720, tes_caravan_card_save(Ptr)),
        entry!(0x0059_adb0, tescaravan_invoke_forward_target(Ptr, u32)),
        entry!(0x0059_ae60, tescaravan_construct(Ptr) -> Ptr),
        entry!(0x0059_b850, save_game_invoke_field_78(Ptr, u32)),
        entry!(0x0059_b880, create_form_of_type_construct_29(Ptr) -> Ptr),
        entry!(0x0059_b9c0, tes_caravan_deck_destruct(Ptr)),
        entry!(0x005a_66e0, tesloadscreen_tesloadscreen(Ptr) -> Ptr),
        entry!(0x005a_68b0, tesloadscreen_invoke_start_form(Ptr)),
        entry!(0x005e_2b70, tessound_tessound(Ptr) -> Ptr),
        entry!(0x005e_2c10, tessound_test_string_set(Ptr, Ptr) -> bool),
        entry!(0x005e_2ca0, tes_sound_destruct(Ptr)),
        entry!(0x005e_2ef0, tessound_initialize_field_48(Ptr)),
        entry!(0x005e_3510, tessound_invoke_swap_u32(Ptr)),
        entry!(0x005e_63f0, bgsentrypointfunction_construct(Ptr) -> Ptr),
        entry!(0x005e_64b0, bgsentrypointfunction_construct_2(Ptr) -> Ptr),
        entry!(0x005e_6510, bgsentrypointfunction_construct_3(Ptr) -> Ptr),
        entry!(0x005e_6c30, bgsentrypointfunction_clear(Ptr)),
        entry!(0x005e_9530, bgsperk_construct(Ptr) -> Ptr),
        entry!(0x005e_95b0, bgs_perk_entry_copy(Ptr, Ptr)),
        entry!(0x005e_96b0, bgsperk_initialize_field_1(Ptr, Ptr)),
        entry!(0x005e_aab0, bgsperk_construct_2(Ptr) -> Ptr),
        entry!(0x005e_ac70, bgsperk_initialize_field_38(Ptr)),
        entry!(0x005e_c140, bgsquestobjective_destruct(Ptr)),
        entry!(0x005e_c1b0, bgsquestobjective_construct(Ptr)),
        entry!(0x005e_c310, bgsquestobjective_query_string_length(Ptr) -> u32),
        entry!(
            0x005e_c440,
            bgsquestobjective_call_member_string_set(Ptr, u32)
        ),
        entry!(0x005e_d680, create_form_of_type_construct_30(Ptr) -> Ptr),
        entry!(0x005e_d910, construct_13(Ptr) -> Ptr),
        entry!(0x005e_d980, construct_14(Ptr) -> Ptr),
        entry!(0x005e_db10, destruct_22(Ptr)),
        entry!(0x005e_db70, destruct_23(Ptr)),
        entry!(0x005e_dbd0, destruct_24(Ptr)),
        entry!(0x005e_f1d0, bgsragdoll_destruct(Ptr)),
        entry!(0x005e_f3b0, bgsragdoll_destruct_2(Ptr)),
        entry!(0x005e_ffc0, bgsvoicetype_construct(Ptr) -> Ptr),
        entry!(0x005f_5780, invoke_field_6c(Ptr, Ptr)),
        entry!(0x005f_57c0, invoke_field_6c_2(Ptr, u32)),
        entry!(0x005f_6610, create_form_of_type_construct_31(Ptr) -> Ptr),
        entry!(0x005f_6710, tes_form_destruct_3(Ptr)),
        entry!(0x005f_90c0, tescreature_test_form_flags_test(Ptr) -> bool),
        entry!(0x005f_90e0, tescreature_test_form_flags_test_2(Ptr) -> bool),
        entry!(0x005f_c050, teseyes_teseyes(Ptr) -> Ptr),
        entry!(0x005f_c120, tes_form_destruct_4(Ptr)),
        entry!(0x005f_c680, create_form_of_type_construct_32(Ptr) -> Ptr),
        entry!(0x005f_c760, tes_full_name_destruct(Ptr)),
        entry!(0x005f_c800, tes_faction_update_field_44(Ptr)),
        entry!(0x005f_c900, bs_string_t_destruct(Ptr)),
        entry!(0x005f_cf10, construct_15(Ptr) -> Ptr),
        entry!(0x005f_d660, tesfaction_invoke_form(Ptr, u32, u32)),
        entry!(0x005f_d7d0, tesfaction_invoke_form_2(Ptr, u32)),
        entry!(0x005f_daa0, create_form_of_type_construct_33(Ptr) -> Ptr),
        entry!(0x005f_db90, tes_hair_destruct(Ptr)),
        entry!(0x005f_e040, create_form_of_type_construct_34(Ptr) -> Ptr),
        entry!(0x005f_e160, tes_model_anim_construct(Ptr) -> Ptr),
        entry!(0x005f_e3b0, initialize_field_38(Ptr)),
        entry!(0x005f_f890, idle_anim_root_construct(Ptr, Ptr) -> Ptr),
        entry!(0x005f_ffc0, idle_anim_root_destruct(Ptr)),
        entry!(0x0060_0ad0, ni_t_string_map_copy_construct(Ptr, u32, u8) -> Ptr),
        entry!(0x0060_0d10, ni_t_array_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0060_0eb0, tesidlemanager_destruct(Ptr)),
        entry!(0x0060_3bb0, tesnpc_invoke_field_1c4(Ptr)),
        entry!(0x0060_b9b0, tesnpc_destruct(Ptr)),
        entry!(0x0060_bac0, tesnpc_destruct_2(Ptr)),
        entry!(0x0060_bdd0, tesnpc_construct(Ptr) -> Ptr),
        entry!(0x0061_3850, tesrace_invoke_hair_list(Ptr)),
        entry!(0x0061_3950, tesrace_invoke_eye_list(Ptr)),
        entry!(0x0061_53c0, create_form_of_type_construct_35(Ptr) -> Ptr),
        entry!(0x0061_54b0, tes_reputation_destruct(Ptr)),
        entry!(0x0061_5720, interface_initialize_globals()),
        entry!(0x0061_6640, tesreputation_load_game(Ptr, u32, u32) -> u32),
        entry!(0x0061_6d70, response_data_construct(Ptr) -> Ptr),
        entry!(0x0061_7da0, create_form_of_type_construct_36(Ptr) -> Ptr),
        entry!(0x0061_7f40, tes_form_destruct_5(Ptr)),
        entry!(0x0061_8580, tes_form_construct(Ptr, u32) -> Ptr),
        entry!(0x0061_8960, tes_form_start_form_4(Ptr)),
        entry!(0x0061_bef0, testopic_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0061_bf20, testopic_construct_2(Ptr) -> Ptr),
        entry!(0x0061_c190, testopicinfo_destruct(Ptr)),
        entry!(0x0061_c330, invoke_field_8(Ptr)),
        entry!(0x0061_ce40, testopicinfo_query_list_construct(Ptr) -> Ptr),
        entry!(0x0061_f150, tes_topic_info_add_topic_list(Ptr)),
        entry!(0x0064_44e0, construct_16(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(
            0x0066_6050,
            ni_t_pointer_map_unsigned_int_change_data_p_delete_item(Ptr, Ptr)
        ),
        entry!(0x0067_0760, invoke_field_6(Ptr)),
        entry!(0x0067_bc60, tes_package_data_construct(Ptr, Ptr) -> Ptr),
        entry!(0x0067_c5e0, tes_patrol_package_data_save_game(Ptr, u32)),
        entry!(0x0067_c620, tes_patrol_package_data_load_game(Ptr, u32)),
        entry!(0x0067_c650, packagedatapatrol_construct(Ptr) -> Ptr),
        entry!(0x0067_c6c0, packagedatapatrol_init_item(Ptr, Ptr)),
        entry!(0x0067_d9c0, packagedatauseweapon_destruct(Ptr)),
        entry!(0x0067_f030, package_location_package_location(Ptr) -> Ptr),
        entry!(0x0067_f3c0, package_location_set_loc_reference(Ptr, Ptr)),
        entry!(0x0067_f410, package_location_set_loc_cell(Ptr, Ptr)),
        entry!(
            0x0067_f460,
            packagelocation_initialize_loc_type_object(Ptr, Ptr)
        ),
        entry!(
            0x0067_f4b0,
            packagelocation_initialize_loc_type_object_type(Ptr, u32)
        ),
        entry!(0x0076_b630, item_change_item_change_ov3(Ptr) -> Ptr),
        entry!(0x0082_4340, weather_entry_construct(Ptr) -> Ptr),
        entry!(0x0085_4ea0, changes_map_construct(Ptr) -> Ptr),
        entry!(0x0085_52b0, tessaveloadgame_construct(Ptr) -> Ptr),
        entry!(0x0085_53e0, tessaveloadgame_construct_2(Ptr) -> Ptr),
        entry!(0x0085_5550, tessaveloadgame_construct_3(Ptr) -> Ptr),
        entry!(0x0085_62c0, tessaveloadgame_initialize_i_max_size(Ptr) -> Ptr),
        entry!(0x0085_6850, set_m_c_minor_version(Ptr)),
        entry!(0x0085_7280, tessaveloadgame_initialize_i_flags(Ptr, Ptr, u32, u32, u8) -> Ptr),
        entry!(0x0085_72c0, reference_data_construct(Ptr) -> Ptr),
        entry!(0x0085_8aa0, tessaveloadgame_initialize_i_flags_2(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x0085_fe50, tessaveloadgame_initialize_file_time_low(Ptr, Ptr) -> Ptr),
        entry!(0x0085_feb0, tessaveloadgame_get_b_has_file_time(Ptr) -> u8),
        entry!(
            0x0086_20f0,
            tessaveloadgame_initialize_m_c_major_version(Ptr)
        ),
        entry!(0x0086_3450, tessaveloadgame_construct_4(Ptr, u32) -> Ptr),
        entry!(
            0x0086_3cb0,
            ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_set_value(
                Ptr, Ptr, u8, u32
            )
        ),
        entry!(0x0086_3d60, tessaveloadgame_destruct(Ptr)),
        entry!(0x0086_3d90, tessaveloadgame_query_array_add_at(Ptr, u32) -> u32),
    ]
}
