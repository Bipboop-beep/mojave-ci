//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 004012d0
pub fn tes_form_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_144c;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1330,
        crate::forms::operations::destruct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00401330
pub fn destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_17a0,
        super::fallout_shared::remove_dehydration_stage(e, this)
    );
}

// Typed from 0045dfa0
pub fn tesdatahandler_invoke_files_list_destroy(e: &mut Engine, this: Ptr) {
    let files = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3270, crate::forms::plugin_loading::destroy_item_list(e, crate::word_as(files)); registers files);
}

// Typed from 00460110
pub fn tesdatahandler_invoke_form_list_clear(e: &mut Engine, this: Ptr) {
    const LIST_WORLD_SPACES: u32 = 0x10;
    if !this.byte_add(LIST_WORLD_SPACES).is_null() {
        let list = this.byte_add(LIST_WORLD_SPACES);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
    }
}

// Typed from 00461560
pub fn tesdatahandler_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x80;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    )
}

// Typed from 00461bc0
pub fn tes_data_handler_get_cell_from_world_coord(
    e: &mut Engine,
    this: Ptr,
    x: f32,
    y: f32,
    world: Ptr,
    create: u8,
) -> Ptr {
    const SHIFT: i32 = 0xc;
    let cell_x = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x))
    ) >> SHIFT;
    let cell_y = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(y))
    ) >> SHIFT;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1c20, crate::forms::components::tesdatahandler_query_log_message(e, crate::word_as(this), crate::word_as(cell_x), crate::word_as(cell_y), crate::word_as(world), crate::word_as(create)); words this, cell_x, cell_y, world, create))
        .ptr::<()>()
}

// Typed from 00464f60
pub fn nav_mesh_array_get_nav_mesh_by_index(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    index: u32,
) -> Ptr {
    let size = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if index >= size {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_4fc0,
            crate::forms::operations::tesdatahandler_query(e, crate::word_as(out), 0u32)
        );
    } else {
        let element = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, this, index)
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa20,
            crate::extra_data::arrays::navmesh_ptr_copy_new(
                e,
                crate::word_as(out),
                crate::word_as(element)
            )
        );
    }
    out
}

// Typed from 00464fc0
pub fn tesdatahandler_query(e: &mut Engine, out: Ptr, value: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_4ff0,
        crate::forms::lifecycle::tesdatahandler_query_smart_pointer_set(
            e,
            crate::word_as(out),
            crate::word_as(value)
        )
    );
    out
}

// Typed from 004701d0
pub fn construct_form_array(e: &mut Engine, this: Ptr, capacity: u32, grow_by: u32) -> Ptr {
    const RECORD: u32 = 0x0101_9a3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_05e0,
        crate::forms::operations::construct_form_array_base(
            e,
            crate::word_as(this),
            crate::word_as(capacity),
            crate::word_as(grow_by)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 004705e0
pub fn construct_form_array_base(e: &mut Engine, this: Ptr, capacity: u32, grow_by: u32) -> Ptr {
    const RECORD: u32 = 0x0101_9a34;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u32(this.addr() + FIELD_8, capacity);
    e.mem.set_u32(this.addr() + FIELD_14, grow_by);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem.set_u32(this.addr() + FIELD_10, 0);
    let buffer = if capacity > 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, crate::word_as(capacity))
        ))
        .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    e.mem.set_u32(this.addr() + FIELD_4, buffer.addr());
    this
}

// Typed from 00470c70
pub fn tes_file_open_tes(e: &mut Engine, this: Ptr, open_mode: u32, write_flag: u8) -> bool {
    const M__PATH: u32 = 0x124;
    const M__FILENAME: u32 = 0x20;
    let directory = this.byte_add(M__PATH);
    let file_name = this.byte_add(M__FILENAME);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_0ca0, crate::forms::plugin_loading::open_tes_file(e, crate::word_as(this), crate::word_as(directory), crate::word_as(file_name), crate::word_as(open_mode), crate::word_as(write_flag)); registers this, directory, file_name, open_mode, write_flag)
    .bool()
}

// Typed from 00471ad0
pub fn tesfile_query(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_1850,
        crate::forms::records::get_tes_file_i_master_count(e, crate::word_as(this))
    )
}

// Typed from 00471c20
pub fn tes_file_get_master(e: &mut Engine, this: Ptr) -> bool {
    const M__FLAGS: u32 = 0x3e8;
    (e.mem.u32(this.byte_add(M__FLAGS).addr()) & 1) != 0
}

// Typed from 00471ca0
pub fn tes_file_get_optimized_file(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_OPTIMIZED: u32 = 0x10;
    const M__FLAGS: u32 = 0x3e8;
    (e.mem.u32(this.byte_add(M__FLAGS).addr()) & FLAG_OPTIMIZED) != 0
}

// Typed from 00471cd0
pub fn tesfile_address_of_flag_bit_4(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_BIT_4: u32 = 4;
    const M__FLAGS: u32 = 0x3e8;
    (e.mem.u32(this.byte_add(M__FLAGS).addr()) & FLAG_BIT_4) != 0
}

// Typed from 00471d60
pub fn tes_file_get_active(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_ACTIVE: u32 = 8;
    const M__FLAGS: u32 = 0x3e8;
    (e.mem.u32(this.byte_add(M__FLAGS).addr()) & FLAG_ACTIVE) != 0
}

// Typed from 00471de0
pub fn tesfile_address_of_flag_bit_40(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_BIT_40: u32 = 0x40;
    const M__FLAGS: u32 = 0x3e8;
    (e.mem.u32(this.byte_add(M__FLAGS).addr()) & FLAG_BIT_40) != 0
}

// Typed from 00472620
pub fn tes_file_get_tes_form_no_ret(e: &mut Engine, this: Ptr) {
    const M_CURRENTFORM: u32 = 0x240;
    let form = this.byte_add(M_CURRENTFORM);
    if (e.mem.u32(form.addr()) == 0)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2bc0,
            crate::forms::components::tes_file_read_form_header(e, crate::word_as(this))
        )
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_20d0,
            crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(e, crate::word_as(this))
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2d30, crate::forms::plugin_loading::read_chunk_header(e, crate::word_as(this)); registers this);
    }
}

// Typed from 00472660
pub fn tes_file_get_tes_form(e: &mut Engine, this: Ptr) -> u32 {
    const M_CURRENTFORM: u32 = 0x240;
    let form = this.byte_add(M_CURRENTFORM);
    if e.mem.u32(form.addr()) == 0 {
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2bc0,
            crate::forms::components::tes_file_read_form_header(e, crate::word_as(this))
        ) {
            return 0;
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_20d0,
            crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(this))
        );
    }
    let tag = e.mem.u32(form.addr());
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_6890,
        crate::forms::tesform::form_type_from_string(e, crate::word_as(tag))
    )
}

// Typed from 004726b0
pub fn tes_file_get_tes_chunk(e: &mut Engine, this: Ptr) -> u32 {
    const M_CURRENTCHUNK_ID: u32 = 0x258;
    if (e.mem.u32(this.byte_add(M_CURRENTCHUNK_ID).addr()) == 0)
        && (!engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2d30, crate::forms::plugin_loading::read_chunk_header(e, crate::word_as(this)); registers this).bool())
    {
        return 0;
    }
    e.mem.u32(this.byte_add(M_CURRENTCHUNK_ID).addr())
}

// Typed from 004727f0
pub fn tes_file_get_chunk_data(e: &mut Engine, this: Ptr, buffer: Ptr) -> bool {
    const ARGUMENT_3: u32 = 4;
    let read = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(this), crate::word_as(buffer), crate::word_as(ARGUMENT_3)); registers this, buffer, ARGUMENT_3).bool();
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(this))
    ) != 0)
    {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(buffer), 0u32)
        );
    }
    read
}

// Typed from 00472840
pub fn tes_file_get_chunk_data_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) -> bool {
    const ARGUMENT_3: u32 = 2;
    let read = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(this), crate::word_as(buffer), crate::word_as(ARGUMENT_3)); registers this, buffer, ARGUMENT_3).bool();
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(this))
    ) != 0)
    {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(buffer), 0u32)
        );
    }
    read
}

// Typed from 00472f60
pub fn tes_file_load_form(e: &mut Engine, this: Ptr, form: Ptr) {
    const MASK: u32 = 0x4000;
    const SLOT: u32 = 0x128;
    let record_type = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(this))
    );
    e.call(0x004f_15a0, &args![form, record_type]);
    let flags = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0052_24a0,
        crate::ai::fields::middle_high_process_get_face_node(e, crate::word_as(this))
    )
    .addr();
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(form))
    ) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_3550,
            crate::cell_refs::extra_list::set_next(
                e,
                crate::word_as(form),
                crate::word_as(flags | MASK)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_3550,
            crate::cell_refs::extra_list::set_next(e, crate::word_as(form), crate::word_as(flags))
        );
    }
    let id = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_8ac0,
        crate::ai::fields::middle_high_process_get_face_skinned_node(e, crate::word_as(this))
    )
    .addr();
    e.vcall(form.addr(), SLOT, &args![id, 1u32]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4f50,
        crate::forms::tesform::set_file(e, crate::word_as(form), crate::word_as(this))
    );
}

// Typed from 00473660
pub fn tesfile_test_form_header_size(e: &mut Engine, this: Ptr) -> bool {
    const M_CURRENTFORM: u32 = 0x240;
    const RECORD_TAG: u32 = 0x0118_7020;
    const LENGTH: u32 = 4;
    let form = this.byte_add(M_CURRENTFORM);
    if e.mem.u32(form.addr()) != e.mem.u32(RECORD_TAG) {
        return false;
    }
    e.mem.set_u32(form.addr(), 0);
    let header_size = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0047_1840,
        crate::ai::fields::explosion_return_constant(e, crate::word_as(this))
    );
    let length = e.mem.u32(form.byte_add(LENGTH).addr());
    e.mem.set_u32(
        form.byte_add(LENGTH).addr(),
        length.wrapping_sub(header_size),
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_21d0, crate::forms::plugin_loading::advance_header(e, crate::word_as(this)); registers this).bool()
}

// Typed from 00473d70
pub fn tesfile_address_of_flag_registered(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_REGISTERED: u32 = 0x20;
    const M__FLAGS: u32 = 0x3e8;
    (e.mem.u32(this.byte_add(M__FLAGS).addr()) & FLAG_REGISTERED) != 0
}

// Typed from 00473f00
pub fn tesfile_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4760,
        crate::forms::lifecycle::tesfile_destruct_3(e, crate::word_as(this))
    );
}

// Typed from 00473f20
pub fn tesfile_update_operator_new(e: &mut Engine, key: u32, file: Ptr) {
    const GLOBAL_FILE_MAP: u32 = 0x011c_40b0;
    const ARGUMENT: u32 = 0x10;
    const GLOBAL_FILE_MAP_BUCKETS: u32 = 0x3e9;
    const GLOBAL_FILE_MAP_USERS: u32 = 0x011c_40b4;
    if e.mem.u32(GLOBAL_FILE_MAP) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let map = if block != 0 {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_44d0,
                crate::forms::operations::ni_t_map_construct(
                    e,
                    crate::word_as(Ptr::<()>::new(block)),
                    crate::word_as(GLOBAL_FILE_MAP_BUCKETS)
                )
            ))
            .ptr::<()>()
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(GLOBAL_FILE_MAP, map);
    }
    let map = e.mem.u32(GLOBAL_FILE_MAP);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(map),
            crate::word_as(key),
            crate::word_as(file)
        )
    );
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3d70,
        crate::forms::operations::tesfile_address_of_flag_registered(e, crate::word_as(file))
    ) {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3d20, crate::forms::components::tesfile_clear_flag_registered(e, crate::word_as(file), true); words file, true);
        let users = e.mem.u32(GLOBAL_FILE_MAP_USERS).wrapping_add(1);
        e.mem.set_u32(GLOBAL_FILE_MAP_USERS, users);
    }
}

// Typed from 004744a0
pub fn ni_t_pointer_map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VTABLE_POINTER_MAP: u32 = 0x0101_a324;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4560,
        crate::forms::components::tesfile_construct(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_POINTER_MAP);
    this
}

// Typed from 004744d0
pub fn ni_t_map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VTABLE_MAP: u32 = 0x0101_a344;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4660,
        crate::forms::components::tesfile_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_MAP);
    this
}

// Typed from 004745d0
pub fn tesfile_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE_POINTER_MAP: u32 = 0x0101_a324;
    e.mem.set_u32(this.addr(), VTABLE_POINTER_MAP);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4630,
        crate::forms::lifecycle::tesfile_destruct(e, crate::word_as(this))
    );
}

// Typed from 004746d0
pub fn tesfile_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE_MAP: u32 = 0x0101_a344;
    e.mem.set_u32(this.addr(), VTABLE_MAP);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4730,
        crate::forms::lifecycle::tesfile_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00474790
pub fn tesfile_construct(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const VTABLE_KEY_ARRAY: u32 = 0x0101_a3ac;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4880,
        crate::forms::methods::tesfile_construct(
            e,
            crate::word_as(this),
            crate::word_as(max_size),
            crate::word_as(grow_by)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_KEY_ARRAY);
    this
}

// Typed from 004753d0
pub fn bgs_destructible_object_form_is_destructible(e: &mut Engine, form: Ptr) -> bool {
    let component = { let arg0 = form; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(arg0)); registers arg0) }.ptr::<()>();
    if component.is_null() {
        return false;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5a00,
        crate::forms::component_queries::bgs_destructible_object_form_has_valid_stages(
            e,
            crate::word_as(component)
        )
    )
}

// Typed from 00476ab0
pub fn bgsdestructibleobjectform_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_B8: u32 = 0xb8;
    const FIELD_B4: u32 = 0xb4;
    e.mem.set_f32(this.addr() + FIELD_B8, 1.0);
    e.mem.set_f32(this.addr() + FIELD_B4, 1.0);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6ae0, crate::forms::operations::bgsdestructibleobjectform_invoke(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
}

// Typed from 00476ae0
pub fn bgsdestructibleobjectform_invoke(e: &mut Engine, this: Ptr, flag: u8) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0047_6b00, crate::dispatch::forward::bgsdestructibleobjectform_forward(e, crate::word_as(this), crate::word_as(flag)); words this, flag);
}

// Typed from 00476b70
pub fn random_float(e: &mut Engine, min: f32, max: f32) -> f32 {
    let generator = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6c00,
        crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b90,
        crate::forms::inventory_updates::bgsdestructibleobjectform_query_two_pow_32(
            e,
            crate::word_as(generator),
            crate::word_as(min),
            crate::word_as(max)
        )
    )
}

// Typed from 00478600
pub fn bgsdestructibleobjectform_update_operator_new(e: &mut Engine, this: Ptr) {
    const P_DATA: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    if !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()))).is_null()) {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let data = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_51d0,
            crate::forms::lifecycle::bgsdestructibleobjectform_construct(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        ))
        .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    e.mem.set_u32(this.byte_add(P_DATA).addr(), data.addr());
}

// Typed from 00478690
pub fn bgsdestructibleobjectform_destruct(e: &mut Engine, this: Ptr) {
    const P_DATA: u32 = 4;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()));
    if !data.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_53a0,
            crate::forms::destroy::bgsdestructibleobjectform_scalar_deleting_destructor(
                e,
                crate::word_as(data),
                1u32
            )
        );
    }
    e.mem
        .set_u32(this.byte_add(P_DATA).addr(), (Ptr::<()>::NULL).addr());
}

// Typed from 00479190
pub fn bgsdestructibleobjectform_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const RECORD: u32 = 0x0101_a8fc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_91f0,
        crate::forms::methods::bgsdestructibleobjectform_construct(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00479260
pub fn bgsdestructibleobjectform_destruct_2(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_a8fc;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_92c0,
        crate::forms::lifecycle::bgsdestructibleobjectform_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 0047b470
pub fn test_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0xc;
    const MASK: u16 = 0x20;
    ((e.mem.u16(this.addr().wrapping_add(STEP)) & MASK) != 0)
        && (!engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b4b0,
            crate::forms::operations::test_argument(e, crate::word_as(this))
        ))
}

// Typed from 0047b4b0
pub fn test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u16 = 0x40;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_b4d0, crate::forms::methods::get_step(e, crate::word_as(this), crate::word_as(ARGUMENT)); words this, ARGUMENT)
}

// Typed from 0047bd10
pub fn base_form_component_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0101_aef0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_bd40,
        crate::forms::lifecycle::bgs_touch_spell_form_initialize_field_4(e, crate::word_as(this))
    );
    this
}

// Typed from 0047c050
pub fn form_component_collection_form_component_collection(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_c540,
        crate::dispatch::forward::formcomponentcollection_forward_memset(e, crate::word_as(this))
    );
    this
}

// Typed from 00481680
pub fn tescontainer_destruct(e: &mut Engine, this: Ptr) {
    const TES_CONTAINER_VTABLE: u32 = 0x0101_c130;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), TES_CONTAINER_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_16e0,
        crate::forms::operations::tes_container_clear_data_component(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + FIELD_4))
    );
}

// Typed from 004816e0
pub fn tes_container_clear_data_component(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1700, crate::forms::actor_inventory::tes_container_free_object_list(e, crate::word_as(this)); registers this);
}

// Typed from 00482cb0
pub fn tes_description_save(e: &mut Engine, this: Ptr) {
    const CHUNK_DESC: u32 = 0x4353_4544;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2cd0,
        crate::forms::file_records::tes_description_save_description_data(
            e,
            crate::word_as(this),
            crate::word_as(CHUNK_DESC)
        )
    );
}

// Typed from 00482df0
pub fn tes_description_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_DESCRIPTION: u32 = 0x0118_38f8;
    const SLOT: u32 = 0x10;
    const CHUNK_DESC: u32 = 0x4353_4544;
    const DESCRIPTION_TEXT: u32 = 0x011c_5498;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_TES_DESCRIPTION,
                0u32
            ],
        )
        .ptr::<()>();
    if source.is_null() {
        return true;
    }
    if (engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_2d30,
        crate::dispatch::forward::tesdescription_forward_string_length(e, crate::word_as(this))
    ) == 0)
        && (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_2d30,
            crate::dispatch::forward::tesdescription_forward_string_length(
                e,
                crate::word_as(source)
            )
        ) == 0)
    {
        return false;
    }
    let own = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_2d30,
        crate::dispatch::forward::tesdescription_forward_string_length(e, crate::word_as(this))
    );
    if own
        != engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_2d30,
            crate::dispatch::forward::tesdescription_forward_string_length(
                e,
                crate::word_as(source)
            )
        )
    {
        return true;
    }
    let text = e.vcall(source.addr(), SLOT, &args![0u32, CHUNK_DESC]).u32();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::magic::FAMILY, 0x0040_8a80, crate::magic::effect_setting::str_cmp(e, crate::word_as(DESCRIPTION_TEXT), crate::word_as(text), false); words DESCRIPTION_TEXT, text, 0u32))
        .u32()
        != 0
}

// Typed from 00486ab0
pub fn construct_editor_id_map(e: &mut Engine, this: Ptr, buckets: u32, flag: u8) -> Ptr {
    const RECORD: u32 = 0x0101_cab8;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_6ee0, crate::forms::operations::construct_case_insensitive_map(e, crate::word_as(this), crate::word_as(buckets), crate::word_as(flag)); words this, buckets, flag);
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00486ee0
pub fn construct_case_insensitive_map(e: &mut Engine, this: Ptr, buckets: u32, flag: u8) -> Ptr {
    const RECORD: u32 = 0x0101_cb38;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_6f40, crate::forms::operations::construct_string_map(e, crate::word_as(this), crate::word_as(buckets), crate::word_as(flag)); words this, buckets, flag);
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00486f40
pub fn construct_string_map(e: &mut Engine, this: Ptr, buckets: u32, flag: u8) -> Ptr {
    const RECORD: u32 = 0x0101_cad8;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_6f70,
        crate::forms::operations::construct_pointer_map(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u8(this.addr() + FIELD_10, flag);
    this
}

// Typed from 00486f70
pub fn construct_pointer_map(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const RECORD: u32 = 0x0101_caf8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_6fa0,
        crate::forms::methods::construct_bucket_map(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00489070
pub fn tes_model_destruct(e: &mut Engine, this: Ptr) {
    const TES_MODEL_VTABLE: u32 = 0x0101_cf44;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), TES_MODEL_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_90e0,
        crate::dispatch::forward::tesmodel_forward_to_member(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8ff0,
        crate::forms::component_parts::counted_words_destruct(
            e,
            crate::word_as(this.addr() + FIELD_C)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.addr() + FIELD_4))
    );
}

// Typed from 004898a0
pub fn tesmodel_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x100;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_98c0,
        crate::dispatch::forward::tesmodel_forward_to_member_mask_test(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    ) != 0
}

// Typed from 0048a490
pub fn tes_model_texture_swap_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_d124;
    const FIELD_18: u32 = 0x18;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a500,
        crate::forms::operations::tes_model_texture_swap_clear_data_component(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(this))
    );
}

// Typed from 0048a500
pub fn tes_model_texture_swap_clear_data_component(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_ade0,
        crate::forms::texture_swaps::clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_90e0,
        crate::dispatch::forward::tesmodel_forward_to_member(e, crate::word_as(this))
    );
}

// Typed from 0048b380
pub fn tesmodeltextureswap_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const MAP_VTABLE: u32 = 0x0101_d254;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_b3e0,
        crate::forms::methods::tesmodeltextureswap_construct(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 0048b460
pub fn tesmodeltextureswap_destruct(e: &mut Engine, this: Ptr) {
    const MAP_VTABLE: u32 = 0x0101_d254;
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_b4c0,
        crate::forms::methods::tesmodeltextureswap_destruct(e, crate::word_as(this))
    );
}

// Typed from 0048e580
pub fn testexture_get_as_normal_file(e: &mut Engine, this: Ptr, result: Ptr) -> u32 {
    let path = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e5b0,
        crate::forms::inventory_updates::tes_texture_get_as_normal_file(
            e,
            crate::word_as(result),
            crate::word_as(path)
        )
    )
}

// Typed from 0049c5d0
pub fn update_free_node(e: &mut Engine, this: Ptr, cursor: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let list = this.addr();
    let node = e.mem.u32(cursor.addr());
    if node == e.mem.u32(list) {
        let next = e.mem.u32(node);
        e.mem.set_u32(cursor.addr(), next);
        return engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_c6d0,
            crate::forms::methods::update_free_node(e, crate::word_as(this))
        );
    }
    if node == e.mem.u32(list + FIELD_4) {
        e.mem.set_u32(cursor.addr(), 0);
        return engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_c740,
            crate::forms::methods::update_free_node_2(e, crate::word_as(this))
        );
    }
    let previous = e.mem.u32(node + FIELD_4);
    let next = e.mem.u32(node);
    e.mem.set_u32(cursor.addr(), next);
    if previous != 0 {
        e.mem.set_u32(previous, next);
    }
    if next != 0 {
        e.mem.set_u32(next + FIELD_4, previous);
    }
    let value = e.mem.u32(node + FIELD_8);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9c90,
        crate::cell_refs::lifecycle::tesobjectcell_release(
            e,
            crate::word_as(this),
            crate::word_as(node)
        )
    );
    let count = e.mem.u32(list + FIELD_8);
    e.mem.set_u32(list + FIELD_8, count.wrapping_sub(1));
    value
}

// Typed from 0049f990
pub fn update_offset(e: &mut Engine, this: Ptr, capacity: u32, size: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 4;
    let array = this.addr();
    e.mem.set_u32(array + FIELD_4, 0);
    e.mem.set_u32(array + FIELD_8, 0);
    e.mem.set_u32(array + FIELD_C, 0);
    let capacity = if size > capacity { size } else { capacity };
    if capacity != 0 {
        let buffer = e.vcall(array, SLOT, &args![capacity]).u32();
        e.mem.set_u32(array + FIELD_4, buffer);
        e.mem.set_u32(array + FIELD_C, capacity);
    }
    if size != 0 {
        let buffer = e.mem.u32(array + FIELD_4);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_f8f0,
            crate::forms::file_records::construct(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(array + FIELD_8, size);
    }
}

// Typed from 004a44a0
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_4650,
        crate::forms::record_values::update_free_node(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 004a4990
pub fn clear(e: &mut Engine, this: Ptr, allocator: u32) {
    const FIELD_8: u32 = 8;
    const DONT_FREE_BUFFER: u32 = 0x8000_0000;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_6870,
        crate::havok::bodies::clear_count(e, crate::word_as(this))
    );
    if (e.mem.u32(base + FIELD_8) & DONT_FREE_BUFFER) == 0 {
        let capacity = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_a100,
            crate::havok::arrays::word_capacity(e, crate::word_as(this))
        );
        let data = e.mem.u32(base);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_4a10,
            crate::dispatch::forward::call_slot_10(
                e,
                crate::word_as(Ptr::<()>::new(allocator)),
                crate::word_as(data),
                crate::word_as(capacity)
            )
        );
    }
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + FIELD_8, DONT_FREE_BUFFER);
}

// Typed from 004a4bd0
pub fn bgs_primitive_destruct(e: &mut Engine, this: Ptr) {
    const BGS_PRIMITIVE_VTABLE: u32 = 0x0101_e72c;
    const POINTER_2C: u32 = 0x2c;
    const POINTER_28: u32 = 0x28;
    const POINTER_24: u32 = 0x24;
    let base = this.addr();
    e.mem.set_u32(base, BGS_PRIMITIVE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_4c50,
        crate::forms::file_records::ni_pointer_invoke_ni_pointer_assign(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + POINTER_2C))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + POINTER_28))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + POINTER_24))
    );
}

// Typed from 004a8030
pub fn bgssceneinfo_query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_B8: u32 = 0xb8;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B8))
    );
    crate::forms::unplaced_a_005::read_word_24(e, data)
}

// Typed from 004a8050
pub fn bgssceneinfo_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_B8: u32 = 0xb8;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B8))
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, data)
    )
}

// Typed from 004a8070
pub fn bgssceneinfo_query_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_B8: u32 = 0xb8;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B8))
    );
    engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(data))
    )
}

// Typed from 004a8090
pub fn bgssceneinfo_get_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_B8: u32 = 0xb8;
    const SLOT: u32 = 0x90;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B8))
    );
    e.vcall(data, SLOT, &args![]).u32()
}

// Typed from 004a8ab0
pub fn bgssceneinfo_get_fatigue(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD_B8: u32 = 0xb8;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B8))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8ae0,
        crate::forms::actor_base_data::fatigue(e, crate::word_as(data))
    )
}

// Typed from 004a95d0
pub fn bgssceneinfo_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const TEXTURE_USER_DATA_MAP_VTABLE: u32 = 0x0101_ecec;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_97e0,
        crate::forms::scene_info::texture_data_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), TEXTURE_USER_DATA_MAP_VTABLE);
    this
}

// Typed from 004a9600
pub fn bgssceneinfo_construct_2(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const CELL_FLAG_MAP_VTABLE: u32 = 0x0101_ed0c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_98e0,
        crate::forms::scene_info::cell_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), CELL_FLAG_MAP_VTABLE);
    this
}

// Typed from 004a9bf0
pub fn bgssceneinfo_construct_3(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const TEXTURE_FLAG_MAP_VTABLE: u32 = 0x0101_ed6c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9c50,
        crate::forms::scene_info::texture_flag_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), TEXTURE_FLAG_MAP_VTABLE);
    this
}

// Typed from 004a9cc0
pub fn bgssceneinfo_destruct(e: &mut Engine, this: Ptr) {
    const TEXTURE_FLAG_MAP_VTABLE: u32 = 0x0101_ed6c;
    e.mem.set_u32(this.addr(), TEXTURE_FLAG_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9d20,
        crate::forms::lifecycle::bgssceneinfo_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004a9e00
pub fn bgssceneinfo_construct_4(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
    e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
    let reserve = reserve.max(size);
    if reserve != 0 {
        let buffer = e.vcall(this.addr(), SLOT, &args![reserve]).u32();
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), reserve);
    }
    if size != 0 {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_9ab0,
            crate::forms::file_records::bgssceneinfo_construct(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
    }
}

// Typed from 004a9e90
pub fn bgssceneinfo_construct_5(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const ACTOR_FLAG_MAP_VTABLE: u32 = 0x0101_edc0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9ef0,
        crate::forms::scene_info::actor_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), ACTOR_FLAG_MAP_VTABLE);
    this
}

// Typed from 004a9f60
pub fn bgssceneinfo_destruct_2(e: &mut Engine, this: Ptr) {
    const ACTOR_FLAG_MAP_VTABLE: u32 = 0x0101_edc0;
    e.mem.set_u32(this.addr(), ACTOR_FLAG_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9fc0,
        crate::forms::components::bgssceneinfo_destruct(e, crate::word_as(this))
    );
}

// Typed from 004aa020
pub fn bgssceneinfo_construct_6(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const INT_MAP_VTABLE: u32 = 0x0101_ee00;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a080,
        crate::forms::scene_info::int_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), INT_MAP_VTABLE);
    this
}

// Typed from 004aa0f0
pub fn bgssceneinfo_destruct_3(e: &mut Engine, this: Ptr) {
    const INT_MAP_VTABLE: u32 = 0x0101_ee00;
    e.mem.set_u32(this.addr(), INT_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a150,
        crate::forms::components::bgssceneinfo_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004aa1b0
pub fn bgssceneinfo_construct_7(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const LIGHT_INT_MAP_VTABLE: u32 = 0x0101_ee40;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a210,
        crate::forms::scene_info::light_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), LIGHT_INT_MAP_VTABLE);
    this
}

// Typed from 004aa280
pub fn bgssceneinfo_destruct_4(e: &mut Engine, this: Ptr) {
    const LIGHT_INT_MAP_VTABLE: u32 = 0x0101_ee40;
    e.mem.set_u32(this.addr(), LIGHT_INT_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a2e0,
        crate::forms::components::bgssceneinfo_destruct_3(e, crate::word_as(this))
    );
}

// Typed from 004aa340
pub fn tex_user_data_destruct(e: &mut Engine, this: Ptr) {
    const USER_MAP: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a5d0,
        crate::forms::run_004aa340::fn_004aa5d0(e, crate::word_as(this))
    );
    let map = this.byte_add(USER_MAP);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004a_9850,
        crate::scene::string_maps::texture_map_destruct(e, crate::word_as(map))
    );
}

// Typed from 004aa3a0
pub fn update(e: &mut Engine, this: Ptr, node: Ptr, default_user: Ptr, flag: u8) {
    e.mem.set_u32(this.addr(), default_user.addr());
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a3d0,
        crate::forms::run_004aa340::fn_004aa3d0(
            e,
            crate::word_as(this),
            crate::word_as(node),
            crate::word_as(flag)
        )
    );
}

// Typed from 004aa6f0
pub fn get_texture_use_invoke_p_form(e: &mut Engine, texture: Ptr, size: u32, param: Ptr) {
    const P_FORM: u32 = 4;
    let map = Ptr::<()>::new(e.mem.u32(param.addr()));
    if map.is_null() {
        return;
    }
    let form = Ptr::<()>::new(e.mem.u32(param.byte_add(P_FORM).addr()));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a720,
        crate::forms::run_004aa340::fn_004aa720(
            e,
            crate::word_as(map),
            crate::word_as(texture),
            crate::word_as(size),
            crate::word_as(form)
        )
    );
}

// Typed from 004b0da0
pub fn construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    e.mem.set_u32(this.addr(), first);
    e.mem.set_u32(this.addr().wrapping_add(STEP), second);
    e.mem.set_u32(this.addr().wrapping_add(STEP_2), 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_0eb0,
        crate::forms::operations::bs_clone_pools_invoke_step(e, crate::word_as(this))
    );
    this
}

// Typed from 004b0de0
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 4;
    let first = e.mem.u32(this.addr());
    if first == 0 {
        return;
    }
    let second = e.mem.u32(this.addr().wrapping_add(STEP));
    if second == 0 {
        return;
    }
    let singleton = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_0e20,
        crate::forms::methods::update_singleton(e, 1u32)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_0aa0,
        crate::forms::run_004b0aa0::fn_004b0aa0(
            e,
            crate::word_as(singleton),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 004b0eb0
pub fn bs_clone_pools_invoke_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 4;
    let first = e.mem.u32(this.addr());
    if first == 0 {
        return;
    }
    let second = e.mem.u32(this.addr().wrapping_add(STEP));
    if second == 0 {
        return;
    }
    let singleton = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_0e20,
        crate::forms::methods::update_singleton(e, 1u32)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_0910,
        crate::scene::clone_pool::make_clones(
            e,
            crate::word_as(singleton),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 004b0ef0
pub fn interlocked_decrement_invoke_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 8;
    let count = this.addr().wrapping_add(STEP);
    if (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(count))
    ))
    .u32()
        == 0)
        && (!this.is_null())
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_0f40,
            crate::forms::destroy::scalar_deleting_destructor_16(e, crate::word_as(this), 1u32)
        );
    }
}

// Typed from 004b0fc0
pub fn construct_2(e: &mut Engine, this: Ptr, day: u32, month: u32, third: u32) -> Ptr {
    const STEP: u32 = 2;
    let day_of_year = e
        .call(
            0x004b_10f0,
            &args![
                u16::from_le_bytes([day.to_le_bytes()[0], day.to_le_bytes()[1]]),
                u16::from_le_bytes([month.to_le_bytes()[0], month.to_le_bytes()[1]])
            ],
        )
        .u16();
    e.mem.set_u16(this.addr(), day_of_year);
    e.mem.set_u16(
        this.addr().wrapping_add(STEP),
        u16::from_le_bytes([third.to_le_bytes()[0], third.to_le_bytes()[1]]),
    );
    this
}

// Typed from 004b13c0
pub fn get_z_angle_from_vector(e: &mut Engine, vector: Ptr) -> f32 {
    let angle = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_1550,
        crate::forms::component_queries::get_unclamped_z_angle_from_vector(
            e,
            crate::word_as(vector)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_1480,
        crate::forms::inventory_updates::clamp_angle(e, crate::word_as(angle))
    )
}

// Typed from 004b1500
pub fn globalfunc_query(e: &mut Engine, a: f32, b: f32) -> f32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_1520,
        crate::forms::inventory_updates::globalfunc_query_crt_fmod(
            e,
            crate::word_as(a),
            crate::word_as(b)
        )
    )
}

// Typed from 004b5040
pub fn bhk_mouse_spring_action_bhk_mouse_spring_action(e: &mut Engine, this: Ptr, arg: u32) -> Ptr {
    const BHK_MOUSE_SPRING_ACTION_VTABLE: u32 = 0x0101_ffcc;
    const BHK_MOUSE_SPRING_ACTION_OBJECT_COUNT: u32 = 0x0126_8124;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_50c0,
        crate::forms::operations::globalfunc_destruct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BHK_MOUSE_SPRING_ACTION_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7260,
        crate::havok::world_shapes::bhk_mouse_spring_action_init(
            e,
            crate::word_as(this),
            crate::word_as(arg)
        )
    );
    let count = e.mem.u32(BHK_MOUSE_SPRING_ACTION_OBJECT_COUNT);
    e.mem
        .set_u32(BHK_MOUSE_SPRING_ACTION_OBJECT_COUNT, count.wrapping_add(1));
    this
}

// Typed from 004b50c0
pub fn globalfunc_destruct(e: &mut Engine, this: Ptr) -> Ptr {
    const BHK_UNARY_ACTION_VTABLE: u32 = 0x0102_009c;
    const BHK_UNARY_ACTION_OBJECT_COUNT: u32 = 0x0126_8118;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_50f0,
        crate::forms::operations::globalfunc_destruct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BHK_UNARY_ACTION_VTABLE);
    let count = e.mem.u32(BHK_UNARY_ACTION_OBJECT_COUNT);
    e.mem
        .set_u32(BHK_UNARY_ACTION_OBJECT_COUNT, count.wrapping_add(1));
    this
}

// Typed from 004b50f0
pub fn globalfunc_destruct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const BHK_ACTION_VTABLE: u32 = 0x0102_016c;
    const BHK_ACTION_OBJECT_COUNT: u32 = 0x0126_8154;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5120,
        crate::forms::lifecycle::globalfunc_destruct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BHK_ACTION_VTABLE);
    let count = e.mem.u32(BHK_ACTION_OBJECT_COUNT);
    e.mem
        .set_u32(BHK_ACTION_OBJECT_COUNT, count.wrapping_add(1));
    this
}

// Typed from 004b5950
pub fn globalfunc_query_limit(e: &mut Engine, collidable: Ptr) -> u32 {
    const LIMIT: i32 = 2;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5980,
        crate::forms::operations::globalfunc_query_step(e, crate::word_as(collidable))
    ) == LIMIT
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_59c0,
            crate::forms::operations::globalfunc_query_2(e, crate::word_as(collidable))
        )
    } else {
        0
    }
}

// Typed from 004b5980
pub fn globalfunc_query_step(e: &mut Engine, this: Ptr) -> i32 {
    const STEP: u32 = 0x14;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_59a0,
        crate::forms::methods::globalfunc_get_step(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(STEP)))
        )
    )
}

// Typed from 004b59c0
pub fn globalfunc_query_2(e: &mut Engine, collidable: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_59d0,
        crate::forms::methods::globalfunc_get_step_2(e, crate::word_as(collidable))
    )
}

// Typed from 004b59f0
pub fn globalfunc_query_in_order(e: &mut Engine, collidable: Ptr) -> u32 {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5980,
        crate::forms::operations::globalfunc_query_step(e, crate::word_as(collidable))
    ) == 1
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_59c0,
            crate::forms::operations::globalfunc_query_2(e, crate::word_as(collidable))
        )
    } else {
        0
    }
}

// Typed from 004b5a20
pub fn cast_collision_property(e: &mut Engine, object: Ptr) -> u32 {
    const CAST_CLASS: u32 = 0x0120_43f8;
    let property = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5a50,
        crate::forms::file_records::globalfunc_query_world_object_get_property(
            e,
            crate::word_as(object)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(CAST_CLASS), crate::word_as(property))
    )
}

// Typed from 004b5a80
pub fn globalfunc_query_3(e: &mut Engine, object: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5aa0,
        crate::forms::methods::globalfunc_get(e, crate::word_as(object))
    )
}

// Typed from 004b5ad0
pub fn cast_alternate_collision_property(e: &mut Engine, object: Ptr) -> u32 {
    const CAST_CLASS: u32 = 0x0126_8168;
    let property = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5a50,
        crate::forms::file_records::globalfunc_query_world_object_get_property(
            e,
            crate::word_as(object)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(CAST_CLASS), crate::word_as(property))
    )
}

// Typed from 004b9950
pub fn globalfunc_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VERTEX_DIST_MAP_VTABLE: u32 = 0x0102_05b4;
    {
        let arg0 = this;
        let arg1 = hash_size;
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_99b0, crate::forms::impact_records::initialize_buckets(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    e.mem.set_u32(this.addr(), VERTEX_DIST_MAP_VTABLE);
    this
}

// Typed from 004b9cd0
pub fn globalfunc_destruct_3(e: &mut Engine, this: Ptr) {
    const VERTEX_DIST_MAP_VTABLE: u32 = 0x0102_05b4;
    e.mem.set_u32(this.addr(), VERTEX_DIST_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_9d30,
        crate::forms::lifecycle::globalfunc_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004b9d60
pub fn ni_t_map_vertex_dist_new_item(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0xc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004b_9de0,
        crate::dispatch::forward::globalfunc_forward_operator_new(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(STEP)))
        )
    )
}

// Typed from 004be060
pub fn inventorychanges_query(e: &mut Engine, this: Ptr) -> f32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_e080,
        crate::forms::inventory_updates::inventorychanges_get_armor_rating(e, crate::word_as(this))
    )
}

// Typed from 004be2d0
pub fn item_change_get_full_name(e: &mut Engine, this: Ptr) -> u32 {
    const P_CONTAINER_OBJ: u32 = 8;
    const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_TES_FULL_NAME: u32 = 0x0118_3158;
    const NO_NAME_STRING: u32 = 0x011d_35b8;
    let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    let full_name = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TYPE_TES_BOUND_OBJECT, TYPE_TES_FULL_NAME, 0u32],
        )
        .u32();
    if (full_name != 0)
        && (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(full_name))
        ) != 0)
    {
        return engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(full_name))
        );
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(NO_NAME_STRING))
    )
}

// Typed from 004c0bf0
pub fn inventorychanges_test_in_order(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_0c30,
        crate::forms::component_queries::inventorychanges_get_weapon_type(e, crate::word_as(this))
    ) && (!engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_0c60,
        crate::forms::component_queries::inventorychanges_get_weapon_type_2(
            e,
            crate::word_as(this)
        )
    ))
}

// Typed from 004d4de0
pub fn inventorychanges_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const NI_MAP_VTABLE: u32 = 0x0102_0924;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_4e40,
        crate::forms::inventory_stacks::build_form_map(e, crate::word_as(this), size)
    );
    e.mem.set_u32(this.addr(), NI_MAP_VTABLE);
    this
}

// Typed from 004d4eb0
pub fn inventorychanges_destruct(e: &mut Engine, this: Ptr) {
    const NI_MAP_VTABLE: u32 = 0x0102_0924;
    e.mem.set_u32(this.addr(), NI_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_4f10,
        crate::forms::lifecycle::inventorychanges_destruct(e, crate::word_as(this))
    );
}

// Typed from 004d5c60
pub fn misc_stat_manager_increment(e: &mut Engine, id: i32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_5e10,
        crate::forms::record_values::misc_stat_manager_mod_val(
            e,
            crate::word_as(id),
            crate::word_as(1i32)
        )
    );
}

// Typed from 004d5d40
pub fn miscstats_invoke(e: &mut Engine, _this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_5d50,
        crate::forms::miscstats::fn_004d5d50(e)
    );
}

// Typed from 004d62a0
pub fn destruct_4(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const PREVIOUS_MANAGER: u32 = 0x011f_36f8;
    const LAST_MANAGER: u32 = 0x011f_36f4;
    const FIELD_18: u32 = 0x18;
    let base = this.addr();
    let title = e.mem.u32(base + FIELD_2C);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(title))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_7490,
        crate::forms::components::tvm_deleteitem_invoke_offset(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_7470,
        crate::forms::lifecycle::image_list_destroy_invoke_image_list_destroy(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_7440,
        crate::forms::lifecycle::destroy_window_invoke_destroy_window(e, crate::word_as(this))
    );
    e.mem.set_u32(PREVIOUS_MANAGER, 0);
    let cleared = e.mem.u32(PREVIOUS_MANAGER);
    e.mem.set_u32(LAST_MANAGER, cleared);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_9070,
        crate::forms::operations::destruct_5(e, crate::word_as(Ptr::<()>::new(base + FIELD_18)))
    );
}

// Typed from 004d85a0
pub fn query_in_order(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let entry = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_85d0,
        crate::forms::operations::query_in_order_2(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a40,
        crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(entry))
    )
}

// Typed from 004d85d0
pub fn query_in_order_2(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let inner = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if inner == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_8610,
            crate::forms::methods::query_offset(
                e,
                crate::word_as(Ptr::<()>::new(inner)),
                crate::word_as(index)
            )
        )
    }
}

// Typed from 004d8630
pub fn query_in_order_3(e: &mut Engine, this: Ptr) -> u32 {
    let inner = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    let entry = if inner == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_8670,
            crate::forms::methods::get_offset_4(e, crate::word_as(Ptr::<()>::new(inner)))
        )
    };
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a40,
        crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(entry))
    )
}

// Typed from 004d8fa0
pub fn construct_3(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const RECORD: u32 = 0x0102_0fe4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_9000,
        crate::forms::methods::construct(e, crate::word_as(this), crate::word_as(size))
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 004d9070
pub fn destruct_5(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0102_0fe4;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_90d0,
        crate::forms::lifecycle::destruct_8(e, crate::word_as(this))
    );
}

// Typed from 004d9100
pub fn construct_4(e: &mut Engine, this: Ptr, capacity: u32, growth: u32) -> Ptr {
    const RECORD: u32 = 0x0102_1024;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004d_9210, crate::forms::methods::construct_2(e, crate::word_as(this), crate::word_as(u16::from_le_bytes([capacity.to_le_bytes()[0], capacity.to_le_bytes()[1]])), crate::word_as(u16::from_le_bytes([growth.to_le_bytes()[0], growth.to_le_bytes()[1]]))); words this, u16::from_le_bytes([capacity.to_le_bytes()[0], capacity.to_le_bytes()[1]]), u16::from_le_bytes([growth.to_le_bytes()[0], growth.to_le_bytes()[1]]));
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 004de420
pub fn setting_t_ini_pref_setting_collection_destructor(e: &mut Engine, this: Ptr) {
    const SETTING_T_INI_PREF_VTABLE: u32 = 0x0102_2738;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), SETTING_T_INI_PREF_VTABLE);
    let collection = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e490,
        crate::forms::operations::ini_pref_setting_collection_read_global(e)
    ))
    .ptr::<()>();
    e.vcall(collection.addr(), SLOT, &args![this]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4950,
        crate::magic::effect_processing::effectitem_destruct(e, crate::word_as(this))
    );
}

// Typed from 004de490
pub fn ini_pref_setting_collection_read_global(e: &mut Engine) -> Ptr {
    const INI_PREF_SETTING_COLLECTION_INSTANCE: u32 = 0x011f_35a0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e4a0,
        crate::forms::operations::ini_pref_setting_collection_initialize_globals(e)
    );
    Ptr::<()>::new(e.mem.u32(INI_PREF_SETTING_COLLECTION_INSTANCE))
}

// Typed from 004de4a0
pub fn ini_pref_setting_collection_initialize_globals(e: &mut Engine) {
    const INI_PREF_SETTING_COLLECTION_INSTANCE: u32 = 0x011f_35a0;
    const INI_PREF_SETTING_COLLECTION_SIZE: u32 = 0x114;
    if e.mem.u32(INI_PREF_SETTING_COLLECTION_INSTANCE) != 0 {
        return;
    }
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(INI_PREF_SETTING_COLLECTION_SIZE))
    ))
    .ptr::<()>();
    let instance = if block.is_null() {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_e530,
            crate::forms::lifecycle::ini_pref_setting_collection_construct(
                e,
                crate::word_as(block)
            )
        )
        .addr()
    };
    e.mem
        .set_u32(INI_PREF_SETTING_COLLECTION_INSTANCE, instance);
}

// Typed from 004f9db0
pub fn bgs_debris_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0102_4834;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0102_4818;
    const FIELD_1C: u32 = 0x1c;
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u32(this.addr() + FIELD_18, RECORD_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_9e30,
        crate::forms::run_004f9b80::fn_004f9e30(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + FIELD_1C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 004faa00
pub fn construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_aa20,
        crate::forms::inventory_updates::clear_offset(e, crate::word_as(this))
    );
    this
}

// Typed from 004fc160
pub fn tes_form_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FORM_PART_OFFSET: u32 = 0x14;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_c170,
        crate::forms::destroy::scalar_deleting_destructor_23(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(FORM_PART_OFFSET))),
            crate::word_as(flags)
        )
    ))
    .ptr::<()>()
}

// Typed from 004fc1a0
pub fn destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const MODEL_PART_OFFSET: u32 = 0x44;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_c170,
        crate::forms::destroy::scalar_deleting_destructor_23(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(MODEL_PART_OFFSET))),
            crate::word_as(flags)
        )
    ))
    .ptr::<()>()
}

// Typed from 004fc2e0
pub fn bgsplaceablewater_construct(e: &mut Engine, this: Ptr) {
    let flags = engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4700, crate::havok::unplaced_a_006::island_entities_array(e, crate::word_as(this)); registers this).u32();
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3170,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_clear_field_4(
            e,
            crate::word_as(flags)
        )
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c360, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c380, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_2(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c3a0, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_3(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c3c0, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_4(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c3e0, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_5(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c400, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_6(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c450, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_7(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c470, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_8(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_c490, crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_9(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_c420, crate::forms::methods::bgsplaceablewater_invoke_set_flag_bits(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
}

// Typed from 004fce60
pub fn bgs_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FULL_NAME: u32 = 0x30;
    const MODEL: u32 = 0x3c;
    const PRELOADABLE: u32 = 0x54;
    const DESTRUCTIBLE: u32 = 0x58;
    const VTABLE: u32 = 0x0102_51ac;
    const FULL_NAME_VTABLE: u32 = 0x0102_5198;
    const MODEL_VTABLE: u32 = 0x0102_5174;
    const PRELOADABLE_VTABLE: u32 = 0x0102_515c;
    const DESTRUCTIBLE_VTABLE: u32 = 0x0102_5148;
    const DATA: u32 = 0x60;
    const MUZZLE_FLASH_MODEL: u32 = 0xb4;
    const FORM_TYPE_PROJECTILE: u32 = 0x33;
    let object = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(object + FULL_NAME))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(object + MODEL))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_9d90,
        crate::forms::lifecycle::bgs_preloadable_construct(e, crate::word_as(object + PRELOADABLE))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(object + DESTRUCTIBLE)
        )
    );
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + FULL_NAME, FULL_NAME_VTABLE);
    e.mem.set_u32(object + MODEL, MODEL_VTABLE);
    e.mem.set_u32(object + PRELOADABLE, PRELOADABLE_VTABLE);
    e.mem.set_u32(object + DESTRUCTIBLE, DESTRUCTIBLE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_cc00,
        crate::forms::lifecycle::bgs_projectile_data_query_data_defaults(
            e,
            crate::word_as(this.byte_add(DATA))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(
            e,
            crate::word_as(object + MUZZLE_FLASH_MODEL)
        )
    );
    e.call(0x004f_15a0, &args![this, FORM_TYPE_PROJECTILE]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d050,
        crate::forms::inventory_updates::bgsprojectile_update_data_pointer(e, crate::word_as(this))
    );
    this
}

// Typed from 004fcf80
pub fn bgsprojectile_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_51ac;
    const FULL_NAME: u32 = 0x30;
    const FULL_NAME_VTABLE: u32 = 0x0102_5198;
    const MODEL: u32 = 0x3c;
    const MODEL_VTABLE: u32 = 0x0102_5174;
    const PRELOADABLE: u32 = 0x54;
    const PRELOADABLE_VTABLE: u32 = 0x0102_515c;
    const DESTRUCTIBLE: u32 = 0x58;
    const DESTRUCTIBLE_VTABLE: u32 = 0x0102_5148;
    const MUZZLE_FLASH_MODEL: u32 = 0xb4;
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + FULL_NAME, FULL_NAME_VTABLE);
    e.mem.set_u32(object + MODEL, MODEL_VTABLE);
    e.mem.set_u32(object + PRELOADABLE, PRELOADABLE_VTABLE);
    e.mem.set_u32(object + DESTRUCTIBLE, DESTRUCTIBLE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d090,
        crate::forms::inventory_updates::bgsprojectile_set_muzzle_flash_model(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(
            e,
            crate::word_as(object + MUZZLE_FLASH_MODEL)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(object + DESTRUCTIBLE)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(object + MODEL))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(
            e,
            crate::word_as(object + FULL_NAME)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 004fde40
pub fn check_projectile_and_actor(
    e: &mut Engine,
    this: Ptr,
    projectile_reference: u32,
    actor_reference: u32,
    byte_argument: u8,
    fourth: u32,
    fifth: u32,
) -> bool {
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const TYPE_ACTOR: u32 = 0x0118_46d4;
    const TYPE_PROJECTILE: u32 = 0x0118_9dbc;
    const ARGUMENT: u32 = 0x200;
    const SLOT: u32 = 0x320;
    let actor = e
        .call(
            0x00ec_43fb,
            &args![
                actor_reference,
                0u32,
                TYPE_TES_OBJECT_REFR,
                TYPE_ACTOR,
                0u32
            ],
        )
        .u32();
    let projectile = e
        .call(
            0x00ec_43fb,
            &args![
                projectile_reference,
                0u32,
                TYPE_TES_OBJECT_REFR,
                TYPE_PROJECTILE,
                0u32
            ],
        )
        .u32();
    if (actor == 0) || (projectile == 0) {
        return false;
    }
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(projectile))
    );
    if (engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004f_df20,
        crate::dispatch::forward::bgsprojectile_forward_flags_test(
            e,
            crate::word_as(Ptr::<()>::new(base))
        )
    ) && (!engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4d00,
        crate::cell_refs::methods::modelloader_get_offset_2(
            e,
            crate::word_as(projectile),
            crate::word_as(ARGUMENT)
        )
    ))) && e.vcall(projectile, SLOT, &args![actor, 0u32]).bool()
    {
        return true;
    }
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(projectile))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004f_df40,
        crate::dispatch::forward::bgsprojectile_forward_flags_test_2(
            e,
            crate::word_as(Ptr::<()>::new(base))
        )
    ) {
        return e
            .call(
                0x0050_f670,
                &args![
                    this,
                    projectile_reference,
                    actor_reference,
                    u32::from(byte_argument),
                    fourth,
                    fifth
                ],
            )
            .bool();
    }
    false
}

// Typed from 004fede0
pub fn bgs_talking_activator_is_radio_station(e: &mut Engine, form: Ptr) -> bool {
    const TALKING_ACTIVATOR_TYPE: u32 = 0x16;
    if form.is_null() {
        return false;
    }
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() != TALKING_ACTIVATOR_TYPE {
        return false;
    }
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_edc0,
        crate::forms::lifecycle::bgstalkingactivator_query_form_call_4011_d0(
            e,
            crate::word_as(form)
        )
    )
    .to_le_bytes()[0])
        != 0
}

// Typed from 004fee20
pub fn bgstalkingactivator_test_activator_test_5113_d0(e: &mut Engine, this: Ptr) -> bool {
    ((engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_edc0,
        crate::forms::lifecycle::bgstalkingactivator_query_form_call_4011_d0(
            e,
            crate::word_as(this)
        )
    )
    .to_le_bytes()[0])
        != 0)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_13d0,
            crate::forms::methods::get_mask_3(e, crate::word_as(this))
        )
}

// Typed from 004fee60
pub fn bgstalkingactivator_test_form_type(e: &mut Engine, form: Ptr) -> bool {
    const TALKING_ACTIVATOR_TYPE: u32 = 0x16;
    if form.is_null() || (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() != TALKING_ACTIVATOR_TYPE) {
        return false;
    }
    ((engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_edc0,
        crate::forms::lifecycle::bgstalkingactivator_query_form_call_4011_d0(
            e,
            crate::word_as(form)
        )
    )
    .to_le_bytes()[0])
        != 0)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_ee20,
            crate::forms::operations::bgstalkingactivator_test_activator_test_5113_d0(
                e,
                crate::word_as(form)
            )
        )
}

// Typed from 004ffba0
pub fn destruct_7(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0102_5914;
    const FIELD_30: u32 = 0x30;
    const RECORD_2: u32 = 0x0102_58fc;
    const FIELD_3C: u32 = 0x3c;
    const RECORD_3: u32 = 0x0102_58d8;
    const FIELD_5C: u32 = 0x5c;
    const RECORD_4: u32 = 0x0102_58c4;
    const FIELD_68: u32 = 0x68;
    const RECORD_5: u32 = 0x0102_58b0;
    const FIELD_70: u32 = 0x70;
    const RECORD_6: u32 = 0x0102_58a0;
    const FIELD_90: u32 = 0x90;
    const RECORD_7: u32 = 0x0102_5888;
    const FIELD_98: u32 = 0x98;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_30, RECORD_2);
    e.mem.set_u32(base + FIELD_3C, RECORD_3);
    e.mem.set_u32(base + FIELD_5C, RECORD_4);
    e.mem.set_u32(base + FIELD_68, RECORD_5);
    e.mem.set_u32(base + FIELD_70, RECORD_6);
    e.mem.set_u32(base + FIELD_90, RECORD_7);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_fc90,
        crate::forms::lifecycle::pre_subclass_window_destruct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + FIELD_98))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0640,
        crate::forms::lifecycle::tes_object_acti_destruct(e, crate::word_as(this))
    );
}

// Typed from 00500960
pub fn terminal_menu_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_64: u32 = 0x64;
    const P_DISPLAY_NOTE: u32 = 0x6c;
    const P_SUB_MENU: u32 = 0x70;
    const C_FLAGS: u32 = 0x74;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + FIELD_8))
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_a0f0,
        crate::scripts::tesscript::script_script(e, crate::word_as(base + FIELD_10))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(base + FIELD_64))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(base + FIELD_10), false); words base + FIELD_10, false);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(base + FIELD_10))
    );
    let header = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, Ptr::new(base + FIELD_10))
    );
    e.mem.set_u8(header + FIELD_10, 0);
    e.mem.set_u32(this.byte_add(P_DISPLAY_NOTE).addr(), 0);
    e.mem.set_u32(this.byte_add(P_SUB_MENU).addr(), 0);
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    this
}

// Typed from 00501270
pub fn bgs_terminal_get_hack_mini_game_value(e: &mut Engine, this: Ptr, reference: u32) -> i32 {
    const STEP: u32 = 4;
    const LIMIT: i32 = 0xc;
    const VALUE: i32 = 0xc;
    let level = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_11a0,
        crate::forms::terminal::hack_lock_level(e, crate::word_as(this), crate::word_as(reference))
    );
    let doubled = level << 1;
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    );
    let value =
        i32::from_ne_bytes((((id & 1).wrapping_add(doubled)).wrapping_add(STEP)).to_ne_bytes());
    if value > LIMIT {
        VALUE
    } else {
        value
    }
}

// Typed from 00501830
pub fn terminal_menu_item_run_result_script(e: &mut Engine, this: Ptr, reference: u32) {
    const FIELD_10: u32 = 0x10;
    let script = this.addr() + FIELD_10;
    let header = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, Ptr::new(script))
    );
    e.mem.set_u8(header + FIELD_10, 0);
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let locals = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8830,
        crate::extra_data::access::script_locals(e, crate::word_as(extra))
    );
    e.call(0x005a_c1e0, &args![script, reference, locals, 0u32, 1u32]);
}

// Typed from 00501a80
pub fn bgsterminal_invoke_extra_data(e: &mut Engine, this: Ptr, reference: u32, level: u32) {
    const C_DIFFICULTY: u32 = 0xa4;
    const MASK: u32 = 0xff;
    if reference == 0 {
        return;
    }
    let difficulty = u32::from(e.mem.u8(this.byte_add(C_DIFFICULTY).addr()));
    let value = if (level == difficulty)
        && (!engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_15d0,
            crate::forms::records::bgs_terminal_c_flags_bit_1_set(e, crate::word_as(this))
        )) {
        u32::MAX
    } else {
        level & MASK
    };
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_bf80, crate::extra_data::cell_data::set_lock_override(e, crate::word_as(extra), crate::word_as(value)); words extra, value);
}

// Typed from 00501c30
pub fn text_differs(e: &mut Engine, this: Ptr, text: u32) -> bool {
    !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_1c60,
        crate::forms::operations::text_matches(e, crate::word_as(this), crate::word_as(text))
    )
}

// Typed from 00501c60
pub fn text_matches(e: &mut Engine, this: Ptr, text: u32) -> bool {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0050_1c90, crate::forms::methods::query(e, crate::word_as(this), crate::word_as(text), crate::word_as(1u8)); words this, text, 1u8)
        == 0
}

// Typed from 00503d40
pub fn tes_casino_chips_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0102_63dc;
    const FIELD_30: u32 = 0x30;
    const RECORD_2: u32 = 0x0102_63c4;
    const FIELD_3C: u32 = 0x3c;
    const RECORD_3: u32 = 0x0102_63a0;
    const FIELD_5C: u32 = 0x5c;
    const RECORD_4: u32 = 0x0102_6380;
    const FIELD_68: u32 = 0x68;
    const RECORD_5: u32 = 0x0102_636c;
    const FIELD_78: u32 = 0x78;
    const RECORD_6: u32 = 0x0102_634c;
    const FIELD_80: u32 = 0x80;
    const RECORD_7: u32 = 0x0102_6338;
    const FIELD_88: u32 = 0x88;
    const RECORD_8: u32 = 0x0102_6324;
    const FIELD_94: u32 = 0x94;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_30, RECORD_2);
    e.mem.set_u32(base + FIELD_3C, RECORD_3);
    e.mem.set_u32(base + FIELD_5C, RECORD_4);
    e.mem.set_u32(base + FIELD_68, RECORD_5);
    e.mem.set_u32(base + FIELD_78, RECORD_6);
    e.mem.set_u32(base + FIELD_80, RECORD_7);
    e.mem.set_u32(base + FIELD_88, RECORD_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0050_3e70,
        crate::dispatch::forward::forward_to_member_set_string(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + FIELD_94))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b520,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_destruct(
            e,
            crate::word_as(base + FIELD_88)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(base + FIELD_80)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7d0,
        crate::forms::component_parts::value_form_destruct(e, crate::word_as(base + FIELD_78))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a1a0,
        crate::forms::lifecycle::bgs_message_icon_destruct(e, crate::word_as(base + FIELD_68))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(base + FIELD_5C))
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
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00504570
pub fn tes_form_destruct_3(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0102_6574;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0102_6560;
    const FIELD_164: u32 = 0x164;
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0xb;
    const ARGUMENT_3: u32 = 0x0048_e2e0;
    const FIELD_24: u32 = 0x24;
    const ARGUMENT_4: u32 = 0x20;
    const ARGUMENT_5: u32 = 0xa;
    const ARGUMENT_6: u32 = 0x0048_a490;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0050_4620,
        crate::dispatch::forward::tescasinochips_forward_to_member_memset(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + FIELD_164),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + FIELD_24),
            crate::word_as(ARGUMENT_4),
            crate::word_as(ARGUMENT_5),
            crate::word_as(ARGUMENT_6)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005050d0
pub fn initialize_data_construct(e: &mut Engine, this: Ptr) {
    const FIELD_58: u32 = 0x58;
    const ARGUMENT: u32 = 0x5c;
    const FIELD_B4: u32 = 0xb4;
    const ARGUMENT_2: u32 = 0x54;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT_3: u32 = 0x40;
    let base = this.addr();
    let source = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0050_5000,
        crate::dispatch::forward::tes_combat_style_forward_lookup_form(e)
    );
    if source != 0 {
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(source))
        )
        .addr();
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(base + FIELD_58),
                crate::word_as(data),
                crate::word_as(ARGUMENT)
            )
        );
        let data = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_b360,
            crate::pathing::point::member_b4(e, crate::word_as(source))
        )
        .addr();
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(base + FIELD_B4),
                crate::word_as(data),
                crate::word_as(ARGUMENT_2)
            )
        );
        let data = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(source))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(base + FIELD_18),
                crate::word_as(data),
                crate::word_as(ARGUMENT_3)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(base + FIELD_58),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(base + FIELD_B4),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT_2)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(base + FIELD_18),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT_3)
            )
        );
    }
}

// Typed from 00505db0
pub fn initialize_data_invoke_data(e: &mut Engine, this: Ptr) {
    let data = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_6510,
        crate::forms::effect_shader::data_defaults(e, crate::word_as(Ptr::<()>::new(data)))
    );
}

// Typed from 005064d0
pub fn teseffectshader_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_94: u32 = 0x94;
    const FIELD_A0: u32 = 0xa0;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_94)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_A0)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_6510,
        crate::forms::effect_shader::data_defaults(e, crate::word_as(this))
    );
    this
}

// Typed from 005077c0
pub fn tes_effect_shader_start_particle_shader(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    flag: u32,
    time: u32,
) -> u32 {
    if flag == 0 {
        return 0;
    }
    let shader = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_68d0,
        crate::shader::particle_programs::start(e, crate::word_as(first), crate::word_as(second))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7060,
        crate::forms::effect_shader::setup_particle_shader(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(shader)),
            crate::word_as(flag)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_6e00,
        crate::shader::particle_data::init(
            e,
            crate::word_as(shader),
            crate::word_as(engine_core::x87::x87_quiet_bits(time))
        )
    );
    shader
}

// Typed from 00507da0
pub fn query_in_order_4(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    step: f32,
    time: f32,
    active: bool,
) -> f32 {
    let lower = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_01e0,
        crate::ai::run_008cfbc0::speed(e, crate::word_as(this))
    );
    let upper = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_4930,
        crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))
    );
    let second_span = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7e10,
        crate::forms::fields::read_f32_at_8c(e, crate::word_as(this))
    );
    let decay_span = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_a4e0,
        crate::pathing::builder_accessors::initial_heading(e, crate::word_as(this))
    );
    let first_span = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_b8e0,
        crate::forms::fallout_shared::float_88(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_82b0,
        crate::forms::run_00507d80::fn_005082b0(
            e,
            crate::word_as(this),
            crate::word_as(engine_core::x87::x87_quiet(value)),
            crate::word_as(engine_core::x87::x87_quiet(step)),
            crate::word_as(engine_core::x87::x87_quiet(time)),
            crate::word_as(active),
            crate::word_as(first_span),
            crate::word_as(decay_span),
            crate::word_as(second_span),
            crate::word_as(upper),
            crate::word_as(lower)
        )
    )
}

// Typed from 00508090
pub fn query_in_order_5(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    step: f32,
    time: f32,
    active: bool,
) -> f32 {
    let lower = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_9350,
        crate::ai::combat_utilities::sectors::float_at_38(e, crate::word_as(this))
    );
    let upper = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_7c40,
        crate::ai::combat_utilities::los::float_at_6c(e, crate::word_as(this))
    );
    let second_span = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8100,
        crate::forms::fields::read_f32_at_30(e, crate::word_as(this))
    );
    let decay_span = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8120,
        crate::forms::fields::read_f32_at_34(e, crate::word_as(this))
    );
    let first_span = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_9450,
        crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_82b0,
        crate::forms::run_00507d80::fn_005082b0(
            e,
            crate::word_as(this),
            crate::word_as(engine_core::x87::x87_quiet(value)),
            crate::word_as(engine_core::x87::x87_quiet(step)),
            crate::word_as(engine_core::x87::x87_quiet(time)),
            crate::word_as(active),
            crate::word_as(first_span),
            crate::word_as(decay_span),
            crate::word_as(second_span),
            crate::word_as(upper),
            crate::word_as(lower)
        )
    )
}

// Typed from 00508140
pub fn query_in_order_6(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    step: f32,
    time: f32,
    active: bool,
) -> f32 {
    let lower = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_dac0,
        crate::ai::fields::combatprocedureattackmelee_read_f32_at_60(e, crate::word_as(this))
    );
    let upper = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_b860,
        crate::forms::fallout_shared::float_70(e, crate::word_as(this))
    );
    let second_span = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_81b0,
        crate::forms::fields::read_f32_at_58(e, crate::word_as(this))
    );
    let decay_span = engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_9b20,
        crate::sky::precipitation::float_at_5c(e, crate::word_as(this))
    );
    let first_span = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009d_1b50,
        crate::ai::methods::combatprocedureattackranged_get_step_3(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_82b0,
        crate::forms::run_00507d80::fn_005082b0(
            e,
            crate::word_as(this),
            crate::word_as(engine_core::x87::x87_quiet(value)),
            crate::word_as(engine_core::x87::x87_quiet(step)),
            crate::word_as(engine_core::x87::x87_quiet(time)),
            crate::word_as(active),
            crate::word_as(first_span),
            crate::word_as(decay_span),
            crate::word_as(second_span),
            crate::word_as(upper),
            crate::word_as(lower)
        )
    )
}

// Typed from 00508f90
pub fn tes_furniture_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_68: u32 = 0x68;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    {
        let arg0 = this.addr() + FIELD_68;
        let arg1 = this;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_8be0, crate::forms::impact_records::bgs_destructible_object_form_init_item(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_9350,
        crate::forms::inventory_updates::tes_furniture_verify_markers(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 0050a1d0
pub fn tes_form_start_form(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const FIELD_48: u32 = 0x48;
    const ARGUMENT: u32 = 0x20;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(base + FIELD_30),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT)
        )
    );
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_a120,
            crate::forms::file_records::invoke_offset(
                e,
                crate::word_as(Ptr::<()>::new(base + FIELD_48))
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + FIELD_48),
            crate::word_as(ARGUMENT)
        )
    );
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_a120,
            crate::forms::file_records::invoke_offset(
                e,
                crate::word_as(Ptr::<()>::new(base + FIELD_48))
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0050cf20
pub fn tes_object_ligh_save(e: &mut Engine, this: Ptr) {
    const FIELD_3C: u32 = 0x3c;
    const SIG_MODL: u32 = 0x4c44_4f4d;
    const SIG_MODT: u32 = 0x5444_4f4d;
    const SIG_MODS: u32 = 0x5344_4f4d;
    const FIELD_78: u32 = 0x78;
    const FIELD_94: u32 = 0x94;
    const FIELD_A8: u32 = 0xa8;
    const MASK: u32 = 2;
    const FIELD_30: u32 = 0x30;
    const FIELD_5C: u32 = 0x5c;
    const SIG_ICON: u32 = 0x4e4f_4349;
    const FIELD_68: u32 = 0x68;
    const SIG_MICO: u32 = 0x4f43_494d;
    const MASK_2: u32 = 0xffff_ffdf;
    const FIELD_9C: u32 = 0x9c;
    const ARGUMENT: u32 = 0x18;
    const FIELD_B4: u32 = 0xb4;
    const SIG_FNAM: u32 = 0x4d41_4e46;
    const FIELD_B8: u32 = 0xb8;
    const SIG_SNAM: u32 = 0x4d41_4e53;
    let base = this.addr();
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
            crate::word_as(base + FIELD_3C),
            crate::word_as(SIG_MODL),
            crate::word_as(SIG_MODT),
            crate::word_as(SIG_MODS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(base + FIELD_78))
    );
    {
        let arg0 = base + FIELD_94;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7f20, crate::forms::impact_records::bgs_destructible_object_form_save(e, crate::word_as(arg0)); registers arg0)
    };
    if (e.mem.u32(base + FIELD_A8) & MASK) != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_7010,
            crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_30))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e370,
            crate::forms::methods::tes_texture_save(
                e,
                crate::word_as(base + FIELD_5C),
                crate::word_as(SIG_ICON)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a240,
            crate::forms::methods::bgs_message_icon_save(
                e,
                crate::word_as(base + FIELD_68),
                crate::word_as(SIG_MICO)
            )
        );
    } else {
        let flags = e.mem.u32(base + FIELD_A8) & MASK_2;
        e.mem.set_u32(base + FIELD_A8, flags);
        e.mem.set_u32(base + FIELD_9C, u32::MAX);
    }
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0040_1500, crate::forms::fields::read_byte_order_flag(e); registers ).u32().to_le_bytes()[0]) != 0 {
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_3dc0, crate::pathing::navmesh_loadsave::data_chunk_byte_swap(e, crate::word_as(base + FIELD_9C)));
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + FIELD_9C),
            crate::word_as(ARGUMENT)
        )
    );
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0040_1500, crate::forms::fields::read_byte_order_flag(e); registers ).u32().to_le_bytes()[0]) != 0 {
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_3dc0, crate::pathing::navmesh_loadsave::data_chunk_byte_swap(e, crate::word_as(base + FIELD_9C)));
    }
    let fade = engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_B4));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(SIG_FNAM), crate::word_as(fade))
    );
    let sound = e.mem.u32(base + FIELD_B8);
    if sound != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, sound)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(SIG_SNAM), crate::word_as(id))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0050e620
pub fn test_3(e: &mut Engine, this: Ptr, value: u8) -> bool {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0050_e640, crate::forms::methods::get_offset_12(e, crate::word_as(this), crate::word_as(value)); words this, value)
}

// Typed from 0050e680
pub fn query_step(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const STEP: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e4f0,
        crate::forms::components::query_step(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),
            crate::word_as(argument)
        )
    )
}

// Typed from 00510110
pub fn invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_02e0,
        crate::forms::run_0050fe50::fn_005102e0(e, crate::word_as(this))
    );
}

// Typed from 005102b0
pub fn query_offset(e: &mut Engine, this: Ptr, node: u32) -> u32 {
    const FIELD_8: u32 = 8;
    let tail = e.mem.u32(this.addr() + FIELD_8);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_01e0,
        crate::forms::run_0050fe50::fn_005101e0(
            e,
            crate::word_as(this),
            crate::word_as(tail),
            crate::word_as(node)
        )
    )
}

// Typed from 005103a0
pub fn query_c_string_length(e: &mut Engine, this: Ptr, needle: u32, position: u32) -> u32 {
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(needle))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_03d0,
        crate::forms::file_records::query_string_data(
            e,
            crate::word_as(this),
            crate::word_as(needle),
            crate::word_as(position),
            crate::word_as(length)
        )
    )
}

// Typed from 00517500
pub fn tes_object_door_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0102_b1fc;
    const FIELD_30: u32 = 0x30;
    const RECORD_2: u32 = 0x0102_b1e4;
    const FIELD_3C: u32 = 0x3c;
    const RECORD_3: u32 = 0x0102_b1c0;
    const FIELD_5C: u32 = 0x5c;
    const RECORD_4: u32 = 0x0102_b1ac;
    const FIELD_68: u32 = 0x68;
    const RECORD_5: u32 = 0x0102_b198;
    const FIELD_70: u32 = 0x70;
    const RECORD_6: u32 = 0x0102_b188;
    const FIELD_88: u32 = 0x88;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_30, RECORD_2);
    e.mem.set_u32(base + FIELD_3C, RECORD_3);
    e.mem.set_u32(base + FIELD_5C, RECORD_4);
    e.mem.set_u32(base + FIELD_68, RECORD_5);
    e.mem.set_u32(base + FIELD_70, RECORD_6);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0051_7610,
        crate::dispatch::forward::forward_6(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + FIELD_88))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(base + FIELD_68)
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
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f740,
        crate::forms::object::bound_anim_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00517630
pub fn query_object_proxy(e: &mut Engine, this: Ptr) -> u32 {
    const VALUE: u32 = 5;
    let proxy = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if proxy == 0 {
        VALUE
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_7670,
            crate::forms::operations::query_plus_e0(e, crate::word_as(Ptr::<()>::new(proxy)))
        )
    }
}

// Typed from 00517670
pub fn query_plus_e0(e: &mut Engine, this: Ptr) -> u32 {
    let member = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(this))
    )
    .addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0051_7690,
        crate::dispatch::forward::forward_to_member_package_target_get_targ_type(
            e,
            crate::word_as(Ptr::<()>::new(member))
        )
    )
}

// Typed from 00517fa0
pub fn tesobjectdoor_get_bool(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u8 = 2;
    const FIELD_84: u32 = 0x84;
    ((e.mem.u8(this.addr() + FIELD_84)) & ARGUMENT) != 0
}

// Typed from 00517fd0
pub fn tesobjectdoor_get_bool_2(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u8 = 4;
    const FIELD_84: u32 = 0x84;
    ((e.mem.u8(this.addr() + FIELD_84)) & ARGUMENT) != 0
}

// Typed from 00518000
pub fn tes_object_door_is_minimal_use(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u8 = 8;
    const FIELD_84: u32 = 0x84;
    ((e.mem.u8(this.addr() + FIELD_84)) & ARGUMENT) != 0
}

// Typed from 00518080
pub fn tes_object_door_is_sliding_door(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u8 = 0x10;
    const FIELD_84: u32 = 0x84;
    ((e.mem.u8(this.addr() + FIELD_84)) & ARGUMENT) != 0
}

// Typed from 00519230
pub fn clear_2(e: &mut Engine, this: Ptr, bits: u32, set: u8) {
    const STEP: u32 = 0xc;
    if set != 0 {
        let flags = e.mem.u32(this.addr().wrapping_add(STEP));
        e.mem.set_u32(this.addr().wrapping_add(STEP), flags | bits);
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_9270,
            crate::forms::methods::clear_step(e, crate::word_as(this), crate::word_as(bits))
        );
    }
}

// Typed from 00519bf0
pub fn tesobjectdoor_destruct(e: &mut Engine, this: Ptr) {
    const POINTER_MAP_VTABLE: u32 = 0x0102_b3d0;
    e.mem.set_u32(this.addr(), POINTER_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_9c50,
        crate::forms::lifecycle::tesobjectdoor_destruct(e, crate::word_as(this))
    );
}

// Typed from 0051d000
pub fn tesobjecttree_invoke_argument_3(e: &mut Engine, this: Ptr, mode: u16) {
    const ARGUMENT_3: u16 = 7;
    engine_core::typed_call!(
        super::FAMILY,
        0x0051_d020,
        super::distant_trees::set_billboard_bits(e, this, mode, ARGUMENT_3, 0u16)
    );
}

// Typed from 0051d060
pub fn tesobjecttree_invoke_argument_3_2(e: &mut Engine, this: Ptr, on: u8) {
    const ARGUMENT_3: u16 = 8;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0051_d080, crate::forms::operations::tesobjecttree_initialize_billboard_flags_offset(e, crate::word_as(this), crate::word_as(on), crate::word_as(ARGUMENT_3)); words this, on, ARGUMENT_3);
}

// Typed from 0051d080
pub fn tesobjecttree_initialize_billboard_flags_offset(
    e: &mut Engine,
    this: Ptr,
    on: u8,
    bits: u16,
) {
    const BILLBOARD_FLAGS_OFFSET: u32 = 0xac;
    let at = this.addr().wrapping_add(BILLBOARD_FLAGS_OFFSET);
    let flags = e.mem.u16(at);
    if on != 0 {
        e.mem.set_u16(at, flags | bits);
    } else {
        e.mem.set_u16(at, flags & (!bits));
    }
}

// Typed from 0051d0d0
pub fn bs_shader_texture_set_bs_shader_texture_set(e: &mut Engine, this: Ptr) -> Ptr {
    const SHADER_TEXTURE_SET_VTABLE: u32 = 0x0102_c04c;
    const TEXTURE_NAMES_OFFSET: u32 = 8;
    const TEXTURE_NAME_SIZE: u32 = 8;
    const TEXTURE_NAME_COUNT: u32 = 6;
    const STRING_CONSTRUCT: u32 = 0x0040_37b0;
    const STRING_DESTRUCT: u32 = 0x0040_37d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_d190,
        crate::forms::lifecycle::tesobjecttree_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SHADER_TEXTURE_SET_VTABLE);
    e.call(
        0x00ec_782f,
        &args![
            this.addr().wrapping_add(TEXTURE_NAMES_OFFSET),
            TEXTURE_NAME_SIZE,
            TEXTURE_NAME_COUNT,
            STRING_CONSTRUCT,
            STRING_DESTRUCT
        ],
    );
    this
}

// Typed from 0051d1c0
pub fn bs_shader_texture_set_destruct(e: &mut Engine, this: Ptr) {
    const TEXTURE_NAMES_OFFSET: u32 = 8;
    const TEXTURE_NAME_SIZE: u32 = 8;
    const TEXTURE_NAME_COUNT: u32 = 6;
    const STRING_DESTRUCT: u32 = 0x0040_37d0;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.addr().wrapping_add(TEXTURE_NAMES_OFFSET)),
            crate::word_as(TEXTURE_NAME_SIZE),
            crate::word_as(TEXTURE_NAME_COUNT),
            crate::word_as(STRING_DESTRUCT)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_7090,
        crate::dispatch::forward::bgsprimitive_forward_ni_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0051f4b0
pub fn tesobjectweap_set_data(e: &mut Engine, this: Ptr, value: Ptr) {
    const DATA: u32 = 0xf4;
    const P_PROJECTILE: u32 = 0x24;
    e.mem.set_u32(
        this.byte_add(DATA).byte_add(P_PROJECTILE).addr(),
        value.addr(),
    );
}

// Typed from 0051f590
pub fn tesobjectweap_clear_data(e: &mut Engine, this: Ptr, enable: bool) {
    const DATA: u32 = 0xf4;
    const I_FLAGS_EX: u32 = 0x38;
    const MASK: u32 = 2;
    const VALUE: u32 = 2;
    let data = this.byte_add(DATA);
    let flags = e.mem.u32(data.byte_add(I_FLAGS_EX).addr());
    let flags = if enable {
        flags | MASK
    } else {
        flags & (!VALUE)
    };
    e.mem.set_u32(data.byte_add(I_FLAGS_EX).addr(), flags);
}

// Typed from 00521580
pub fn tesobjectweap_set_data_2(e: &mut Engine, this: Ptr, value: u8) {
    const DATA: u32 = 0xf4;
    const C_NUM_PROJECTILES: u32 = 0x2a;
    e.mem.set_u8(
        this.byte_add(DATA).byte_add(C_NUM_PROJECTILES).addr(),
        value,
    );
}

// Typed from 00524b40
pub fn tesobjectweap_address_of_data(e: &mut Engine, this: Ptr) -> bool {
    const DATA: u32 = 0xf4;
    const C_FLAGS: u32 = 0xc;
    const MASK: u8 = 2;
    (e.mem.u8(this.byte_add(DATA).byte_add(C_FLAGS).addr()) & MASK) != 0
}

// Typed from 00527a00
pub fn bgs_world_location_is_location_loaded(e: &mut Engine, this: Ptr) -> bool {
    const TES_SINGLETON: u32 = 0x011d_ea10;
    let cell = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7900,
        crate::forms::inventory_updates::bgs_world_location_get_cell(e, crate::word_as(this))
    );
    if cell == 0 {
        return false;
    }
    let tes = e.mem.u32(TES_SINGLETON);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(cell), 0u8); words tes, cell, 0u32)
}

// Typed from 00527ba0
pub fn bgs_world_location_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const ARGUMENT: u32 = 0xc;
    const P_SPACE: u32 = 0xc;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let space = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    e.mem.set_u32(this.byte_add(P_SPACE).addr(), space);
    let space = e.mem.u32(this.byte_add(P_SPACE).addr());
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7b20,
        crate::forms::inventory_updates::bgsworldlocation_test_cell_flag_0(
            e,
            crate::word_as(space)
        )
    ) {
        e.mem.set_u32(this.byte_add(P_SPACE).addr(), 0);
    }
}

// Typed from 0052d160
pub fn tesimagespacemodifier_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_d180,
        crate::forms::methods::tesimagespacemodifier_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 00540d10
pub fn teslandtexture_destruct(e: &mut Engine, this: Ptr) {
    const LAND_TEXTURE_VTABLE: u32 = 0x0102_e6c4;
    const FIELD_20: u32 = 0x20;
    e.mem.set_u32(this.addr(), LAND_TEXTURE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0054_0dc0,
        crate::forms::lifecycle::teslandtexture_invoke_grass_list(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + FIELD_20))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00581b00
pub fn tes_weather_init_item(e: &mut Engine, this: Ptr) {
    const IMAGE_SPACE_MODIFIERS: u32 = 0x18;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    {
        let arg0 = Ptr::<()>::new(this.addr() + IMAGE_SPACE_MODIFIERS);
        let arg1 = this;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0058_20a0, crate::forms::impact_records::resolve_weather(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00581be0
pub fn tes_weather_clear_data(e: &mut Engine, this: Ptr) {
    const SOUND_LIST: u32 = 0x1f8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_1f50,
        crate::forms::record_values::tesweather_invoke_operator_delete(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + SOUND_LIST))
        )
    );
}

// Typed from 00581fd0
pub fn base_form_component_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const MODIFIABLE_COUNT_FORM_VTABLE: u32 = 0x0103_1838;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), MODIFIABLE_COUNT_FORM_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_2000,
        crate::forms::actor_forms::tes_image_space_modifiable_count_form_initialize_data_component(
            e,
            crate::word_as(this)
        )
    );
    this
}

// Typed from 0058b6c0
pub fn invoke_setter(e: &mut Engine, this: Ptr, index: u32) {
    const FORM_ARRAY: u32 = 0x2c;
    if (e.mem.u32(this.addr() + FORM_ARRAY)) == 0 {
        return;
    }
    let next = e
        .call(0x0058_b630, &args![this, index.wrapping_add(1)])
        .ptr::<()>();
    let previous = e
        .call(0x0058_b630, &args![this, index.wrapping_sub(1)])
        .ptr::<()>();
    if !next.is_null() {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7dc0,
            crate::ai::records::low_process_set_item_being_used(
                e,
                crate::word_as(next),
                crate::word_as(previous)
            )
        );
    }
    let array = e.mem.u32(this.addr() + FORM_ARRAY);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0048_6b80,
        crate::scene::containers::words_remove_at(e, crate::word_as(array), crate::word_as(index))
    );
    let array = e.mem.u32(this.addr() + FORM_ARRAY);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bdc0, crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(array)); registers array);
}

// Typed from 0058b7d0
pub fn destruct_8(e: &mut Engine, this: Ptr) {
    const MEMBER: u32 = 0x18;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0058_b830,
        crate::dispatch::forward::forward_member_destruct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + MEMBER))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0058_b450,
        crate::dispatch::forward::forward_7(e, crate::word_as(this))
    );
}

// Typed from 0058bc30
pub fn ni_t_array_construct(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const CAMERA_PATH_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0103_2750;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0058_bcc0, crate::forms::methods::construct_3(e, crate::word_as(this), crate::word_as(u16::from_le_bytes([max_size.to_le_bytes()[0], max_size.to_le_bytes()[1]])), crate::word_as(u16::from_le_bytes([grow_by.to_le_bytes()[0], grow_by.to_le_bytes()[1]]))); words this, u16::from_le_bytes([max_size.to_le_bytes()[0], max_size.to_le_bytes()[1]]), u16::from_le_bytes([grow_by.to_le_bytes()[0], grow_by.to_le_bytes()[1]]));
    e.mem
        .set_u32(this.addr(), CAMERA_PATH_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 0058f820
pub fn bgsimpactdataset_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const MAP_VTABLE: u32 = 0x0103_3470;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_f880,
        crate::forms::methods::bgsimpactdataset_construct(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 0058f900
pub fn bgsimpactdataset_destruct(e: &mut Engine, this: Ptr) {
    const MAP_VTABLE: u32 = 0x0103_3470;
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_f960,
        crate::forms::methods::bgsimpactdataset_destruct(e, crate::word_as(this))
    );
}

// Typed from 0058fa90
pub fn bgs_list_form_destruct(e: &mut Engine, this: Ptr) {
    const LIST_FORM_VTABLE: u32 = 0x0103_34b4;
    const FIELD_18: u32 = 0x18;
    e.mem.set_u32(this.addr(), LIST_FORM_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_fb00,
        crate::forms::components::bgslistform_update_list_remove_all(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.byte_add(FIELD_18)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00590610
pub fn bgs_message_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0103_37c4;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0103_37ac;
    const FIELD_24: u32 = 0x24;
    const RECORD_3: u32 = 0x0103_3794;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    e.mem.set_u32(base + FIELD_24, RECORD_3);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_06d0,
        crate::forms::lifecycle::clear_data_invoke_in_order(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005923c0
pub fn bgs_texture_set_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0103_3d1c;
    const FIELD_30: u32 = 0x30;
    const RECORD_2: u32 = 0x0103_3c7c;
    const TEXTURES: u32 = 0x38;
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 6;
    const TEXTURE_DESTRUCTOR: u32 = 0x0048_e2e0;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_30, RECORD_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_24d0,
        crate::forms::entry_conditions::clear_data_clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + TEXTURES),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2),
            crate::word_as(TEXTURE_DESTRUCTOR)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_7090,
        crate::dispatch::forward::bgsprimitive_forward_ni_object_destruct(
            e,
            crate::word_as(base + FIELD_30)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0059b940
pub fn tes_form_destruct_4(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0103_4b4c;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0103_4b38;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_b9c0,
        crate::forms::lifecycle::tes_caravan_deck_destruct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005a67e0
pub fn tesloadscreen_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0103_66cc;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0103_66ac;
    const FIELD_24: u32 = 0x24;
    const RECORD_3: u32 = 0x0103_6694;
    const FIELD_38: u32 = 0x38;
    const FIELD_2C: u32 = 0x2c;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    e.mem.set_u32(base + FIELD_24, RECORD_3);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_6880,
        crate::forms::operations::tesloadscreen_clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + FIELD_38))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + FIELD_2C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e2e0,
        crate::forms::component_parts::texture_destruct(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005a6880
pub fn tesloadscreen_clear(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_6e50,
        crate::forms::record_values::tesloadscreen_invoke_operator_delete(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + FIELD_34, 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 005e6540
pub fn bgsentrypointfunction_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ACTIVATE_CHOICE_VTABLE: u32 = 0x0104_6340;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_5C: u32 = 0x5c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6420,
        crate::forms::fields::bgsentrypointfunction_write_function_data_vtable_1(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), ACTIVATE_CHOICE_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_a0f0,
        crate::scripts::tesscript::script_script(e, crate::word_as(this.addr() + FIELD_8))
    );
    e.mem.set_u16(this.addr() + FIELD_5C, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6c30,
        crate::forms::lifecycle::bgsentrypointfunction_clear(e, crate::word_as(this))
    );
    this
}

// Typed from 005e6600
pub fn bgsentrypointfunction_destruct(e: &mut Engine, this: Ptr) {
    const ACTIVATE_CHOICE_VTABLE: u32 = 0x0104_6340;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this.addr(), ACTIVATE_CHOICE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6c60,
        crate::forms::methods::bgs_entry_point_function_data_activate_choice_set_label(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::NULL)
        )
    );
    e.call(0x005a_a1a0, &args![this.addr() + FIELD_8]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6470,
        crate::forms::fields::bgsentrypointfunction_write_function_data_vtable_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 005e6760
pub fn bgs_entry_point_function_data_one_value_save(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const CHUNK_EPFD: u32 = 0x4446_5045;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6250,
        crate::forms::methods::bgsentrypointfunction_invoke_add_byte_chunk(e, crate::word_as(this))
    );
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + FIELD_4));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_EPFD), crate::word_as(value))
    );
}

// Typed from 005e6ab0
pub fn bgs_entry_point_function_data_leveled_list_save(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const CHUNK_EPFD: u32 = 0x4446_5045;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6250,
        crate::forms::methods::bgsentrypointfunction_invoke_add_byte_chunk(e, crate::word_as(this))
    );
    let list = e.mem.u32(this.addr() + FIELD_4);
    if list != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, list)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(CHUNK_EPFD),
                crate::word_as(id)
            )
        );
    }
}

// Typed from 005e6e50
pub fn bgs_entry_point_function_data_activate_choice_save(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const CHUNK_EPF2: u32 = 0x3246_5045;
    const FIELD_5C: u32 = 0x5c;
    const CHUNK_EPF3: u32 = 0x3346_5045;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6250,
        crate::forms::methods::bgsentrypointfunction_invoke_add_byte_chunk(e, crate::word_as(this))
    );
    let label = e.mem.u32(this.addr() + FIELD_4);
    if (label != 0)
        && (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(label))
        ) != 0)
    {
        let label = e.mem.u32(this.addr() + FIELD_4);
        let length = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(label))
        );
        let label = e.mem.u32(this.addr() + FIELD_4);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(CHUNK_EPF2),
                crate::word_as(label),
                crate::word_as(length.wrapping_add(1))
            )
        );
    }
    let word = u32::from(e.mem.u16(this.addr() + FIELD_5C));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5950,
        crate::forms::tesform::add_chunk_half(e, crate::word_as(CHUNK_EPF3), crate::word_as(word))
    );
    let script = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_be00,
        crate::scripts::tesscript::script_save_result_script(e, crate::word_as(script))
    );
}

// Typed from 005e9130
pub fn bgsnote_update_p_note_data(e: &mut Engine, this: Ptr, sound: u32) {
    const P_NOTE_DATA: u32 = 0x6c;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(this))
    ) == 0
    {
        e.mem.set_u32(this.byte_add(P_NOTE_DATA).addr(), sound);
    }
}

// Typed from 005e9190
pub fn bgsnote_invoke_limit(e: &mut Engine, this: Ptr, value: u32) {
    const LIMIT: i32 = 2;
    const P_NOTE_DATA: u32 = 0x6c;
    const SLOT: u32 = 8;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(this))
    ) == LIMIT
    {
        let data = e.mem.u32(this.byte_add(P_NOTE_DATA).addr());
        e.vcall(data, SLOT, &args![value]);
    }
}

// Typed from 005e9200
pub fn bgsnote_invoke_p_note_data(e: &mut Engine, this: Ptr, value: u32) {
    const P_NOTE_DATA: u32 = 0x6c;
    const SLOT: u32 = 8;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(this))
    ) == 1
    {
        let data = e.mem.u32(this.byte_add(P_NOTE_DATA).addr());
        e.vcall(data, SLOT, &args![value]);
    }
}

// Typed from 005e9270
pub fn bgsnote_update_limit(e: &mut Engine, this: Ptr, topic: u32) {
    const LIMIT: i32 = 3;
    const P_NOTE_DATA: u32 = 0x6c;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(this))
    ) == LIMIT
    {
        e.mem.set_u32(this.byte_add(P_NOTE_DATA).addr(), topic);
    }
}

// Typed from 005e92a0
pub fn bgs_note_get_note_speaker(e: &mut Engine, this: Ptr) -> u32 {
    const LIMIT: i32 = 3;
    const P_SPEAKER: u32 = 0x70;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(this))
    ) == LIMIT
    {
        e.mem.u32(this.byte_add(P_SPEAKER).addr())
    } else {
        0
    }
}

// Typed from 005e92d0
pub fn bgsnote_update_limit_2(e: &mut Engine, this: Ptr, speaker: u32) {
    const LIMIT: i32 = 3;
    const P_SPEAKER: u32 = 0x70;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(this))
    ) == LIMIT
    {
        e.mem.set_u32(this.byte_add(P_SPEAKER).addr(), speaker);
    }
}

// Typed from 005e9800
pub fn bgsperk_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const QUEST_PERK_ENTRY_VTABLE: u32 = 0x0104_6b84;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9530,
        crate::forms::lifecycle::bgsperk_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), QUEST_PERK_ENTRY_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_8, 0);
    e.mem.set_u8(this.addr() + FIELD_C, 0);
    this
}

// Typed from 005e9a70
pub fn bgs_quest_perk_entry_save(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const CHUNK_DATA: u32 = 0x4154_4144;
    const ARGUMENT: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9620,
        crate::forms::actor_forms::bgsperk_update_frame_bytes(
            e,
            crate::word_as(this),
            crate::word_as(0u8)
        )
    );
    let base = this.addr();
    let quest = e.mem.u32(base + FIELD_8);
    if e.mem.u32(base + FIELD_8) != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, quest)
        );
        e.mem.set_u32(base + FIELD_8, id);
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(base + FIELD_8))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(CHUNK_DATA),
            crate::word_as(base + FIELD_8),
            crate::word_as(ARGUMENT)
        )
    );
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(base + FIELD_8))
        );
    }
    e.mem.set_u32(base + FIELD_8, quest);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005e_9690,
        crate::dispatch::forward::bgsperk_forward_add_chunk_empty(e, crate::word_as(this))
    );
}

// Typed from 005e9bd0
pub fn bgsperk_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const ABILITY_PERK_ENTRY_VTABLE: u32 = 0x0104_6c44;
    const FIELD_8: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9530,
        crate::forms::lifecycle::bgsperk_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), ABILITY_PERK_ENTRY_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_8, 0);
    this
}

// Typed from 005e9dd0
pub fn bgs_ability_perk_entry_save(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const CHUNK_DATA: u32 = 0x4154_4144;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9620,
        crate::forms::actor_forms::bgsperk_update_frame_bytes(
            e,
            crate::word_as(this),
            crate::word_as(1u8)
        )
    );
    let ability = e.mem.u32(this.addr() + FIELD_8);
    if ability != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, ability)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(CHUNK_DATA),
                crate::word_as(id)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005e_9690,
        crate::dispatch::forward::bgsperk_forward_add_chunk_empty(e, crate::word_as(this))
    );
}

// Typed from 005e9f60
pub fn bgsperk_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const ENTRY_POINT_PERK_ENTRY_VTABLE: u32 = 0x0104_6d0c;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_A: u32 = 0xa;
    const FIELD_9: u32 = 9;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9530,
        crate::forms::lifecycle::bgsperk_construct(e, crate::word_as(this))
    );
    let base = this.addr();
    e.mem.set_u32(base, ENTRY_POINT_PERK_ENTRY_VTABLE);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, 0);
    e.mem.set_u8(base + FIELD_A, 0);
    e.mem.set_u8(base + FIELD_9, 0);
    this
}

// Typed from 005ea000
pub fn bgsperk_destruct(e: &mut Engine, this: Ptr) {
    const ENTRY_POINT_PERK_ENTRY_VTABLE: u32 = 0x0104_6d0c;
    e.mem.set_u32(this.addr(), ENTRY_POINT_PERK_ENTRY_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_a230,
        crate::forms::operations::bgs_entry_point_perk_entry_clear_data(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9590,
        crate::forms::run_005e::perk_entry_destruct(e, crate::word_as(this))
    );
}

// Typed from 005ea230
pub fn bgs_entry_point_perk_entry_clear_data(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT_2: u32 = 3;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0;
    const FIELD_8: u32 = 8;
    const FIELD_9: u32 = 9;
    const FIELD_A: u32 = 0xa;
    let base = this.addr();
    let conditions = e.mem.u32(base + FIELD_10);
    if conditions != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_a2c0,
            crate::forms::entry_conditions::bgsperk_destruct(
                e,
                crate::word_as(conditions),
                crate::word_as(ARGUMENT_2)
            )
        );
    }
    let data = e.mem.u32(base + FIELD_C);
    if data != 0 {
        e.vcall(data, SLOT, &args![1u32]);
    }
    e.mem.set_u8(base + FIELD_8, 0);
    e.mem.set_u8(base + FIELD_9, 0);
    e.mem.set_u8(base + FIELD_A, 0);
    e.mem.set_u32(base + FIELD_10, 0);
    e.mem.set_u32(base + FIELD_C, 0);
}

// Typed from 005eabb0
pub fn bgsperk_destruct_2(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0104_6ec4;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0104_6eac;
    const FIELD_24: u32 = 0x24;
    const RECORD_3: u32 = 0x0104_6e94;
    const FIELD_2C: u32 = 0x2c;
    const RECORD_4: u32 = 0x0104_6e74;
    const FIELD_48: u32 = 0x48;
    const FIELD_40: u32 = 0x40;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    e.mem.set_u32(base + FIELD_24, RECORD_3);
    e.mem.set_u32(base + FIELD_2C, RECORD_4);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_aca0,
        crate::forms::record_values::bgsperk_invoke_offset(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + FIELD_48))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(base + FIELD_40))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(base + FIELD_2C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005ec5d0
pub fn player_character_update_quest_test(e: &mut Engine, this: Ptr, state: u32) {
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x2000_0000;
    const FIELD_20: u32 = 0x20;
    const PLAYER: u32 = 0x011d_ea3c;
    const LIMIT: u32 = 3;
    let base = this.addr();
    let quest = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(this))
    );
    e.vcall(quest, SLOT, &args![RECORD]);
    if (state == 1) || (e.mem.u32(base + FIELD_20) == 0) {
        if state == 1 {
            if !engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0059_e400,
                crate::scripts::conditions::fn_0059e400(e, crate::word_as(quest))
            ) {
                engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_c9c0, crate::scripts::quest::fn_0060c9c0(e, crate::word_as(quest), 1u8); words quest, 1u32);
                let player = e.mem.u32(PLAYER);
                if engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_bb50,
                    crate::scripts::commands::c::fn_005cbb50(e, crate::word_as(player))
                ) == 0
                {
                    let player = e.mem.u32(PLAYER);
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0095_29d0,
                        crate::ai::methods::player_character_set_active_quest(
                            e,
                            crate::word_as(player),
                            crate::word_as(quest)
                        )
                    );
                }
            }
            let text = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_c330,
                crate::forms::methods::bgsquestobjective_get_c_display_text(
                    e,
                    crate::word_as(this)
                )
            );
            e.call(0x0077_a5b0, &args![text, 0u32, 0u32]);
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_c6e0,
                crate::forms::methods::test_quest_flags(e, crate::word_as(Ptr::<()>::new(quest)))
            ) {
                e.call(0x0077_a480, &args![quest]);
                engine_core::typed_call!(crate::forms::FAMILY, 0x005e_c700, crate::forms::methods::clear_2(e, crate::word_as(Ptr::<()>::new(quest)), crate::word_as(1u8)); words Ptr::<()>::new(quest), 1u8);
            }
        }
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_2a20,
            crate::ai::actor_state::playercharacter_update_frame_bytes(
                e,
                crate::word_as(player),
                crate::word_as(this)
            )
        );
    }
    if ((state == LIMIT) && (e.mem.u32(base + FIELD_20) == 1))
        && (!engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0059_e400,
            crate::scripts::conditions::fn_0059e400(e, crate::word_as(quest))
        ))
    {
        let text = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_c330,
            crate::forms::methods::bgsquestobjective_get_c_display_text(e, crate::word_as(this))
        );
        e.call(0x0077_a5b0, &args![text, 1u32, 0u32]);
    }
    e.mem.set_u32(base + FIELD_20, state);
}

// Typed from 005ec8f0
pub fn test_4(e: &mut Engine, this: Ptr, other: u32) -> bool {
    !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_c760,
        crate::forms::ragdoll::same_foot(e, this.addr(), other)
    )
}

// Typed from 005ece20
pub fn test_5(e: &mut Engine, this: Ptr, other: u32) -> bool {
    !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_cd10,
        crate::forms::ragdoll::same_look(e, this.addr(), other)
    )
}

// Typed from 005ed1b0
pub fn test_6(e: &mut Engine, this: Ptr, other: u32) -> bool {
    !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_d160,
        crate::forms::ragdoll::same_grab(e, this.addr(), other)
    )
}

// Typed from 005ed760
pub fn construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_40: u32 = 0x40;
    e.mem.set_u8(this.addr(), 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_d790,
        crate::forms::entry_conditions::initialize_offset_2(
            e,
            crate::word_as(this.addr() + FIELD_4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ee30,
        crate::forms::unplaced_a_005::recipes_ragdoll::short_array_construct(
            e,
            crate::word_as(this.addr() + FIELD_40)
        )
    );
    this
}

// Typed from 005ed850
pub fn construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    e.mem.set_u8(this.addr(), 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_d8c0,
        crate::forms::actor_forms::initialize_count(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_4))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ede0,
        crate::forms::unplaced_a_005::recipes_ragdoll::string_array_construct(
            e,
            crate::word_as(this.addr() + FIELD_20)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_efc0,
        crate::forms::unplaced_a_005::recipes_ragdoll::leg_array_construct(
            e,
            crate::word_as(this.addr() + FIELD_30)
        )
    );
    this
}

// Typed from 005ed9f0
pub fn construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u8(this.addr(), 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(this.addr() + FIELD_4))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_da60,
        crate::forms::components::clear_offset(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_C))
        )
    );
    this
}

// Typed from 005edc30
pub fn tes_form_destruct_5(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0104_70ec;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0104_70c4;
    const FIELD_118: u32 = 0x118;
    const FIELD_F4: u32 = 0xf4;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_90: u32 = 0x90;
    const FIELD_40: u32 = 0x40;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_dfb0,
        crate::forms::ragdoll::clear_groups(e, this.addr())
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_118))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_dbd0,
        crate::forms::lifecycle::destruct_24(e, crate::word_as(Ptr::<()>::new(base + FIELD_F4)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_db70,
        crate::forms::lifecycle::destruct_23(e, crate::word_as(Ptr::<()>::new(base + FIELD_D0)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_db10,
        crate::forms::lifecycle::destruct_22(e, crate::word_as(Ptr::<()>::new(base + FIELD_90)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005e_daf0,
        crate::dispatch::forward::forward_to_member_7(
            e,
            crate::word_as(Ptr::<()>::new(base + FIELD_40))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005ef1a0
pub fn bgsragdoll_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const LOOK_IK_ARRAY_VTABLE: u32 = 0x0104_730c;
    e.mem.set_u32(this.addr(), LOOK_IK_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_fb30,
        crate::forms::bgsragdoll::fn_005efb30(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    this
}

// Typed from 005ef380
pub fn bgsragdoll_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const GRAB_IK_ARRAY_VTABLE: u32 = 0x0104_7320;
    e.mem.set_u32(this.addr(), GRAB_IK_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_fd40,
        crate::forms::bgsragdoll::fn_005efd40(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    this
}

// Typed from 005f60e0
pub fn update_offset_2(e: &mut Engine, this: Ptr, amount: u32) {
    const FIELD_6C: u32 = 0x6c;
    let at = this.addr() + FIELD_6C;
    let value = e.mem.u32(at).wrapping_add(amount);
    e.mem.set_u32(at, value);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005f_5800,
        crate::dispatch::forward::call_slot_48(e, crate::word_as(this))
    );
}

// Typed from 005f6e20
pub fn tesclass_test_is_valid_skill(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x20;
    let skill = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_6dd0,
        crate::forms::methods::tesclass_address_of_c_training_skill(e, crate::word_as(this))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_f060,
        crate::forms::ai_form::is_skill(e, crate::word_as(skill))
    ) {
        true
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_6df0,
            crate::forms::methods::tesclass_update_is_valid_skill(
                e,
                crate::word_as(this),
                crate::word_as(ARGUMENT)
            )
        );
        false
    }
}

// Typed from 005f7b80
pub fn tescreature_destruct(e: &mut Engine, this: Ptr) {
    const FLAGS_OBJECT_OFFSET_30: u32 = 0x30;
    const ARGUMENT: u32 = 0x100;
    const FIELD_128: u32 = 0x128;
    const FIELD_15C: u32 = 0x15c;
    let base = this.addr();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(base + FLAGS_OBJECT_OFFSET_30),
            crate::word_as(ARGUMENT)
        )
    ) {
        let sounds = e.mem.u32(base + FIELD_128);
        if sounds != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_7bf0,
                crate::forms::methods::tescreature_destruct(
                    e,
                    crate::word_as(Ptr::<()>::new(sounds)),
                    1u32
                )
            );
        }
        e.mem.set_u32(base + FIELD_128, 0);
    }
    e.mem.set_u8(base + FIELD_15C, u8::MAX);
}

// Typed from 005f9140
pub fn tescreature_update_form_flags_test(e: &mut Engine, this: Ptr, sound: u32) {
    const FLAGS_OBJECT_OFFSET_30: u32 = 0x30;
    const ARGUMENT: u32 = 0x100;
    const FIELD_128: u32 = 0x128;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(base + FLAGS_OBJECT_OFFSET_30),
            crate::word_as(ARGUMENT)
        )
    ) {
        if sound != 0 {
            let sounds = e.mem.u32(base + FIELD_128);
            if sounds != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_7bf0,
                    crate::forms::methods::tescreature_destruct(
                        e,
                        crate::word_as(Ptr::<()>::new(sounds)),
                        1u32
                    )
                );
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dd50, crate::forms::actor_base_data::set_flag_bit(e, crate::word_as(base + FIELD_30), crate::word_as(ARGUMENT), 0u8, 1u8); words base + FIELD_30, ARGUMENT, 0u32, 1u32);
            e.mem.set_u32(base + FIELD_128, sound);
        }
    } else {
        e.mem.set_u32(base + FIELD_128, sound);
    }
}

// Typed from 005fc3a0
pub fn copy_eyes_from_form(e: &mut Engine, this: Ptr, source: u32) {
    const CAST_SOURCE: u32 = 0x0118_3028;
    const EYES_TYPE: u32 = 0x0118_6388;
    let other = e
        .call(
            0x00ec_43fb,
            &args![source, 0u32, CAST_SOURCE, EYES_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let flag = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_c4d0,
        crate::forms::methods::tes_eyes_get_offset(e, crate::word_as(Ptr::<()>::new(other)))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_c4f0, crate::forms::components::tes_eyes_set(e, crate::word_as(this), crate::word_as(u8::from(flag))); words this, u8::from(flag));
    let flag = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_c530,
        crate::forms::methods::tes_eyes_get_offset_2(e, crate::word_as(Ptr::<()>::new(other)))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_c550, crate::forms::components::tes_eyes_clear(e, crate::word_as(this), crate::word_as(u8::from(flag))); words this, u8::from(flag));
    let flag = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_c590,
        crate::forms::methods::tes_eyes_get_offset_3(e, crate::word_as(Ptr::<()>::new(other)))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_c5b0, crate::forms::components::tes_eyes_clear_2(e, crate::word_as(this), crate::word_as(u8::from(flag))); words this, u8::from(flag));
}

// Typed from 005ff560
pub fn invoke_set_idle_previous(e: &mut Engine, this: Ptr, index: u32) {
    const FIELD_40: u32 = 0x40;
    if (e.mem.u32(this.addr() + FIELD_40)) == 0 {
        return;
    }
    let next = e
        .call(0x005f_f4d0, &args![this, index.wrapping_add(1)])
        .u32();
    let previous = e
        .call(0x005f_f4d0, &args![this, index.wrapping_sub(1)])
        .u32();
    if next != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0067_3400,
            crate::ai::fields::low_process_set_second_generic_location(
                e,
                crate::word_as(next),
                crate::word_as(previous)
            )
        );
    }
    let children = e.mem.u32(this.addr() + FIELD_40);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0048_6b80,
        crate::scene::containers::words_remove_at(
            e,
            crate::word_as(children),
            crate::word_as(index)
        )
    );
    let children = e.mem.u32(this.addr() + FIELD_40);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bdc0, crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(children)); registers children);
}

// Typed from 005ff5d0
pub fn invoke_offset(e: &mut Engine, this: Ptr, form: u32) {
    const FIELD_40: u32 = 0x40;
    if (form != 0) && ((e.mem.u32(this.addr() + FIELD_40)) != 0) {
        let index = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_f520,
            crate::forms::methods::ni_form_array_get_index_for_form_2(
                e,
                crate::word_as(this),
                crate::word_as(form)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_f560,
            crate::forms::operations::invoke_set_idle_previous(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
    }
}

// Typed from 005ffaf0
pub fn tes_idle_manager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x25;
    const MANAGER_LOADED_IDLE_ARRAY: u32 = 0x18;
    const MANAGER_INITIALIZED: u32 = 0x14;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0ad0, crate::forms::lifecycle::ni_t_string_map_copy_construct(e, crate::word_as(this), crate::word_as(ARGUMENT), crate::word_as(1u8)); words this, ARGUMENT, 1u8);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0d10,
        crate::forms::lifecycle::ni_t_array_construct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + MANAGER_LOADED_IDLE_ARRAY)),
            0u32,
            1u32
        )
    );
    e.mem.set_u8(this.addr() + MANAGER_INITIALIZED, 0);
    this
}

// Typed from 005ffb60
pub fn tes_idle_manager_destruct(e: &mut Engine, this: Ptr) {
    const MANAGER_LOADED_IDLE_ARRAY: u32 = 0x18;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_fd20,
        crate::forms::idle_manager::release_all(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005f_fbd0,
        crate::dispatch::forward::tesidlemanager_forward(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + MANAGER_LOADED_IDLE_ARRAY))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0b00,
        crate::forms::operations::tesidlemanager_destruct(e, crate::word_as(this))
    );
}

// Typed from 00600b00
pub fn tesidlemanager_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0104_a040;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0060_0d70,
        crate::dispatch::forward::tesidlemanager_forward_2(e, crate::word_as(this))
    );
}

// Typed from 00600e50
pub fn ni_t_map_base_destruct(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_VTABLE: u32 = 0x0104_a090;
    e.mem.set_u32(this.addr(), NI_T_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0eb0,
        crate::forms::lifecycle::tesidlemanager_destruct(e, crate::word_as(this))
    );
}

// Typed from 00600fd0
pub fn ni_t_string_template_map_copy_construct(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    copy: u8,
) -> Ptr {
    const STRING_MAP_VTABLE: u32 = 0x0104_a0d0;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_10a0, crate::forms::operations::ni_t_map_copy_construct(e, crate::word_as(this), crate::word_as(size), crate::word_as(copy)); words this, size, copy);
    e.mem.set_u32(this.addr(), STRING_MAP_VTABLE);
    this
}

// Typed from 006010a0
pub fn ni_t_map_copy_construct(e: &mut Engine, this: Ptr, size: u32, copy: u8) -> Ptr {
    const STRING_TEMPLATE_MAP_VTABLE: u32 = 0x0104_a070;
    const MAP_COPY_KEYS: u32 = 0x10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_10d0,
        crate::forms::operations::ni_t_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), STRING_TEMPLATE_MAP_VTABLE);
    e.mem.set_u8(this.addr() + MAP_COPY_KEYS, copy);
    this
}

// Typed from 006010d0
pub fn ni_t_map_base_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const MAP_VTABLE: u32 = 0x0104_a090;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1100,
        crate::forms::methods::construct_5(e, crate::word_as(this), crate::word_as(size))
    );
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 006041d0
pub fn tesnpc_get_race_height(e: &mut Engine, this: Ptr) -> f32 {
    let race = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(this))
    );
    if race != 0 {
        let sex = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(this))
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_4210, crate::forms::actor_inventory::race_height(e, crate::word_as(Ptr::<()>::new(race)), crate::word_as(sex)); registers Ptr::<()>::new(race), sex).f32()
    } else {
        0.0
    }
}

// Typed from 0060b340
pub fn tesnpc_update_nrows(e: &mut Engine, this: Ptr, rows: u32, columns: u32) {
    const NROWS: u32 = 0x18;
    const NCOLS: u32 = 0x1c;
    e.mem.set_u32(this.byte_add(NROWS).addr(), rows);
    e.mem.set_u32(this.byte_add(NCOLS).addr(), columns);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_b3f0,
        crate::forms::operations::tesnpc_invoke(
            e,
            crate::word_as(this),
            crate::word_as(rows.wrapping_mul(columns))
        )
    );
}

// Typed from 0060b3f0
pub fn tesnpc_invoke(e: &mut Engine, this: Ptr, count: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_b410,
        crate::forms::actor_forms::tesnpc_update_vector_size(
            e,
            crate::word_as(this),
            crate::word_as(count),
            crate::word_as(0.0f32)
        )
    );
}

// Typed from 0060b8a0
pub fn tesnpc_query_offset(
    e: &mut Engine,
    this: Ptr,
    destination: u32,
    count: u32,
    value: Ptr,
) -> u32 {
    const FIELD_8: u32 = 8;
    const STRIDE: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_bc10,
        crate::forms::npc::fn_0060bc10(
            e,
            crate::word_as(destination),
            crate::word_as(count),
            crate::word_as(value.addr()),
            crate::word_as(this.addr() + FIELD_8)
        )
    );
    destination.wrapping_add(count.wrapping_mul(STRIDE))
}

// Typed from 0060b8e0
pub fn tesnpc_query(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_b900,
        crate::forms::components::tesnpc_initialize(e, crate::word_as(this), crate::word_as(count))
    );
    this
}

// Typed from 0060b9e0
pub fn ni_t_array_construct_2(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const VTABLE_NI_T_PRIMITIVE_ARRAY: u32 = 0x0104_aae8;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_bd20, crate::forms::methods::tesnpc_construct_2(e, crate::word_as(this), crate::word_as(u16::from_le_bytes([max_size.to_le_bytes()[0], max_size.to_le_bytes()[1]])), crate::word_as(u16::from_le_bytes([grow_by.to_le_bytes()[0], grow_by.to_le_bytes()[1]]))); words this, u16::from_le_bytes([max_size.to_le_bytes()[0], max_size.to_le_bytes()[1]]), u16::from_le_bytes([grow_by.to_le_bytes()[0], grow_by.to_le_bytes()[1]]));
    e.mem.set_u32(this.addr(), VTABLE_NI_T_PRIMITIVE_ARRAY);
    this
}

// Typed from 0060ba10
pub fn tesnpc_query_m_us_size(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const M_US_SIZE: u32 = 0xa;
    let index = u32::from(e.mem.u16(this.byte_add(M_US_SIZE).addr()));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_bd90,
        crate::forms::methods::tesnpc_query_array_grow(
            e,
            crate::word_as(this),
            crate::word_as(index),
            crate::word_as(value)
        )
    )
}

// Typed from 0060ba40
pub fn bs_simple_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_BS_SCRAP_ARRAY: u32 = 0x0104_aaf0;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_bdd0,
        crate::forms::lifecycle::tesnpc_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_BS_SCRAP_ARRAY);
    let manager = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    let heap = e.call(0x00aa_42e0, &args![manager]).u32();
    e.mem.set_u32(this.addr() + FIELD_10, heap);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0060bae0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_BS_SCRAP_ARRAY: u32 = 0x0104_aaf0;
    e.mem.set_u32(this.addr(), VTABLE_BS_SCRAP_ARRAY);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_bac0,
        crate::forms::lifecycle::tesnpc_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 0060bb40
pub fn tesnpc_query_offset_2(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    last: u32,
    destination: u32,
) -> u32 {
    const FIELD_8: u32 = 8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_be00,
        crate::forms::npc::fn_0060be00(
            e,
            crate::word_as(first),
            crate::word_as(last),
            crate::word_as(destination),
            crate::word_as(this.addr() + FIELD_8)
        )
    )
}

// Typed from 00616a60
pub fn query_in_order_7(e: &mut Engine, this: Ptr, which: i32) -> f32 {
    if which == 1 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_6a20,
            crate::forms::entry_conditions::tes_reputation_get_offset(e, crate::word_as(this))
        )
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_6a40,
            crate::forms::entry_conditions::tes_reputation_get_offset_2(e, crate::word_as(this))
        )
    }
}

// Typed from 00616ce0
pub fn get_response_list_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const P_SPEAKER_IDLE: u32 = 0x20;
    const P_LISTENER_IDLE: u32 = 0x24;
    const P_NEXT: u32 = 0x28;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_6d70,
        crate::forms::lifecycle::response_data_construct(e, crate::word_as(this))
    );
    let text = this.addr() + FIELD_18;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(text),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this.byte_add(P_SPEAKER_IDLE).addr(), 0);
    e.mem.set_u32(this.byte_add(P_LISTENER_IDLE).addr(), 0);
    e.mem.set_u32(this.byte_add(P_NEXT).addr(), 0);
    this
}

// Typed from 00616f40
pub fn tesresponse_test_form_type(
    e: &mut Engine,
    this: Ptr,
    speaker: Ptr,
    quest: u32,
    topic: u32,
    info: u32,
    result: Ptr,
) -> bool {
    const LIMIT: i32 = 0x16;
    const LIMIT_2: i32 = 0x29;
    const LIMIT_3: i32 = 0x2b;
    if speaker.is_null() {
        return false;
    }
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, speaker)
    );
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).i32();
    if (kind == LIMIT) || ((kind > LIMIT_2) && (kind <= LIMIT_3)) {
        let form = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, speaker)
        ));
        return engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_6fa0,
            crate::forms::voice_paths::full_path(e, this, form, quest, topic, info, result)
        );
    }
    false
}

// Typed from 006174d0
pub fn tesresponse_invoke_memcpy(e: &mut Engine, this: Ptr, source: Ptr) {
    const RESPONSE_DATA_SIZE: u32 = 0x18;
    const FIELD_18: u32 = 0x18;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, source)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this),
            crate::word_as(data),
            crate::word_as(RESPONSE_DATA_SIZE)
        )
    );
    let text = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_6de0,
        crate::forms::methods::tes_response_get_response_text(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr() + FIELD_18),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
    let speaker = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, source)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f9c0,
        crate::forms::object::set_word_20(e, crate::word_as(this), crate::word_as(speaker))
    );
    let listener = crate::forms::unplaced_a_005::read_word_24(e, source);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_37c0,
        crate::dispatch::refs::set_date(e, crate::word_as(this), crate::word_as(listener))
    );
}

// Typed from 00617530
pub fn tes_response_load(e: &mut Engine, this: Ptr, file: Ptr) {
    const CHUNK_TRDT: u32 = 0x5444_5254;
    const RESPONSE_DATA_SIZE: u32 = 0x18;
    if file.is_null() {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    ) != CHUNK_TRDT
    {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(this), crate::word_as(RESPONSE_DATA_SIZE)); registers file, this, RESPONSE_DATA_SIZE);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_6c70,
            crate::forms::actor_forms::tesresponse_invoke_byte_swap_word(e, crate::word_as(this))
        );
    }
}

// Typed from 006188c0
pub fn destruct_9(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bf50, crate::forms::unplaced_a_006::info_link_array_destruct(e, crate::word_as(this.addr() + FIELD_1C)); registers this.addr() + FIELD_1C);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_8920,
        crate::forms::operations::invoke_2(e, crate::word_as(this.byte_add(FIELD_4)))
    );
}

// Typed from 00618920
pub fn invoke_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0061_8940,
        crate::dispatch::forward::run_forward(e, crate::word_as(this))
    );
}

// Typed from 00619740
pub fn testopic_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_97c0,
        crate::forms::operations::testopic_construct_2(e, crate::word_as(this.byte_add(FIELD_4)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_bf20,
        crate::forms::lifecycle::testopic_construct_2(e, crate::word_as(this.byte_add(FIELD_1C)))
    );
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + FIELD_2C, 0);
    e.mem.set_u8(base + FIELD_30, 0);
    this
}

// Typed from 006197c0
pub fn testopic_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0104_d338;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_bef0,
        crate::forms::lifecycle::testopic_construct(e, crate::word_as(this), 0u32, 1u32)
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 0061a760
pub fn tes_topic_get_matching_info_ov2(
    e: &mut Engine,
    this: Ptr,
    said: Ptr,
    speaker: u32,
    target: u32,
) -> u32 {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_a790, crate::forms::components::testopic_get_matching_info(e, crate::word_as(this), crate::word_as(said), crate::word_as(speaker), crate::word_as(target), crate::word_as(0u8), 0u32, 0u32); words this, said, speaker, target, 0u8, 0u32, 0u32)
}

// Typed from 0061cc60
pub fn testopicinfo_update(e: &mut Engine, this: Ptr, response: u32) {
    let first = e.mem.u32(this.addr());
    if first == 0 {
        e.mem.set_u32(this.addr(), response);
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_cc90,
            crate::forms::topic_info::link_last(
                e,
                crate::word_as(Ptr::<()>::new(first)),
                crate::word_as(response)
            )
        );
    }
}

// Typed from 0061cf40
pub fn testopicinfo_clear(e: &mut Engine, this: Ptr) {
    const FIELD_23: u32 = 0x23;
    const ARGUMENT: u32 = 4;
    const INFO_FILE_OFFSET: u32 = 0x4c;
    const FIELD_22: u32 = 0x22;
    const FIELD_20: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x46;
    const FIELD_38: u32 = 0x38;
    const FIELD_48: u32 = 0x48;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + FIELD_23),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.set_u32(base + INFO_FILE_OFFSET, 0);
    e.mem.set_u8(base + FIELD_22, 0);
    e.mem.set_u16(base + FIELD_20, u16::MAX);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u32(base + FIELD_38, 0);
    e.mem.set_u32(base + FIELD_48, 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0061_cfd0,
        crate::dispatch::forward::testopicinfo_forward_to_member_string_set(
            e,
            crate::word_as(this),
            crate::word_as(EMPTY_STRING)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9480,
        crate::magic::enchantment_item::set_cost_override(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::task_queue::FAMILY,
        0x0087_ce80,
        crate::task_queue::interface::fn_0087ce80(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::task_queue::FAMILY,
        0x0087_ce80,
        crate::task_queue::interface::fn_0087ce80(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_8040,
        crate::ai::records::low_process_set_generic_location(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );
}

// Typed from 0061d230
pub fn testopicinfo_invoke_shared_responses(e: &mut Engine, _this: Ptr) {
    const SHARED_RESPONSES: u32 = 0x011c_c07c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_cad0,
        crate::forms::topic_info::clear_responses(
            e,
            crate::word_as(Ptr::<()>::new(SHARED_RESPONSES))
        )
    );
}

// Typed from 00644400
pub fn bs_simple_array_construct_2(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
    e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
    let capacity = if size > reserve { size } else { reserve };
    if capacity != 0 {
        let buffer = e.vcall(this.addr(), SLOT, &args![capacity]).u32();
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), capacity);
    }
    if size != 0 {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_4490,
            crate::forms::actor_forms::construct_3(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
    }
}

// Typed from 00647f50
pub fn query(
    e: &mut Engine,
    actor: u32,
    second: u32,
    third: u32,
    fourth: u8,
    fifth: u8,
    sixth: u8,
) -> f32 {
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7d10,
        crate::forms::scales::walk_speed(e, actor, second, third, 0u8, fourth, fifth, sixth)
    );
    f32::from_bits(engine_core::x87::x87_quiet_bits(value.to_bits()))
}

// Typed from 00647f90
pub fn query_2(
    e: &mut Engine,
    actor: u32,
    second: u32,
    third: u32,
    fourth: u8,
    fifth: u8,
    sixth: u8,
) -> f32 {
    let value = e
        .call(
            0x0064_7f00,
            &args![actor, second, third, fourth, fifth, 0u8, sixth],
        )
        .f32();
    f32::from_bits(engine_core::x87::x87_quiet_bits(value.to_bits()))
}

// Typed from 00648bc0
pub fn gameplayformulas_query_combine_first(e: &mut Engine, owner: u32) -> i32 {
    const SLOT: u32 = 0x28;
    const MASK: u32 = 0xffff;
    const SLOT_2: u32 = 0x1c;
    const ARGUMENT: u32 = 9;
    const ARGUMENT_2: u32 = 0xa;
    let level = e.vcall(owner, SLOT, &args![]).u32() & MASK;
    let value = e.vcall(owner, SLOT_2, &args![ARGUMENT]).u32();
    let limited = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(value), crate::word_as(ARGUMENT_2))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x00648c10,
        crate::forms::forms_016::fn_00648c10(
            e,
            crate::word_as(limited),
            crate::word_as(i32::from_ne_bytes(level.to_ne_bytes()))
        )
    )
}

// Typed from 0067f220
pub fn packagelocation_test_form_type_byte(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    second: u32,
    result: Ptr,
) -> bool {
    const LIMIT: u32 = 0x15;
    e.mem.set_u8(result.addr(), 0);
    let reference = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_f2a0,
        crate::forms::package_location::resolve_reference(e, this, crate::word_as(actor))
    );
    if reference.is_null() {
        return false;
    }
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    if form_type != LIMIT {
        return false;
    }
    let object = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_ddb0,
        crate::env::trap::object_listener(e, crate::word_as(reference))
    );
    if object == 0 {
        return true;
    }
    let value = engine_core::typed_call!(crate::env::FAMILY, 0x0062_df20, crate::env::trap::listener_contains(e, crate::word_as(object), crate::word_as(second), crate::word_as(reference)); registers object, second, reference).u8();
    e.mem.set_u8(result.addr(), value);
    true
}

// Typed from 0067f970
pub fn package_location_is_location_generic(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: i32 = 3;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8ca0,
        crate::forms::records::package_location_get_loc_type(e, crate::word_as(this))
    ) > LIMIT
}

// Typed from 00854f00
pub fn ni_t_pointer_map_destruct(e: &mut Engine, this: Ptr) {
    const CHANGES_MAP_VTABLE: u32 = 0x0108_04a8;
    e.mem.set_u32(this.addr(), CHANGES_MAP_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_4f60,
        super::save_maps::clear_changes(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3640,
        crate::forms::record_streams::changes_map_destruct(e, crate::word_as(this))
    );
}

// Typed from 00855130
pub fn change_data_query(e: &mut Engine, this: Ptr, form: Ptr) -> Ptr {
    let key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_5100,
        crate::forms::record_streams::change_data_query_map_get_at(
            e,
            crate::word_as(this),
            crate::word_as(key)
        )
    ))
    .ptr::<()>()
}

// Typed from 008551f0
pub fn tessaveloadgame_test(e: &mut Engine, this: Ptr, form: Ptr, force: u8) -> bool {
    let key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_5220,
        super::save_maps::remove_by_key(e, this, key, force)
    )
}

// Typed from 00856c70
pub fn tes_save_load_game_remove_changes(e: &mut Engine, this: Ptr, form: Ptr, force: u8) {
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(form))
    ) {
        let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_51f0, crate::forms::operations::tessaveloadgame_test(e, crate::word_as(changes), crate::word_as(form), crate::word_as(force)); words changes, form, force);
    }
}

// Typed from 00857320
pub fn tessaveloadgame_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    e.mem.set_u32(this.addr(), 0);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.byte_add(FIELD_4))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_72f0,
        crate::forms::methods::tessaveloadgame_construct(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_10))
        )
    );
    this
}

// Typed from 008579b0
pub fn tessaveloadgame_invoke_memcpy(e: &mut Engine, this: Ptr, data: Ptr, size: u32) {
    const M_P_BUFFER: u32 = 0x14;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(buffer),
            crate::word_as(data),
            crate::word_as(size)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_7bd0,
        crate::forms::methods::tessaveloadgame_set_m_p_buffer(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
}

// Typed from 008579e0
pub fn tessaveloadgame_invoke_memcpy_2(e: &mut Engine, this: Ptr, data: Ptr, size: u32) {
    const M_P_BUFFER: u32 = 0x14;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(data),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_7bd0,
        crate::forms::methods::tessaveloadgame_set_m_p_buffer(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
}

// Typed from 008586a0
pub fn tes_save_load_game_write_file(e: &mut Engine, this: Ptr, file: Ptr, buffer: Ptr, size: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_7b50,
        crate::forms::components::tessaveloadgame_update_file_write(
            e,
            crate::word_as(this),
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    );
}

// Typed from 008586d0
pub fn tessaveloadgame_query(e: &mut Engine, this: Ptr, file: Ptr, buffer: Ptr, size: u32) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0085_7ba0,
        crate::dispatch::forward::tessaveloadgame_forward_file_read(
            e,
            crate::word_as(this),
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    )
}

// Typed from 008598d0
pub fn tessaveloadgame_invoke_log_error(e: &mut Engine, this: Ptr, form_id: u32) {
    const MSG_CELL_REFERENCE_NO_FLAG: u32 = 0x0108_0864;
    let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
    let change_data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_5100,
        crate::forms::record_streams::change_data_query_map_get_at(
            e,
            crate::word_as(changes),
            crate::word_as(form_id)
        )
    ))
    .ptr::<()>();
    if !change_data.is_null() {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, change_data)
        );
        e.call(0x005b_5e40, &args![MSG_CELL_REFERENCE_NO_FLAG]);
    }
}

// Typed from 0085a240
pub fn tessaveloadgame_query_create_form_of_type(
    e: &mut Engine,
    this: Ptr,
    form_id: u32,
    form_type: u8,
) -> Ptr {
    const SLOT: u32 = 0x128;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_a290,
        crate::forms::operations::tessaveloadgame_invoke_lookup_form(
            e,
            crate::word_as(this),
            crate::word_as(form_id)
        )
    );
    let form = e
        .call(0x0067_0b90, &args![u32::from(form_type)])
        .ptr::<()>();
    e.vcall(form.addr(), SLOT, &args![form_id, 1u32]);
    form
}

// Typed from 0085a290
pub fn tessaveloadgame_invoke_lookup_form(e: &mut Engine, this: Ptr, form_id: u32) {
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    if form != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_a2e0,
            crate::forms::components::tes_save_load_game_delete_form(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(form))
            )
        );
    } else {
        let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
        engine_core::typed_call!(
            super::FAMILY,
            0x0085_5220,
            super::save_maps::remove_by_key(e, changes, form_id, 1u8)
        );
    }
}

// Typed from 0085f2b0
pub fn tessaveloadgame_invoke_m_p_attached_animation_map(
    e: &mut Engine,
    this: Ptr,
    form: Ptr,
    size: u16,
) {
    const M_P_ATTACHED_ANIMATION_MAP: u32 = 0x5c;
    let key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    let map = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_ATTACHED_ANIMATION_MAP).addr()));
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_efc0,
        super::save_blocks::read_block(e, this, map, key, size)
    );
}

// Typed from 0085f420
pub fn tessaveloadgame_invoke_m_p_char_controller_map(
    e: &mut Engine,
    this: Ptr,
    form: Ptr,
    size: u16,
) {
    const M_P_CHAR_CONTROLLER_MAP: u32 = 0x60;
    let key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    let map = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_CHAR_CONTROLLER_MAP).addr()));
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_efc0,
        super::save_blocks::read_block(e, this, map, key, size)
    );
}

// Typed from 0085f5a0
pub fn tessaveloadgame_invoke_m_p_havok_data_map(e: &mut Engine, this: Ptr, form: Ptr, size: u16) {
    const M_P_HAVOK_DATA_MAP: u32 = 0x64;
    let key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    let map = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_HAVOK_DATA_MAP).addr()));
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_efc0,
        super::save_blocks::read_block(e, this, map, key, size)
    );
}

// Typed from 00862370
pub fn tessaveloadgame_query_m_i_next_save_number(e: &mut Engine, this: Ptr) -> u32 {
    const M_I_NEXT_SAVE_NUMBER: u32 = 0x8c;
    if e.mem.u32(this.byte_add(M_I_NEXT_SAVE_NUMBER).addr()) == 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x0086_22a0,
            super::save_history::reset_number(e, this)
        );
    }
    e.mem.u32(this.byte_add(M_I_NEXT_SAVE_NUMBER).addr())
}

// Typed from 00863360
pub fn tessaveloadgame_destruct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const CHANGES_MAP_BASE_VTABLE: u32 = 0x0108_1e30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_35d0,
        crate::forms::record_streams::changes_map_construct(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), CHANGES_MAP_BASE_VTABLE);
    this
}

// Typed from 00863390
pub fn tessaveloadgame_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const INTERIOR_MAP_BASE_VTABLE: u32 = 0x0108_1e50;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_36d0,
        crate::forms::record_streams::tessaveloadgame_construct(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), INTERIOR_MAP_BASE_VTABLE);
    this
}

// Typed from 008633c0
pub fn tessaveloadgame_construct_3(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const EXTERIOR_MAP_BASE_VTABLE: u32 = 0x0108_1e70;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_37d0,
        crate::forms::record_streams::tessaveloadgame_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), EXTERIOR_MAP_BASE_VTABLE);
    this
}

// Typed from 008633f0
pub fn tessaveloadgame_construct_4(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NUMERIC_ID_MAP_BASE_VTABLE: u32 = 0x0108_1e90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_38f0,
        crate::forms::record_streams::tessaveloadgame_construct_3(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), NUMERIC_ID_MAP_BASE_VTABLE);
    this
}

// Typed from 00863420
pub fn tessaveloadgame_construct_5(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const STATS_MAP_BASE_VTABLE: u32 = 0x0108_1eb0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_39f0,
        crate::forms::record_streams::tessaveloadgame_construct_4(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), STATS_MAP_BASE_VTABLE);
    this
}

// Typed from 008635a0
pub fn tessaveloadgame_construct_6(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const STATS_LIST_MAP_VTABLE: u32 = 0x0108_1ef0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_4160,
        crate::forms::components::tessaveloadgame_construct(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.mem.set_u32(this.addr(), STATS_LIST_MAP_VTABLE);
    this
}

// Typed from 00863e00
pub fn tessaveloadgame_construct_7(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const FORM_ARRAY_DERIVED_VTABLE: u32 = 0x0108_1fa0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_41d0,
        crate::forms::components::tessaveloadgame_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(max_size),
            crate::word_as(grow_by)
        )
    );
    e.mem.set_u32(this.addr(), FORM_ARRAY_DERIVED_VTABLE);
    this
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_12d0, tes_form_destruct(Ptr)),
        entry!(0x0040_1330, destruct(Ptr)),
        entry!(0x0045_dfa0, tesdatahandler_invoke_files_list_destroy(Ptr)),
        entry!(0x0046_0110, tesdatahandler_invoke_form_list_clear(Ptr)),
        entry!(0x0046_1560, tesdatahandler_test_argument(Ptr) -> bool),
        entry!(0x0046_1bc0, tes_data_handler_get_cell_from_world_coord(Ptr, f32, f32, Ptr, u8) -> Ptr),
        entry!(0x0046_4f60, nav_mesh_array_get_nav_mesh_by_index(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0046_4fc0, tesdatahandler_query(Ptr, u32) -> Ptr),
        entry!(0x0047_01d0, construct_form_array(Ptr, u32, u32) -> Ptr),
        entry!(0x0047_05e0, construct_form_array_base(Ptr, u32, u32) -> Ptr),
        entry!(0x0047_0c70, tes_file_open_tes(Ptr, u32, u8) -> bool),
        entry!(0x0047_1ad0, tesfile_query(Ptr) -> u32),
        entry!(0x0047_1c20, tes_file_get_master(Ptr) -> bool),
        entry!(0x0047_1ca0, tes_file_get_optimized_file(Ptr) -> bool),
        entry!(0x0047_1cd0, tesfile_address_of_flag_bit_4(Ptr) -> bool),
        entry!(0x0047_1d60, tes_file_get_active(Ptr) -> bool),
        entry!(0x0047_1de0, tesfile_address_of_flag_bit_40(Ptr) -> bool),
        entry!(0x0047_2620, tes_file_get_tes_form_no_ret(Ptr)),
        entry!(0x0047_2660, tes_file_get_tes_form(Ptr) -> u32),
        entry!(0x0047_26b0, tes_file_get_tes_chunk(Ptr) -> u32),
        entry!(0x0047_27f0, tes_file_get_chunk_data(Ptr, Ptr) -> bool),
        entry!(0x0047_2840, tes_file_get_chunk_data_ov2(Ptr, Ptr) -> bool),
        entry!(0x0047_2f60, tes_file_load_form(Ptr, Ptr)),
        entry!(0x0047_3660, tesfile_test_form_header_size(Ptr) -> bool),
        entry!(0x0047_3d70, tesfile_address_of_flag_registered(Ptr) -> bool),
        entry!(0x0047_3f00, tesfile_destruct(Ptr)),
        entry!(0x0047_3f20, tesfile_update_operator_new(u32, Ptr)),
        entry!(0x0047_44a0, ni_t_pointer_map_construct(Ptr, u32) -> Ptr),
        entry!(0x0047_44d0, ni_t_map_construct(Ptr, u32) -> Ptr),
        entry!(0x0047_45d0, tesfile_destruct_2(Ptr)),
        entry!(0x0047_46d0, tesfile_destruct_3(Ptr)),
        entry!(0x0047_4790, tesfile_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0047_53d0, bgs_destructible_object_form_is_destructible(Ptr) -> bool),
        entry!(0x0047_6ab0, bgsdestructibleobjectform_update_offset(Ptr)),
        entry!(0x0047_6ae0, bgsdestructibleobjectform_invoke(Ptr, u8)),
        entry!(0x0047_6b70, random_float(f32, f32) -> f32),
        entry!(
            0x0047_8600,
            bgsdestructibleobjectform_update_operator_new(Ptr)
        ),
        entry!(0x0047_8690, bgsdestructibleobjectform_destruct(Ptr)),
        entry!(0x0047_9190, bgsdestructibleobjectform_construct(Ptr, u32) -> Ptr),
        entry!(0x0047_9260, bgsdestructibleobjectform_destruct_2(Ptr)),
        entry!(0x0047_b470, test_step(Ptr) -> bool),
        entry!(0x0047_b4b0, test_argument(Ptr) -> bool),
        entry!(0x0047_bd10, base_form_component_construct(Ptr) -> Ptr),
        entry!(0x0047_c050, form_component_collection_form_component_collection(Ptr) -> Ptr),
        entry!(0x0048_1680, tescontainer_destruct(Ptr)),
        entry!(0x0048_16e0, tes_container_clear_data_component(Ptr)),
        entry!(0x0048_2cb0, tes_description_save(Ptr)),
        entry!(0x0048_2df0, tes_description_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0048_6ab0, construct_editor_id_map(Ptr, u32, u8) -> Ptr),
        entry!(0x0048_6ee0, construct_case_insensitive_map(Ptr, u32, u8) -> Ptr),
        entry!(0x0048_6f40, construct_string_map(Ptr, u32, u8) -> Ptr),
        entry!(0x0048_6f70, construct_pointer_map(Ptr, u32) -> Ptr),
        entry!(0x0048_9070, tes_model_destruct(Ptr)),
        entry!(0x0048_98a0, tesmodel_test_argument(Ptr) -> bool),
        entry!(0x0048_a490, tes_model_texture_swap_destruct(Ptr)),
        entry!(
            0x0048_a500,
            tes_model_texture_swap_clear_data_component(Ptr)
        ),
        entry!(0x0048_b380, tesmodeltextureswap_construct(Ptr, u32) -> Ptr),
        entry!(0x0048_b460, tesmodeltextureswap_destruct(Ptr)),
        entry!(0x0048_e580, testexture_get_as_normal_file(Ptr, Ptr) -> u32),
        entry!(0x0049_c5d0, update_free_node(Ptr, Ptr) -> u32),
        entry!(0x0049_f990, update_offset(Ptr, u32, u32)),
        entry!(0x004a_44a0, destruct_2(Ptr)),
        entry!(0x004a_4990, clear(Ptr, u32)),
        entry!(0x004a_4bd0, bgs_primitive_destruct(Ptr)),
        entry!(0x004a_8030, bgssceneinfo_query_offset(Ptr) -> u32),
        entry!(0x004a_8050, bgssceneinfo_get_offset(Ptr) -> u32),
        entry!(0x004a_8070, bgssceneinfo_query_offset_2(Ptr) -> u32),
        entry!(0x004a_8090, bgssceneinfo_get_offset_2(Ptr) -> u32),
        entry!(0x004a_8ab0, bgssceneinfo_get_fatigue(Ptr) -> u16),
        entry!(0x004a_95d0, bgssceneinfo_construct(Ptr, u32) -> Ptr),
        entry!(0x004a_9600, bgssceneinfo_construct_2(Ptr, u32) -> Ptr),
        entry!(0x004a_9bf0, bgssceneinfo_construct_3(Ptr, u32) -> Ptr),
        entry!(0x004a_9cc0, bgssceneinfo_destruct(Ptr)),
        entry!(0x004a_9e00, bgssceneinfo_construct_4(Ptr, u32, u32)),
        entry!(0x004a_9e90, bgssceneinfo_construct_5(Ptr, u32) -> Ptr),
        entry!(0x004a_9f60, bgssceneinfo_destruct_2(Ptr)),
        entry!(0x004a_a020, bgssceneinfo_construct_6(Ptr, u32) -> Ptr),
        entry!(0x004a_a0f0, bgssceneinfo_destruct_3(Ptr)),
        entry!(0x004a_a1b0, bgssceneinfo_construct_7(Ptr, u32) -> Ptr),
        entry!(0x004a_a280, bgssceneinfo_destruct_4(Ptr)),
        entry!(0x004a_a340, tex_user_data_destruct(Ptr)),
        entry!(0x004a_a3a0, update(Ptr, Ptr, Ptr, u8)),
        entry!(0x004a_a6f0, get_texture_use_invoke_p_form(Ptr, u32, Ptr)),
        entry!(0x004b_0da0, construct(Ptr, u32, u32) -> Ptr),
        entry!(0x004b_0de0, destruct_3(Ptr)),
        entry!(0x004b_0eb0, bs_clone_pools_invoke_step(Ptr)),
        entry!(0x004b_0ef0, interlocked_decrement_invoke_step(Ptr)),
        entry!(0x004b_0fc0, construct_2(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x004b_13c0, get_z_angle_from_vector(Ptr) -> f32),
        entry!(0x004b_1500, globalfunc_query(f32, f32) -> f32),
        entry!(0x004b_5040, bhk_mouse_spring_action_bhk_mouse_spring_action(Ptr, u32) -> Ptr),
        entry!(0x004b_50c0, globalfunc_destruct(Ptr) -> Ptr),
        entry!(0x004b_50f0, globalfunc_destruct_2(Ptr) -> Ptr),
        entry!(0x004b_5950, globalfunc_query_limit(Ptr) -> u32),
        entry!(0x004b_5980, globalfunc_query_step(Ptr) -> i32),
        entry!(0x004b_59c0, globalfunc_query_2(Ptr) -> u32),
        entry!(0x004b_59f0, globalfunc_query_in_order(Ptr) -> u32),
        entry!(0x004b_5a20, cast_collision_property(Ptr) -> u32),
        entry!(0x004b_5a80, globalfunc_query_3(Ptr) -> u32),
        entry!(0x004b_5ad0, cast_alternate_collision_property(Ptr) -> u32),
        entry!(0x004b_9950, globalfunc_construct(Ptr, u32) -> Ptr),
        entry!(0x004b_9cd0, globalfunc_destruct_3(Ptr)),
        entry!(0x004b_9d60, ni_t_map_vertex_dist_new_item(Ptr) -> u32),
        entry!(0x004b_e060, inventorychanges_query(Ptr) -> f32),
        entry!(0x004b_e2d0, item_change_get_full_name(Ptr) -> u32),
        entry!(0x004c_0bf0, inventorychanges_test_in_order(Ptr) -> bool),
        entry!(0x004d_4de0, inventorychanges_construct(Ptr, u32) -> Ptr),
        entry!(0x004d_4eb0, inventorychanges_destruct(Ptr)),
        entry!(0x004d_5c60, misc_stat_manager_increment(i32)),
        entry!(0x004d_5d40, miscstats_invoke(Ptr)),
        entry!(0x004d_62a0, destruct_4(Ptr)),
        entry!(0x004d_85a0, query_in_order(Ptr, u32) -> u32),
        entry!(0x004d_85d0, query_in_order_2(Ptr, u32) -> u32),
        entry!(0x004d_8630, query_in_order_3(Ptr) -> u32),
        entry!(0x004d_8fa0, construct_3(Ptr, u32) -> Ptr),
        entry!(0x004d_9070, destruct_5(Ptr)),
        entry!(0x004d_9100, construct_4(Ptr, u32, u32) -> Ptr),
        entry!(
            0x004d_e420,
            setting_t_ini_pref_setting_collection_destructor(Ptr)
        ),
        entry!(0x004d_e490, ini_pref_setting_collection_read_global() -> Ptr),
        entry!(
            0x004d_e4a0,
            ini_pref_setting_collection_initialize_globals()
        ),
        entry!(0x004f_9db0, bgs_debris_destruct(Ptr)),
        entry!(0x004f_aa00, construct_5(Ptr) -> Ptr),
        entry!(0x004f_c160, tes_form_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x004f_c1a0, destruct_6(Ptr, u32) -> Ptr),
        entry!(0x004f_c2e0, bgsplaceablewater_construct(Ptr)),
        entry!(0x004f_ce60, bgs_projectile_construct(Ptr) -> Ptr),
        entry!(0x004f_cf80, bgsprojectile_destruct(Ptr)),
        entry!(0x004f_de40, check_projectile_and_actor(Ptr, u32, u32, u8, u32, u32) -> bool),
        entry!(0x004f_ede0, bgs_talking_activator_is_radio_station(Ptr) -> bool),
        entry!(0x004f_ee20, bgstalkingactivator_test_activator_test_5113_d0(Ptr) -> bool),
        entry!(0x004f_ee60, bgstalkingactivator_test_form_type(Ptr) -> bool),
        entry!(0x004f_fba0, destruct_7(Ptr)),
        entry!(0x0050_0960, terminal_menu_item_construct(Ptr) -> Ptr),
        entry!(0x0050_1270, bgs_terminal_get_hack_mini_game_value(Ptr, u32) -> i32),
        entry!(0x0050_1830, terminal_menu_item_run_result_script(Ptr, u32)),
        entry!(0x0050_1a80, bgsterminal_invoke_extra_data(Ptr, u32, u32)),
        entry!(0x0050_1c30, text_differs(Ptr, u32) -> bool),
        entry!(0x0050_1c60, text_matches(Ptr, u32) -> bool),
        entry!(0x0050_3d40, tes_casino_chips_destruct(Ptr)),
        entry!(0x0050_4570, tes_form_destruct_3(Ptr)),
        entry!(0x0050_50d0, initialize_data_construct(Ptr)),
        entry!(0x0050_5db0, initialize_data_invoke_data(Ptr)),
        entry!(0x0050_64d0, teseffectshader_construct(Ptr) -> Ptr),
        entry!(0x0050_77c0, tes_effect_shader_start_particle_shader(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x0050_7da0, query_in_order_4(Ptr, f32, f32, f32, bool) -> f32),
        entry!(0x0050_8090, query_in_order_5(Ptr, f32, f32, f32, bool) -> f32),
        entry!(0x0050_8140, query_in_order_6(Ptr, f32, f32, f32, bool) -> f32),
        entry!(0x0050_8f90, tes_furniture_init_item(Ptr)),
        entry!(0x0050_a1d0, tes_form_start_form(Ptr)),
        entry!(0x0050_cf20, tes_object_ligh_save(Ptr)),
        entry!(0x0050_e620, test_3(Ptr, u8) -> bool),
        entry!(0x0050_e680, query_step(Ptr, u32) -> u16),
        entry!(0x0051_0110, invoke(Ptr)),
        entry!(0x0051_02b0, query_offset(Ptr, u32) -> u32),
        entry!(0x0051_03a0, query_c_string_length(Ptr, u32, u32) -> u32),
        entry!(0x0051_7500, tes_object_door_destruct(Ptr)),
        entry!(0x0051_7630, query_object_proxy(Ptr) -> u32),
        entry!(0x0051_7670, query_plus_e0(Ptr) -> u32),
        entry!(0x0051_7fa0, tesobjectdoor_get_bool(Ptr) -> bool),
        entry!(0x0051_7fd0, tesobjectdoor_get_bool_2(Ptr) -> bool),
        entry!(0x0051_8000, tes_object_door_is_minimal_use(Ptr) -> bool),
        entry!(0x0051_8080, tes_object_door_is_sliding_door(Ptr) -> bool),
        entry!(0x0051_9230, clear_2(Ptr, u32, u8)),
        entry!(0x0051_9bf0, tesobjectdoor_destruct(Ptr)),
        entry!(0x0051_d000, tesobjecttree_invoke_argument_3(Ptr, u16)),
        entry!(0x0051_d060, tesobjecttree_invoke_argument_3_2(Ptr, u8)),
        entry!(
            0x0051_d080,
            tesobjecttree_initialize_billboard_flags_offset(Ptr, u8, u16)
        ),
        entry!(0x0051_d0d0, bs_shader_texture_set_bs_shader_texture_set(Ptr) -> Ptr),
        entry!(0x0051_d1c0, bs_shader_texture_set_destruct(Ptr)),
        entry!(0x0051_f4b0, tesobjectweap_set_data(Ptr, Ptr)),
        entry!(0x0051_f590, tesobjectweap_clear_data(Ptr, bool)),
        entry!(0x0052_1580, tesobjectweap_set_data_2(Ptr, u8)),
        entry!(0x0052_4b40, tesobjectweap_address_of_data(Ptr) -> bool),
        entry!(0x0052_7a00, bgs_world_location_is_location_loaded(Ptr) -> bool),
        entry!(0x0052_7ba0, bgs_world_location_load_game(Ptr, Ptr)),
        entry!(0x0052_d160, tesimagespacemodifier_construct(Ptr) -> Ptr),
        entry!(0x0054_0d10, teslandtexture_destruct(Ptr)),
        entry!(0x0058_1b00, tes_weather_init_item(Ptr)),
        entry!(0x0058_1be0, tes_weather_clear_data(Ptr)),
        entry!(0x0058_1fd0, base_form_component_construct_2(Ptr) -> Ptr),
        entry!(0x0058_b6c0, invoke_setter(Ptr, u32)),
        entry!(0x0058_b7d0, destruct_8(Ptr)),
        entry!(0x0058_bc30, ni_t_array_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0058_f820, bgsimpactdataset_construct(Ptr, u32) -> Ptr),
        entry!(0x0058_f900, bgsimpactdataset_destruct(Ptr)),
        entry!(0x0058_fa90, bgs_list_form_destruct(Ptr)),
        entry!(0x0059_0610, bgs_message_destruct(Ptr)),
        entry!(0x0059_23c0, bgs_texture_set_destruct(Ptr)),
        entry!(0x0059_b940, tes_form_destruct_4(Ptr)),
        entry!(0x005a_67e0, tesloadscreen_destruct(Ptr)),
        entry!(0x005a_6880, tesloadscreen_clear(Ptr)),
        entry!(0x005e_6540, bgsentrypointfunction_construct(Ptr) -> Ptr),
        entry!(0x005e_6600, bgsentrypointfunction_destruct(Ptr)),
        entry!(
            0x005e_6760,
            bgs_entry_point_function_data_one_value_save(Ptr)
        ),
        entry!(
            0x005e_6ab0,
            bgs_entry_point_function_data_leveled_list_save(Ptr)
        ),
        entry!(
            0x005e_6e50,
            bgs_entry_point_function_data_activate_choice_save(Ptr)
        ),
        entry!(0x005e_9130, bgsnote_update_p_note_data(Ptr, u32)),
        entry!(0x005e_9190, bgsnote_invoke_limit(Ptr, u32)),
        entry!(0x005e_9200, bgsnote_invoke_p_note_data(Ptr, u32)),
        entry!(0x005e_9270, bgsnote_update_limit(Ptr, u32)),
        entry!(0x005e_92a0, bgs_note_get_note_speaker(Ptr) -> u32),
        entry!(0x005e_92d0, bgsnote_update_limit_2(Ptr, u32)),
        entry!(0x005e_9800, bgsperk_construct(Ptr) -> Ptr),
        entry!(0x005e_9a70, bgs_quest_perk_entry_save(Ptr)),
        entry!(0x005e_9bd0, bgsperk_construct_2(Ptr) -> Ptr),
        entry!(0x005e_9dd0, bgs_ability_perk_entry_save(Ptr)),
        entry!(0x005e_9f60, bgsperk_construct_3(Ptr) -> Ptr),
        entry!(0x005e_a000, bgsperk_destruct(Ptr)),
        entry!(0x005e_a230, bgs_entry_point_perk_entry_clear_data(Ptr)),
        entry!(0x005e_abb0, bgsperk_destruct_2(Ptr)),
        entry!(0x005e_c5d0, player_character_update_quest_test(Ptr, u32)),
        entry!(0x005e_c8f0, test_4(Ptr, u32) -> bool),
        entry!(0x005e_ce20, test_5(Ptr, u32) -> bool),
        entry!(0x005e_d1b0, test_6(Ptr, u32) -> bool),
        entry!(0x005e_d760, construct_6(Ptr) -> Ptr),
        entry!(0x005e_d850, construct_7(Ptr) -> Ptr),
        entry!(0x005e_d9f0, construct_8(Ptr) -> Ptr),
        entry!(0x005e_dc30, tes_form_destruct_5(Ptr)),
        entry!(0x005e_f1a0, bgsragdoll_construct(Ptr) -> Ptr),
        entry!(0x005e_f380, bgsragdoll_construct_2(Ptr) -> Ptr),
        entry!(0x005f_60e0, update_offset_2(Ptr, u32)),
        entry!(0x005f_6e20, tesclass_test_is_valid_skill(Ptr) -> bool),
        entry!(0x005f_7b80, tescreature_destruct(Ptr)),
        entry!(0x005f_9140, tescreature_update_form_flags_test(Ptr, u32)),
        entry!(0x005f_c3a0, copy_eyes_from_form(Ptr, u32)),
        entry!(0x005f_f560, invoke_set_idle_previous(Ptr, u32)),
        entry!(0x005f_f5d0, invoke_offset(Ptr, u32)),
        entry!(0x005f_faf0, tes_idle_manager_construct(Ptr) -> Ptr),
        entry!(0x005f_fb60, tes_idle_manager_destruct(Ptr)),
        entry!(0x0060_0b00, tesidlemanager_destruct(Ptr)),
        entry!(0x0060_0e50, ni_t_map_base_destruct(Ptr)),
        entry!(0x0060_0fd0, ni_t_string_template_map_copy_construct(Ptr, u32, u8) -> Ptr),
        entry!(0x0060_10a0, ni_t_map_copy_construct(Ptr, u32, u8) -> Ptr),
        entry!(0x0060_10d0, ni_t_map_base_construct(Ptr, u32) -> Ptr),
        entry!(0x0060_41d0, tesnpc_get_race_height(Ptr) -> f32),
        entry!(0x0060_b340, tesnpc_update_nrows(Ptr, u32, u32)),
        entry!(0x0060_b3f0, tesnpc_invoke(Ptr, u32)),
        entry!(0x0060_b8a0, tesnpc_query_offset(Ptr, u32, u32, Ptr) -> u32),
        entry!(0x0060_b8e0, tesnpc_query(Ptr, u32) -> Ptr),
        entry!(0x0060_b9e0, ni_t_array_construct_2(Ptr, u32, u32) -> Ptr),
        entry!(0x0060_ba10, tesnpc_query_m_us_size(Ptr, u32) -> u32),
        entry!(0x0060_ba40, bs_simple_array_construct(Ptr) -> Ptr),
        entry!(0x0060_bae0, bs_simple_array_destruct(Ptr)),
        entry!(0x0060_bb40, tesnpc_query_offset_2(Ptr, u32, u32, u32) -> u32),
        entry!(0x0061_6a60, query_in_order_7(Ptr, i32) -> f32),
        entry!(0x0061_6ce0, get_response_list_construct(Ptr) -> Ptr),
        entry!(0x0061_6f40, tesresponse_test_form_type(Ptr, Ptr, u32, u32, u32, Ptr) -> bool),
        entry!(0x0061_74d0, tesresponse_invoke_memcpy(Ptr, Ptr)),
        entry!(0x0061_7530, tes_response_load(Ptr, Ptr)),
        entry!(0x0061_88c0, destruct_9(Ptr)),
        entry!(0x0061_8920, invoke_2(Ptr)),
        entry!(0x0061_9740, testopic_construct(Ptr) -> Ptr),
        entry!(0x0061_97c0, testopic_construct_2(Ptr) -> Ptr),
        entry!(0x0061_9510, topic_group(Ptr, u32) -> u8),
        entry!(0x0061_a720, matching_info(Ptr,u32,u32) -> u32),
        entry!(0x0061_a760, tes_topic_get_matching_info_ov2(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x0061_cc60, testopicinfo_update(Ptr, u32)),
        entry!(0x0061_cf40, testopicinfo_clear(Ptr)),
        entry!(0x0061_d230, testopicinfo_invoke_shared_responses(Ptr)),
        entry!(0x0064_4400, bs_simple_array_construct_2(Ptr, u32, u32)),
        entry!(0x0064_7f50, query(u32, u32, u32, u8, u8, u8) -> f32),
        entry!(0x0064_7f90, query_2(u32, u32, u32, u8, u8, u8) -> f32),
        entry!(0x0064_8bc0, gameplayformulas_query_combine_first(u32) -> i32),
        entry!(0x0067_f220, packagelocation_test_form_type_byte(Ptr, Ptr, u32, Ptr) -> bool),
        entry!(0x0067_f970, package_location_is_location_generic(Ptr) -> bool),
        entry!(0x0085_4f00, ni_t_pointer_map_destruct(Ptr)),
        entry!(0x0085_5130, change_data_query(Ptr, Ptr) -> Ptr),
        entry!(0x0085_51f0, tessaveloadgame_test(Ptr, Ptr, u8) -> bool),
        entry!(0x0085_6c70, tes_save_load_game_remove_changes(Ptr, Ptr, u8)),
        entry!(0x0085_7320, tessaveloadgame_construct(Ptr) -> Ptr),
        entry!(0x0085_79b0, tessaveloadgame_invoke_memcpy(Ptr, Ptr, u32)),
        entry!(0x0085_79e0, tessaveloadgame_invoke_memcpy_2(Ptr, Ptr, u32)),
        entry!(
            0x0085_86a0,
            tes_save_load_game_write_file(Ptr, Ptr, Ptr, u32)
        ),
        entry!(0x0085_86d0, tessaveloadgame_query(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x0085_98d0, tessaveloadgame_invoke_log_error(Ptr, u32)),
        entry!(0x0085_a240, tessaveloadgame_query_create_form_of_type(Ptr, u32, u8) -> Ptr),
        entry!(0x0085_a290, tessaveloadgame_invoke_lookup_form(Ptr, u32)),
        entry!(
            0x0085_f2b0,
            tessaveloadgame_invoke_m_p_attached_animation_map(Ptr, Ptr, u16)
        ),
        entry!(
            0x0085_f420,
            tessaveloadgame_invoke_m_p_char_controller_map(Ptr, Ptr, u16)
        ),
        entry!(
            0x0085_f5a0,
            tessaveloadgame_invoke_m_p_havok_data_map(Ptr, Ptr, u16)
        ),
        entry!(0x0086_2370, tessaveloadgame_query_m_i_next_save_number(Ptr) -> u32),
        entry!(0x0086_3360, tessaveloadgame_destruct(Ptr, u32) -> Ptr),
        entry!(0x0086_3390, tessaveloadgame_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0086_33c0, tessaveloadgame_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0086_33f0, tessaveloadgame_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0086_3420, tessaveloadgame_construct_5(Ptr, u32) -> Ptr),
        entry!(0x0086_35a0, tessaveloadgame_construct_6(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_3e00, tessaveloadgame_construct_7(Ptr, u32, u32) -> Ptr),
    ]
}

// Typed from 00619510
/// Check the group descriptor, resolving a topic ID only for a topic child group.
pub fn topic_group(e: &mut Engine, topic: Ptr, group: u32) -> u8 {
    if group == 0 || e.mem.u32(group) != e.global::<u32>(0x0118_7020) {
        return 0;
    }
    match e.mem.u32(group.wrapping_add(12)) {
        0 => engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4150,
            super::tesform::goes_before_group(e, topic.addr(), group); registers topic.addr(), group).u8(),
        7 => {
            let id = e.mem.u32(group.wrapping_add(8));
            let form = engine_core::typed_call!(crate::forms::FAMILY,0x0048_39c0,super::tesform::form_by_id(e,id));
            let parent = super::ammunition::cast_form(e,form,0x0118_4720);
            if parent == 0 {return 0;}
            e.vcall(topic.addr(),0x3c,&args![parent]).u8()
        }
        _ => 0,
    }
}

// Typed from 0061a720
/// The matching pass can reject a candidate through its output byte.
pub fn matching_info(e: &mut Engine, topic: Ptr, speaker: u32, listener: u32) -> u32 {
    e.with_stack(4, |e, rejected| {
        e.mem.set_u8(rejected.addr(), 0);
        let candidate = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a760,
            tes_topic_get_matching_info_ov2(e, topic, rejected, speaker, listener)
        );
        if e.mem.u8(rejected.addr()) == 0 {
            candidate
        } else {
            0
        }
    })
}
