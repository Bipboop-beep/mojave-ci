//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 004012d0
pub fn tes_form_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_144c;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0040_1330, &args![this]);
    e.call(0x0048_3630, &args![this]);
}

// Typed from 00401330
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.call(0x0040_17a0, &args![this]);
}

// Typed from 0045dfa0
pub fn tesdatahandler_invoke_files_list_destroy(e: &mut Engine, this: Ptr) {
    let files = e.call(0x0045_dfc0, &args![this]).ptr::<()>();
    e.call(0x0047_3270, &args![files]);
}

// Typed from 00460110
pub fn tesdatahandler_invoke_form_list_clear(e: &mut Engine, this: Ptr) {
    const LIST_WORLD_SPACES: u32 = 0x10;
    if !this.byte_add(LIST_WORLD_SPACES).is_null() {
        let list = this.byte_add(LIST_WORLD_SPACES);
        e.call(0x0047_0470, &args![list]);
    }
}

// Typed from 00461560
pub fn tesdatahandler_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x80;
    e.call(0x0046_1580, &args![this, ARGUMENT]).bool()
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
    let cell_x = e.call(0x0040_6d90, &args![x]).i32() >> SHIFT;
    let cell_y = e.call(0x0040_6d90, &args![y]).i32() >> SHIFT;
    e.call(0x0046_1c20, &args![this, cell_x, cell_y, world, create])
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
        e.call(0x0046_4fc0, &args![out, 0u32]);
    } else {
        let element = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, this, index)
        );
        e.call(0x0042_fa20, &args![out, element]);
    }
    out
}

// Typed from 00464fc0
pub fn tesdatahandler_query(e: &mut Engine, out: Ptr, value: u32) -> Ptr {
    e.call(0x0046_4ff0, &args![out, value]);
    out
}

// Typed from 004701d0
pub fn construct_form_array(e: &mut Engine, this: Ptr, capacity: u32, grow_by: u32) -> Ptr {
    const RECORD: u32 = 0x0101_9a3c;
    e.call(0x0047_05e0, &args![this, capacity, grow_by]);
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
        e.call(0x0096_afc0, &args![capacity]).ptr::<()>()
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
    e.call(
        0x0047_0ca0,
        &args![this, directory, file_name, open_mode, write_flag],
    )
    .bool()
}

// Typed from 00471ad0
pub fn tesfile_query(e: &mut Engine, this: Ptr) -> u32 {
    e.call(0x0047_1850, &args![this]).u32()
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
    if (e.mem.u32(form.addr()) == 0) && e.call(0x0047_2bc0, &args![this]).bool() {
        e.call(0x0047_20d0, &args![this]);
        e.call(0x0047_2d30, &args![this]);
    }
}

// Typed from 00472660
pub fn tes_file_get_tes_form(e: &mut Engine, this: Ptr) -> u32 {
    const M_CURRENTFORM: u32 = 0x240;
    let form = this.byte_add(M_CURRENTFORM);
    if e.mem.u32(form.addr()) == 0 {
        if !e.call(0x0047_2bc0, &args![this]).bool() {
            return 0;
        }
        e.call(0x0047_20d0, &args![this]);
        e.call(0x0047_26b0, &args![this]);
    }
    let tag = e.mem.u32(form.addr());
    e.call(0x0048_6890, &args![tag]).u32()
}

// Typed from 004726b0
pub fn tes_file_get_tes_chunk(e: &mut Engine, this: Ptr) -> u32 {
    const M_CURRENTCHUNK_ID: u32 = 0x258;
    if (e.mem.u32(this.byte_add(M_CURRENTCHUNK_ID).addr()) == 0)
        && (!e.call(0x0047_2d30, &args![this]).bool())
    {
        return 0;
    }
    e.mem.u32(this.byte_add(M_CURRENTCHUNK_ID).addr())
}

// Typed from 004727f0
pub fn tes_file_get_chunk_data(e: &mut Engine, this: Ptr, buffer: Ptr) -> bool {
    const ARGUMENT_3: u32 = 4;
    let read = e.call(0x0047_2890, &args![this, buffer, ARGUMENT_3]).bool();
    if e.call(0x0040_1680, &args![this]).bool() {
        e.call(0x0040_1080, &args![buffer, 0u32]);
    }
    read
}

// Typed from 00472840
pub fn tes_file_get_chunk_data_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) -> bool {
    const ARGUMENT_3: u32 = 2;
    let read = e.call(0x0047_2890, &args![this, buffer, ARGUMENT_3]).bool();
    if e.call(0x0040_1680, &args![this]).bool() {
        e.call(0x0040_7a90, &args![buffer, 0u32]);
    }
    read
}

// Typed from 00472f60
pub fn tes_file_load_form(e: &mut Engine, this: Ptr, form: Ptr) {
    const MASK: u32 = 0x4000;
    const SLOT: u32 = 0x128;
    let record_type = e.call(0x0047_2660, &args![this]).u32();
    e.call(0x004f_15a0, &args![form, record_type]);
    let flags = e.call(0x0052_24a0, &args![this]).u32();
    if e.call(0x0040_77c0, &args![form]).bool() {
        e.call(0x0040_3550, &args![form, flags | MASK]);
    } else {
        e.call(0x0040_3550, &args![form, flags]);
    }
    let id = e.call(0x008d_8ac0, &args![this]).u32();
    e.vcall(form.addr(), SLOT, &args![id, 1u32]);
    e.call(0x0048_4f50, &args![form, this]);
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
    let header_size = e.call(0x0047_1840, &args![this]).u32();
    let length = e.mem.u32(form.byte_add(LENGTH).addr());
    e.mem.set_u32(
        form.byte_add(LENGTH).addr(),
        length.wrapping_sub(header_size),
    );
    e.call(0x0047_21d0, &args![this]).bool()
}

// Typed from 00473d70
pub fn tesfile_address_of_flag_registered(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_REGISTERED: u32 = 0x20;
    const M__FLAGS: u32 = 0x3e8;
    (e.mem.u32(this.byte_add(M__FLAGS).addr()) & FLAG_REGISTERED) != 0
}

// Typed from 00473f00
pub fn tesfile_destruct(e: &mut Engine, this: Ptr) {
    e.call(0x0047_4760, &args![this]);
}

// Typed from 00473f20
pub fn tesfile_update_operator_new(e: &mut Engine, key: u32, file: Ptr) {
    const GLOBAL_FILE_MAP: u32 = 0x011c_40b0;
    const ARGUMENT: u32 = 0x10;
    const GLOBAL_FILE_MAP_BUCKETS: u32 = 0x3e9;
    const GLOBAL_FILE_MAP_USERS: u32 = 0x011c_40b4;
    if e.mem.u32(GLOBAL_FILE_MAP) == 0 {
        let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
        let map = if block != 0 {
            e.call(
                0x0047_44d0,
                &args![Ptr::<()>::new(block), GLOBAL_FILE_MAP_BUCKETS],
            )
            .ptr::<()>()
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(GLOBAL_FILE_MAP, map);
    }
    let map = e.mem.u32(GLOBAL_FILE_MAP);
    e.call(0x0084_4700, &args![map, key, file]);
    if !e.call(0x0047_3d70, &args![file]).bool() {
        e.call(0x0047_3d20, &args![file, true]);
        let users = e.mem.u32(GLOBAL_FILE_MAP_USERS).wrapping_add(1);
        e.mem.set_u32(GLOBAL_FILE_MAP_USERS, users);
    }
}

// Typed from 004744a0
pub fn ni_t_pointer_map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VTABLE_POINTER_MAP: u32 = 0x0101_a324;
    e.call(0x0047_4560, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), VTABLE_POINTER_MAP);
    this
}

// Typed from 004744d0
pub fn ni_t_map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VTABLE_MAP: u32 = 0x0101_a344;
    e.call(0x0047_4660, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), VTABLE_MAP);
    this
}

// Typed from 004745d0
pub fn tesfile_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE_POINTER_MAP: u32 = 0x0101_a324;
    e.mem.set_u32(this.addr(), VTABLE_POINTER_MAP);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0047_4630, &args![this]);
}

// Typed from 004746d0
pub fn tesfile_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE_MAP: u32 = 0x0101_a344;
    e.mem.set_u32(this.addr(), VTABLE_MAP);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0047_4730, &args![this]);
}

// Typed from 00474790
pub fn tesfile_construct(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const VTABLE_KEY_ARRAY: u32 = 0x0101_a3ac;
    e.call(0x0047_4880, &args![this, max_size, grow_by]);
    e.mem.set_u32(this.addr(), VTABLE_KEY_ARRAY);
    this
}

// Typed from 004753d0
pub fn bgs_destructible_object_form_is_destructible(e: &mut Engine, form: Ptr) -> bool {
    let component = e.call(0x0047_5400, &args![form]).ptr::<()>();
    if component.is_null() {
        return false;
    }
    e.call(0x0047_5a00, &args![component]).bool()
}

// Typed from 00476ab0
pub fn bgsdestructibleobjectform_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_B8: u32 = 0xb8;
    const FIELD_B4: u32 = 0xb4;
    e.mem.set_f32(this.addr() + FIELD_B8, 1.0);
    e.mem.set_f32(this.addr() + FIELD_B4, 1.0);
    e.call(0x0047_6ae0, &args![this, 1u8]);
}

// Typed from 00476ae0
pub fn bgsdestructibleobjectform_invoke(e: &mut Engine, this: Ptr, flag: u8) {
    e.call(0x0047_6b00, &args![this, flag]);
}

// Typed from 00476b70
pub fn random_float(e: &mut Engine, min: f32, max: f32) -> f32 {
    let generator = e.call(0x0047_6c00, &args![]).ptr::<()>();
    e.call(0x0047_6b90, &args![generator, min, max]).f32()
}

// Typed from 00478600
pub fn bgsdestructibleobjectform_update_operator_new(e: &mut Engine, this: Ptr) {
    const P_DATA: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    if !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()))).is_null()) {
        return;
    }
    let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    let data = if block != 0 {
        e.call(0x0047_51d0, &args![Ptr::<()>::new(block)])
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
        e.call(0x0047_53a0, &args![data, 1u32]);
    }
    e.mem
        .set_u32(this.byte_add(P_DATA).addr(), (Ptr::<()>::NULL).addr());
}

// Typed from 00479190
pub fn bgsdestructibleobjectform_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const RECORD: u32 = 0x0101_a8fc;
    e.call(0x0047_91f0, &args![this, size]);
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00479260
pub fn bgsdestructibleobjectform_destruct_2(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_a8fc;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0047_92c0, &args![this]);
}

// Typed from 0047b470
pub fn test_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0xc;
    const MASK: u16 = 0x20;
    ((e.mem.u16(this.addr().wrapping_add(STEP)) & MASK) != 0)
        && (!e.call(0x0047_b4b0, &args![this]).bool())
}

// Typed from 0047b4b0
pub fn test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u16 = 0x40;
    e.call(0x0047_b4d0, &args![this, ARGUMENT]).bool()
}

// Typed from 0047bd10
pub fn base_form_component_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0101_aef0;
    e.call(0x0040_2d30, &args![this]);
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0047_bd40, &args![this]);
    this
}

// Typed from 0047c050
pub fn form_component_collection_form_component_collection(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0047_c540, &args![this]);
    this
}

// Typed from 00481680
pub fn tescontainer_destruct(e: &mut Engine, this: Ptr) {
    const TES_CONTAINER_VTABLE: u32 = 0x0101_c130;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), TES_CONTAINER_VTABLE);
    e.call(0x0048_16e0, &args![this]);
    e.call(0x0046_ffb0, &args![this.addr() + FIELD_4]);
}

// Typed from 004816e0
pub fn tes_container_clear_data_component(e: &mut Engine, this: Ptr) {
    e.call(0x0048_1700, &args![this]);
}

// Typed from 00482cb0
pub fn tes_description_save(e: &mut Engine, this: Ptr) {
    const CHUNK_DESC: u32 = 0x4353_4544;
    e.call(0x0048_2cd0, &args![this, CHUNK_DESC]);
}

// Typed from 00482df0
pub fn tes_description_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const CAST_FROM: u32 = 0x0118_38f8;
    const SLOT: u32 = 0x10;
    const CHUNK_DESC: u32 = 0x4353_4544;
    const DESCRIPTION_TEXT: u32 = 0x011c_5498;
    let source = e
        .call(
            0x00ec_43fb,
            &args![other, 0u32, TYPE_BASE_FORM_COMPONENT, CAST_FROM, 0u32],
        )
        .ptr::<()>();
    if source.is_null() {
        return true;
    }
    if (e.call(0x0048_2d30, &args![this]).u32() == 0)
        && (e.call(0x0048_2d30, &args![source]).u32() == 0)
    {
        return false;
    }
    let own = e.call(0x0048_2d30, &args![this]).u32();
    if own != e.call(0x0048_2d30, &args![source]).u32() {
        return true;
    }
    let text = e.vcall(source.addr(), SLOT, &args![0u32, CHUNK_DESC]).u32();
    e.call(0x0040_8a80, &args![DESCRIPTION_TEXT, text, 0u32])
        .u32()
        != 0
}

// Typed from 00486ab0
pub fn construct_editor_id_map(e: &mut Engine, this: Ptr, buckets: u32, flag: u8) -> Ptr {
    const RECORD: u32 = 0x0101_cab8;
    e.call(0x0048_6ee0, &args![this, buckets, flag]);
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00486ee0
pub fn construct_case_insensitive_map(e: &mut Engine, this: Ptr, buckets: u32, flag: u8) -> Ptr {
    const RECORD: u32 = 0x0101_cb38;
    e.call(0x0048_6f40, &args![this, buckets, flag]);
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00486f40
pub fn construct_string_map(e: &mut Engine, this: Ptr, buckets: u32, flag: u8) -> Ptr {
    const RECORD: u32 = 0x0101_cad8;
    const FIELD_10: u32 = 0x10;
    e.call(0x0048_6f70, &args![this, buckets]);
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u8(this.addr() + FIELD_10, flag);
    this
}

// Typed from 00486f70
pub fn construct_pointer_map(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const RECORD: u32 = 0x0101_caf8;
    e.call(0x0048_6fa0, &args![this, buckets]);
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00489070
pub fn tes_model_destruct(e: &mut Engine, this: Ptr) {
    const TES_MODEL_VTABLE: u32 = 0x0101_cf44;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), TES_MODEL_VTABLE);
    e.call(0x0048_90e0, &args![this]);
    e.call(0x0048_8ff0, &args![this.addr() + FIELD_C]);
    e.call(0x0040_37d0, &args![this.addr() + FIELD_4]);
}

// Typed from 004898a0
pub fn tesmodel_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x100;
    e.call(0x0048_98c0, &args![this, ARGUMENT]).u32() != 0
}

// Typed from 0048a490
pub fn tes_model_texture_swap_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_d124;
    const FIELD_18: u32 = 0x18;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0048_a500, &args![this]);
    e.call(0x0046_ffb0, &args![this.addr() + FIELD_18]);
    e.call(0x0048_9070, &args![this]);
}

// Typed from 0048a500
pub fn tes_model_texture_swap_clear_data_component(e: &mut Engine, this: Ptr) {
    e.call(0x0048_ade0, &args![this]);
    e.call(0x0048_90e0, &args![this]);
}

// Typed from 0048b380
pub fn tesmodeltextureswap_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const MAP_VTABLE: u32 = 0x0101_d254;
    e.call(0x0048_b3e0, &args![this, size]);
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 0048b460
pub fn tesmodeltextureswap_destruct(e: &mut Engine, this: Ptr) {
    const MAP_VTABLE: u32 = 0x0101_d254;
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0048_b4c0, &args![this]);
}

// Typed from 0048e580
pub fn testexture_get_as_normal_file(e: &mut Engine, this: Ptr, result: Ptr) -> u32 {
    let path = e.call(0x0040_8da0, &args![this]).u32();
    e.call(0x0048_e5b0, &args![result, path]).u32()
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
        return e.call(0x0049_c6d0, &args![this]).u32();
    }
    if node == e.mem.u32(list + FIELD_4) {
        e.mem.set_u32(cursor.addr(), 0);
        return e.call(0x0049_c740, &args![this]).u32();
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
    e.call(0x0055_9c90, &args![this, node]);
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
        e.call(0x0049_f8f0, &args![this, buffer, size]);
        e.mem.set_u32(array + FIELD_8, size);
    }
}

// Typed from 004a44a0
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    e.call(0x004a_4650, &args![this]);
    e.call(0x0048_3710, &args![this]);
}

// Typed from 004a4990
pub fn clear(e: &mut Engine, this: Ptr, allocator: u32) {
    const FIELD_8: u32 = 8;
    const DONT_FREE_BUFFER: u32 = 0x8000_0000;
    let base = this.addr();
    e.call(0x0062_6870, &args![this]);
    if (e.mem.u32(base + FIELD_8) & DONT_FREE_BUFFER) == 0 {
        let capacity = e.call(0x0062_a100, &args![this]).u32();
        let data = e.mem.u32(base);
        e.call(
            0x004a_4a10,
            &args![Ptr::<()>::new(allocator), data, capacity],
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
    e.call(0x004a_4c50, &args![this]);
    e.call(0x0045_cec0, &args![base + POINTER_2C]);
    e.call(0x0045_cec0, &args![base + POINTER_28]);
    e.call(0x0045_cec0, &args![base + POINTER_24]);
}

// Typed from 004a8030
pub fn bgssceneinfo_query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_B8: u32 = 0xb8;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B8))
    );
    e.call(0x0059_bb30, &args![data]).u32()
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
    e.call(0x0055_b980, &args![data]).u32()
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
    e.call(0x004a_8ae0, &args![data]).u16()
}

// Typed from 004a95d0
pub fn bgssceneinfo_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const TEXTURE_USER_DATA_MAP_VTABLE: u32 = 0x0101_ecec;
    e.call(0x004a_97e0, &args![this, buckets]);
    e.mem.set_u32(this.addr(), TEXTURE_USER_DATA_MAP_VTABLE);
    this
}

// Typed from 004a9600
pub fn bgssceneinfo_construct_2(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const CELL_FLAG_MAP_VTABLE: u32 = 0x0101_ed0c;
    e.call(0x004a_98e0, &args![this, buckets]);
    e.mem.set_u32(this.addr(), CELL_FLAG_MAP_VTABLE);
    this
}

// Typed from 004a9bf0
pub fn bgssceneinfo_construct_3(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const TEXTURE_FLAG_MAP_VTABLE: u32 = 0x0101_ed6c;
    e.call(0x004a_9c50, &args![this, buckets]);
    e.mem.set_u32(this.addr(), TEXTURE_FLAG_MAP_VTABLE);
    this
}

// Typed from 004a9cc0
pub fn bgssceneinfo_destruct(e: &mut Engine, this: Ptr) {
    const TEXTURE_FLAG_MAP_VTABLE: u32 = 0x0101_ed6c;
    e.mem.set_u32(this.addr(), TEXTURE_FLAG_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004a_9d20, &args![this]);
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
        e.call(0x004a_9ab0, &args![this, buffer, size]);
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
    }
}

// Typed from 004a9e90
pub fn bgssceneinfo_construct_5(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const ACTOR_FLAG_MAP_VTABLE: u32 = 0x0101_edc0;
    e.call(0x004a_9ef0, &args![this, buckets]);
    e.mem.set_u32(this.addr(), ACTOR_FLAG_MAP_VTABLE);
    this
}

// Typed from 004a9f60
pub fn bgssceneinfo_destruct_2(e: &mut Engine, this: Ptr) {
    const ACTOR_FLAG_MAP_VTABLE: u32 = 0x0101_edc0;
    e.mem.set_u32(this.addr(), ACTOR_FLAG_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004a_9fc0, &args![this]);
}

// Typed from 004aa020
pub fn bgssceneinfo_construct_6(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const INT_MAP_VTABLE: u32 = 0x0101_ee00;
    e.call(0x004a_a080, &args![this, buckets]);
    e.mem.set_u32(this.addr(), INT_MAP_VTABLE);
    this
}

// Typed from 004aa0f0
pub fn bgssceneinfo_destruct_3(e: &mut Engine, this: Ptr) {
    const INT_MAP_VTABLE: u32 = 0x0101_ee00;
    e.mem.set_u32(this.addr(), INT_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004a_a150, &args![this]);
}

// Typed from 004aa1b0
pub fn bgssceneinfo_construct_7(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const LIGHT_INT_MAP_VTABLE: u32 = 0x0101_ee40;
    e.call(0x004a_a210, &args![this, buckets]);
    e.mem.set_u32(this.addr(), LIGHT_INT_MAP_VTABLE);
    this
}

// Typed from 004aa280
pub fn bgssceneinfo_destruct_4(e: &mut Engine, this: Ptr) {
    const LIGHT_INT_MAP_VTABLE: u32 = 0x0101_ee40;
    e.mem.set_u32(this.addr(), LIGHT_INT_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004a_a2e0, &args![this]);
}

// Typed from 004aa340
pub fn tex_user_data_destruct(e: &mut Engine, this: Ptr) {
    const USER_MAP: u32 = 4;
    e.call(0x004a_a5d0, &args![this]);
    let map = this.byte_add(USER_MAP);
    e.call(0x004a_9850, &args![map]);
}

// Typed from 004aa3a0
pub fn update(e: &mut Engine, this: Ptr, node: Ptr, default_user: Ptr, flag: u8) {
    e.mem.set_u32(this.addr(), default_user.addr());
    e.call(0x004a_a3d0, &args![this, node, flag]);
}

// Typed from 004aa6f0
pub fn get_texture_use_invoke_p_form(e: &mut Engine, texture: Ptr, size: u32, param: Ptr) {
    const P_FORM: u32 = 4;
    let map = Ptr::<()>::new(e.mem.u32(param.addr()));
    if map.is_null() {
        return;
    }
    let form = Ptr::<()>::new(e.mem.u32(param.byte_add(P_FORM).addr()));
    e.call(0x004a_a720, &args![map, texture, size, form]);
}

// Typed from 004b0da0
pub fn construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    e.mem.set_u32(this.addr(), first);
    e.mem.set_u32(this.addr().wrapping_add(STEP), second);
    e.mem.set_u32(this.addr().wrapping_add(STEP_2), 0);
    e.call(0x004b_0eb0, &args![this]);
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
    let singleton = e.call(0x004b_0e20, &args![1u32]).u32();
    e.call(0x004b_0aa0, &args![singleton, first, second]);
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
    let singleton = e.call(0x004b_0e20, &args![1u32]).u32();
    e.call(0x004b_0910, &args![singleton, first, second]);
}

// Typed from 004b0ef0
pub fn interlocked_decrement_invoke_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 8;
    let count = this.addr().wrapping_add(STEP);
    if (e.call(0x0040_19a0, &args![count]).u32() == 0) && (!this.is_null()) {
        e.call(0x004b_0f40, &args![this, 1u32]);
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
    let angle = e.call(0x004b_1550, &args![vector]).f32();
    e.call(0x004b_1480, &args![angle]).f32()
}

// Typed from 004b1500
pub fn globalfunc_query(e: &mut Engine, a: f32, b: f32) -> f32 {
    e.call(0x004b_1520, &args![a, b]).f32()
}

// Typed from 004b5040
pub fn bhk_mouse_spring_action_bhk_mouse_spring_action(e: &mut Engine, this: Ptr, arg: u32) -> Ptr {
    const BHK_MOUSE_SPRING_ACTION_VTABLE: u32 = 0x0101_ffcc;
    const BHK_MOUSE_SPRING_ACTION_OBJECT_COUNT: u32 = 0x0126_8124;
    e.call(0x004b_50c0, &args![this]);
    e.mem.set_u32(this.addr(), BHK_MOUSE_SPRING_ACTION_VTABLE);
    e.call(0x00c8_7260, &args![this, arg]);
    let count = e.mem.u32(BHK_MOUSE_SPRING_ACTION_OBJECT_COUNT);
    e.mem
        .set_u32(BHK_MOUSE_SPRING_ACTION_OBJECT_COUNT, count.wrapping_add(1));
    this
}

// Typed from 004b50c0
pub fn globalfunc_destruct(e: &mut Engine, this: Ptr) -> Ptr {
    const BHK_UNARY_ACTION_VTABLE: u32 = 0x0102_009c;
    const BHK_UNARY_ACTION_OBJECT_COUNT: u32 = 0x0126_8118;
    e.call(0x004b_50f0, &args![this]);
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
    e.call(0x004b_5120, &args![this]);
    e.mem.set_u32(this.addr(), BHK_ACTION_VTABLE);
    let count = e.mem.u32(BHK_ACTION_OBJECT_COUNT);
    e.mem
        .set_u32(BHK_ACTION_OBJECT_COUNT, count.wrapping_add(1));
    this
}

// Typed from 004b5950
pub fn globalfunc_query_limit(e: &mut Engine, collidable: Ptr) -> u32 {
    const LIMIT: i32 = 2;
    if e.call(0x004b_5980, &args![collidable]).i32() == LIMIT {
        e.call(0x004b_59c0, &args![collidable]).u32()
    } else {
        0
    }
}

// Typed from 004b5980
pub fn globalfunc_query_step(e: &mut Engine, this: Ptr) -> i32 {
    const STEP: u32 = 0x14;
    e.call(
        0x004b_59a0,
        &args![Ptr::<()>::new(this.addr().wrapping_add(STEP))],
    )
    .i32()
}

// Typed from 004b59c0
pub fn globalfunc_query_2(e: &mut Engine, collidable: Ptr) -> u32 {
    e.call(0x004b_59d0, &args![collidable]).u32()
}

// Typed from 004b59f0
pub fn globalfunc_query_in_order(e: &mut Engine, collidable: Ptr) -> u32 {
    if e.call(0x004b_5980, &args![collidable]).i32() == 1 {
        e.call(0x004b_59c0, &args![collidable]).u32()
    } else {
        0
    }
}

// Typed from 004b5a20
pub fn globalfunc_query_dynamic_cast(e: &mut Engine, object: Ptr) -> u32 {
    const CAST_CLASS: u32 = 0x0120_43f8;
    let property = e.call(0x004b_5a50, &args![object]).u32();
    e.call(0x0065_3270, &args![CAST_CLASS, property]).u32()
}

// Typed from 004b5a80
pub fn globalfunc_query_3(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x004b_5aa0, &args![object]).u32()
}

// Typed from 004b5ad0
pub fn globalfunc_query_dynamic_cast_2(e: &mut Engine, object: Ptr) -> u32 {
    const CAST_CLASS: u32 = 0x0126_8168;
    let property = e.call(0x004b_5a50, &args![object]).u32();
    e.call(0x0065_3270, &args![CAST_CLASS, property]).u32()
}

// Typed from 004b9950
pub fn globalfunc_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VERTEX_DIST_MAP_VTABLE: u32 = 0x0102_05b4;
    e.call(0x004b_99b0, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), VERTEX_DIST_MAP_VTABLE);
    this
}

// Typed from 004b9cd0
pub fn globalfunc_destruct_3(e: &mut Engine, this: Ptr) {
    const VERTEX_DIST_MAP_VTABLE: u32 = 0x0102_05b4;
    e.mem.set_u32(this.addr(), VERTEX_DIST_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004b_9d30, &args![this]);
}

// Typed from 004b9d60
pub fn ni_t_map_vertex_dist_new_item(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0xc;
    e.call(
        0x004b_9de0,
        &args![Ptr::<()>::new(this.addr().wrapping_add(STEP))],
    )
    .u32()
}

// Typed from 004be060
pub fn inventorychanges_query(e: &mut Engine, this: Ptr) -> f32 {
    e.call(0x004b_e080, &args![this]).f32()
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
    if (full_name != 0) && (e.call(0x0048_cee0, &args![full_name]).u32() != 0) {
        return e.call(0x0040_8da0, &args![full_name]).u32();
    }
    e.call(0x0040_3df0, &args![NO_NAME_STRING]).u32()
}

// Typed from 004c0bf0
pub fn inventorychanges_test_in_order(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x004c_0c30, &args![this]).bool() && (!e.call(0x004c_0c60, &args![this]).bool())
}

// Typed from 004d4de0
pub fn inventorychanges_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const NI_MAP_VTABLE: u32 = 0x0102_0924;
    e.call(0x004d_4e40, &args![this, size]);
    e.mem.set_u32(this.addr(), NI_MAP_VTABLE);
    this
}

// Typed from 004d4eb0
pub fn inventorychanges_destruct(e: &mut Engine, this: Ptr) {
    const NI_MAP_VTABLE: u32 = 0x0102_0924;
    e.mem.set_u32(this.addr(), NI_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004d_4f10, &args![this]);
}

// Typed from 004d5c60
pub fn misc_stat_manager_increment(e: &mut Engine, id: i32) {
    e.call(0x004d_5e10, &args![id, 1i32]);
}

// Typed from 004d5d40
pub fn miscstats_invoke(e: &mut Engine, _this: Ptr) {
    e.call(0x004d_5d50, &[]);
}

// Typed from 004d62a0
pub fn destruct_4(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const PREVIOUS_MANAGER: u32 = 0x011f_36f8;
    const LAST_MANAGER: u32 = 0x011f_36f4;
    const FIELD_18: u32 = 0x18;
    let base = this.addr();
    let title = e.mem.u32(base + FIELD_2C);
    e.call(0x0040_1030, &args![title]);
    e.call(0x004d_7490, &args![this]);
    e.call(0x004d_7470, &args![this]);
    e.call(0x004d_7440, &args![this]);
    e.mem.set_u32(PREVIOUS_MANAGER, 0);
    let cleared = e.mem.u32(PREVIOUS_MANAGER);
    e.mem.set_u32(LAST_MANAGER, cleared);
    e.call(0x004d_9070, &args![Ptr::<()>::new(base + FIELD_18)]);
}

// Typed from 004d85a0
pub fn query_in_order(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let entry = e.call(0x004d_85d0, &args![this, index]).u32();
    e.call(0x004a_3a40, &args![entry]).u32()
}

// Typed from 004d85d0
pub fn query_in_order_2(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let inner = e.call(0x004a_e750, &args![this]).u32();
    if inner == 0 {
        0
    } else {
        e.call(0x004d_8610, &args![Ptr::<()>::new(inner), index])
            .u32()
    }
}

// Typed from 004d8630
pub fn query_in_order_3(e: &mut Engine, this: Ptr) -> u32 {
    let inner = e.call(0x004a_e750, &args![this]).u32();
    let entry = if inner == 0 {
        0u32
    } else {
        e.call(0x004d_8670, &args![Ptr::<()>::new(inner)]).u32()
    };
    e.call(0x004a_3a40, &args![entry]).u32()
}

// Typed from 004d8fa0
pub fn construct_3(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const RECORD: u32 = 0x0102_0fe4;
    e.call(0x004d_9000, &args![this, size]);
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 004d9070
pub fn destruct_5(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0102_0fe4;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004d_90d0, &args![this]);
}

// Typed from 004d9100
pub fn construct_4(e: &mut Engine, this: Ptr, capacity: u32, growth: u32) -> Ptr {
    const RECORD: u32 = 0x0102_1024;
    e.call(
        0x004d_9210,
        &args![
            this,
            u16::from_le_bytes([capacity.to_le_bytes()[0], capacity.to_le_bytes()[1]]),
            u16::from_le_bytes([growth.to_le_bytes()[0], growth.to_le_bytes()[1]])
        ],
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 004de420
pub fn setting_t_ini_pref_setting_collection_destructor(e: &mut Engine, this: Ptr) {
    const SETTING_T_INI_PREF_VTABLE: u32 = 0x0102_2738;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), SETTING_T_INI_PREF_VTABLE);
    let collection = e.call(0x004d_e490, &[]).ptr::<()>();
    e.vcall(collection.addr(), SLOT, &args![this]);
    e.call(0x0040_4950, &args![this]);
}

// Typed from 004de490
pub fn ini_pref_setting_collection_read_global(e: &mut Engine) -> Ptr {
    const INI_PREF_SETTING_COLLECTION_INSTANCE: u32 = 0x011f_35a0;
    e.call(0x004d_e4a0, &[]);
    Ptr::<()>::new(e.mem.u32(INI_PREF_SETTING_COLLECTION_INSTANCE))
}

// Typed from 004de4a0
pub fn ini_pref_setting_collection_initialize_globals(e: &mut Engine) {
    const INI_PREF_SETTING_COLLECTION_INSTANCE: u32 = 0x011f_35a0;
    const INI_PREF_SETTING_COLLECTION_SIZE: u32 = 0x114;
    if e.mem.u32(INI_PREF_SETTING_COLLECTION_INSTANCE) != 0 {
        return;
    }
    let block = e
        .call(0x0040_1000, &args![INI_PREF_SETTING_COLLECTION_SIZE])
        .ptr::<()>();
    let instance = if block.is_null() {
        0u32
    } else {
        e.call(0x004d_e530, &args![block]).u32()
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
    e.call(0x004f_9e30, &args![this]);
    e.call(0x0046_ffb0, &args![this.addr() + FIELD_1C]);
    e.call(0x0048_3630, &args![this]);
}

// Typed from 004faa00
pub fn construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x004f_aa20, &args![this]);
    this
}

// Typed from 004fc160
pub fn tes_form_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FORM_PART_OFFSET: u32 = 0x14;
    e.call(
        0x004f_c170,
        &args![
            Ptr::<()>::new(this.addr().wrapping_sub(FORM_PART_OFFSET)),
            flags
        ],
    )
    .ptr::<()>()
}

// Typed from 004fc1a0
pub fn destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const MODEL_PART_OFFSET: u32 = 0x44;
    e.call(
        0x004f_c170,
        &args![
            Ptr::<()>::new(this.addr().wrapping_sub(MODEL_PART_OFFSET)),
            flags
        ],
    )
    .ptr::<()>()
}

// Typed from 004fc2e0
pub fn bgsplaceablewater_construct(e: &mut Engine, this: Ptr) {
    let flags = e.call(0x0062_4700, &args![this]).u32();
    e.call(0x0084_3170, &args![flags]);
    e.call(0x004f_c360, &args![this, 1u8]);
    e.call(0x004f_c380, &args![this, 1u8]);
    e.call(0x004f_c3a0, &args![this, 1u8]);
    e.call(0x004f_c3c0, &args![this, 1u8]);
    e.call(0x004f_c3e0, &args![this, 1u8]);
    e.call(0x004f_c400, &args![this, 1u8]);
    e.call(0x004f_c450, &args![this, 0u8]);
    e.call(0x004f_c470, &args![this, 0u8]);
    e.call(0x004f_c490, &args![this, 1u8]);
    e.call(0x004f_c420, &args![this, 1u8]);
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
    e.call(0x0050_e820, &args![this]);
    e.call(0x0040_2d00, &args![object + FULL_NAME]);
    e.call(0x0048_8f50, &args![object + MODEL]);
    e.call(0x004f_9d90, &args![object + PRELOADABLE]);
    e.call(0x0047_5350, &args![object + DESTRUCTIBLE]);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object + FULL_NAME, FULL_NAME_VTABLE);
    e.mem.set_u32(object + MODEL, MODEL_VTABLE);
    e.mem.set_u32(object + PRELOADABLE, PRELOADABLE_VTABLE);
    e.mem.set_u32(object + DESTRUCTIBLE, DESTRUCTIBLE_VTABLE);
    e.call(0x004f_cc00, &args![this.byte_add(DATA)]);
    e.call(0x0048_8f50, &args![object + MUZZLE_FLASH_MODEL]);
    e.call(0x004f_15a0, &args![this, FORM_TYPE_PROJECTILE]);
    e.call(0x004f_d050, &args![this]);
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
    e.call(0x004f_d090, &args![this]);
    e.call(0x0048_9070, &args![object + MUZZLE_FLASH_MODEL]);
    e.call(0x0047_5380, &args![object + DESTRUCTIBLE]);
    e.call(0x0048_9070, &args![object + MODEL]);
    e.call(0x0059_1300, &args![object + FULL_NAME]);
    e.call(0x0050_e9f0, &args![this]);
}

// Typed from 004fde40
pub fn bgsprojectile_test_rt_dynamic_cast(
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
    let base = e.call(0x0041_81e0, &args![projectile]).u32();
    if (e.call(0x004f_df20, &args![Ptr::<()>::new(base)]).bool()
        && (!e.call(0x0044_4d00, &args![projectile, ARGUMENT]).bool()))
        && e.vcall(projectile, SLOT, &args![actor, 0u32]).bool()
    {
        return true;
    }
    let base = e.call(0x0041_81e0, &args![projectile]).u32();
    if e.call(0x004f_df40, &args![Ptr::<()>::new(base)]).bool() {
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
    if e.call(0x0040_1170, &args![form]).u32() != TALKING_ACTIVATOR_TYPE {
        return false;
    }
    (e.call(0x004f_edc0, &args![form]).u32().to_le_bytes()[0]) != 0
}

// Typed from 004fee20
pub fn bgstalkingactivator_test_activator_test_5113_d0(e: &mut Engine, this: Ptr) -> bool {
    ((e.call(0x004f_edc0, &args![this]).u32().to_le_bytes()[0]) != 0)
        && e.call(0x0051_13d0, &args![this]).bool()
}

// Typed from 004fee60
pub fn bgstalkingactivator_test_form_type(e: &mut Engine, form: Ptr) -> bool {
    const TALKING_ACTIVATOR_TYPE: u32 = 0x16;
    if form.is_null() || (e.call(0x0040_1170, &args![form]).u32() != TALKING_ACTIVATOR_TYPE) {
        return false;
    }
    ((e.call(0x004f_edc0, &args![form]).u32().to_le_bytes()[0]) != 0)
        && e.call(0x004f_ee20, &args![form]).bool()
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
    e.call(0x004f_fc90, &args![this]);
    e.call(0x0046_ffb0, &args![base + FIELD_98]);
    e.call(0x0051_0640, &args![this]);
}

// Typed from 00500960
pub fn terminal_menu_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_64: u32 = 0x64;
    const STEP: u32 = 0x18;
    const P_DISPLAY_NOTE: u32 = 0x6c;
    const P_SUB_MENU: u32 = 0x70;
    const C_FLAGS: u32 = 0x74;
    let base = this.addr();
    e.call(0x0040_37b0, &args![base]);
    e.call(0x0040_37b0, &args![base + FIELD_8]);
    e.call(0x005a_a0f0, &args![base + FIELD_10]);
    e.call(0x0068_0890, &args![base + FIELD_64]);
    e.call(0x0048_4ab0, &args![base + FIELD_10, false]);
    e.call(0x0048_4490, &args![base + FIELD_10]);
    let header = Ptr::<()>::new(((Ptr::<()>::new(base + FIELD_10)).addr()).wrapping_add(STEP));
    e.mem.set_u8(header.addr() + FIELD_10, 0);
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
    let level = e.call(0x0050_11a0, &args![this, reference]).u32();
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
    const STEP: u32 = 0x18;
    let script = this.addr() + FIELD_10;
    let header = Ptr::<()>::new(((Ptr::<()>::new(script)).addr()).wrapping_add(STEP));
    e.mem.set_u8(header.addr() + FIELD_10, 0);
    let extra = e.call(0x005d_43c0, &args![reference]).u32();
    let locals = e.call(0x0041_8830, &args![extra]).u32();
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
    let value = if (level == difficulty) && (!e.call(0x0050_15d0, &args![this]).bool()) {
        u32::MAX
    } else {
        level & MASK
    };
    let extra = e.call(0x005d_43c0, &args![reference]).u32();
    e.call(0x0041_bf80, &args![extra, value]);
}

// Typed from 00501c30
pub fn test(e: &mut Engine, this: Ptr, text: u32) -> bool {
    !e.call(0x0050_1c60, &args![this, text]).bool()
}

// Typed from 00501c60
pub fn test_2(e: &mut Engine, this: Ptr, text: u32) -> bool {
    e.call(0x0050_1c90, &args![this, text, 1u8]).i32() == 0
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
    e.call(0x0050_3e70, &args![this]);
    e.call(0x0040_37d0, &args![base + FIELD_94]);
    e.call(0x0047_b520, &args![base + FIELD_88]);
    e.call(0x0047_5380, &args![base + FIELD_80]);
    e.call(0x0048_e7d0, &args![base + FIELD_78]);
    e.call(0x0047_a1a0, &args![base + FIELD_68]);
    e.call(0x0040_2c40, &args![base + FIELD_5C]);
    e.call(0x0048_a490, &args![base + FIELD_3C]);
    e.call(0x0059_1300, &args![base + FIELD_30]);
    e.call(0x0050_e9f0, &args![this]);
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
    e.call(0x0050_4620, &args![this]);
    e.call(
        0x00ec_5fce,
        &args![base + FIELD_164, ARGUMENT, ARGUMENT_2, ARGUMENT_3],
    );
    e.call(
        0x00ec_5fce,
        &args![base + FIELD_24, ARGUMENT_4, ARGUMENT_5, ARGUMENT_6],
    );
    e.call(0x0059_1300, &args![base + FIELD_18]);
    e.call(0x0048_3630, &args![this]);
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
    let source = e.call(0x0050_5000, &args![]).u32();
    if source != 0 {
        let data = e.call(0x0043_c490, &args![source]).u32();
        e.call(0x0040_1460, &args![base + FIELD_58, data, ARGUMENT]);
        let data = e.call(0x006a_b360, &args![source]).u32();
        e.call(0x0040_1460, &args![base + FIELD_B4, data, ARGUMENT_2]);
        let data = e.call(0x0050_0940, &args![source]).u32();
        e.call(0x0040_1460, &args![base + FIELD_18, data, ARGUMENT_3]);
    } else {
        e.call(0x0040_3d30, &args![base + FIELD_58, 0u32, ARGUMENT]);
        e.call(0x0040_3d30, &args![base + FIELD_B4, 0u32, ARGUMENT_2]);
        e.call(0x0040_3d30, &args![base + FIELD_18, 0u32, ARGUMENT_3]);
    }
}

// Typed from 00505db0
pub fn initialize_data_invoke_data(e: &mut Engine, this: Ptr) {
    let data = e.call(0x0050_0940, &args![this]).u32();
    e.call(0x0050_6510, &args![Ptr::<()>::new(data)]);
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
    e.call(0x0050_6510, &args![this]);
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
    let shader = e.call(0x00ba_68d0, &args![first, second]).u32();
    e.call(0x0050_7060, &args![this, Ptr::<()>::new(shader), flag]);
    e.call(
        0x00ba_6e00,
        &args![shader, engine_core::x87::x87_quiet_bits(time)],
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
    let lower = e.call(0x008d_01e0, &args![this]).f32();
    let upper = e.call(0x0064_4930, &args![this]).f32();
    let second_span = e.call(0x0050_7e10, &args![this]).f32();
    let decay_span = e.call(0x006c_a4e0, &args![this]).f32();
    let first_span = e.call(0x0051_b8e0, &args![this]).f32();
    e.call(
        0x0050_82b0,
        &args![
            this,
            engine_core::x87::x87_quiet(value),
            engine_core::x87::x87_quiet(step),
            engine_core::x87::x87_quiet(time),
            active,
            first_span,
            decay_span,
            second_span,
            upper,
            lower
        ],
    )
    .f32()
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
    let lower = e.call(0x009a_9350, &args![this]).f32();
    let upper = e.call(0x009a_7c40, &args![this]).f32();
    let second_span = e.call(0x0050_8100, &args![this]).f32();
    let decay_span = e.call(0x0050_8120, &args![this]).f32();
    let first_span = e.call(0x0075_9450, &args![this]).f32();
    e.call(
        0x0050_82b0,
        &args![
            this,
            engine_core::x87::x87_quiet(value),
            engine_core::x87::x87_quiet(step),
            engine_core::x87::x87_quiet(time),
            active,
            first_span,
            decay_span,
            second_span,
            upper,
            lower
        ],
    )
    .f32()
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
    let lower = e.call(0x009c_dac0, &args![this]).f32();
    let upper = e.call(0x0051_b860, &args![this]).f32();
    let second_span = e.call(0x0050_81b0, &args![this]).f32();
    let decay_span = e.call(0x0063_9b20, &args![this]).f32();
    let first_span = e.call(0x009d_1b50, &args![this]).f32();
    e.call(
        0x0050_82b0,
        &args![
            this,
            engine_core::x87::x87_quiet(value),
            engine_core::x87::x87_quiet(step),
            engine_core::x87::x87_quiet(time),
            active,
            first_span,
            decay_span,
            second_span,
            upper,
            lower
        ],
    )
    .f32()
}

// Typed from 00508f90
pub fn tes_furniture_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_68: u32 = 0x68;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    e.call(0x0047_8be0, &args![this.addr() + FIELD_68, this]);
    e.call(0x0050_9350, &args![this]);
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 0050a1d0
pub fn tes_form_start_form(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const FIELD_48: u32 = 0x48;
    const ARGUMENT: u32 = 0x20;
    let base = this.addr();
    e.call(0x0048_55a0, &args![this]);
    e.call(0x0048_91d0, &args![base + FIELD_30, CHUNK_MODL, CHUNK_MODT]);
    if e.call(0x0040_1500, &args![]).bool() {
        e.call(0x0050_a120, &args![Ptr::<()>::new(base + FIELD_48)]);
    }
    e.call(0x0048_5e20, &args![this, base + FIELD_48, ARGUMENT]);
    if e.call(0x0040_1500, &args![]).bool() {
        e.call(0x0050_a120, &args![Ptr::<()>::new(base + FIELD_48)]);
    }
    e.call(0x0048_5680, &args![this]);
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
    e.call(0x0048_55a0, &args![this]);
    e.call(
        0x0048_a520,
        &args![base + FIELD_3C, SIG_MODL, SIG_MODT, SIG_MODS],
    );
    e.call(0x0048_cca0, &args![base + FIELD_78]);
    e.call(0x0047_7f20, &args![base + FIELD_94]);
    if (e.mem.u32(base + FIELD_A8) & MASK) != 0 {
        e.call(0x0048_7010, &args![base + FIELD_30]);
        e.call(0x0048_e370, &args![base + FIELD_5C, SIG_ICON]);
        e.call(0x0047_a240, &args![base + FIELD_68, SIG_MICO]);
    } else {
        let flags = e.mem.u32(base + FIELD_A8) & MASK_2;
        e.mem.set_u32(base + FIELD_A8, flags);
        e.mem.set_u32(base + FIELD_9C, u32::MAX);
    }
    if (e.call(0x0040_1500, &args![]).u32().to_le_bytes()[0]) != 0 {
        e.call(0x0069_3dc0, &args![base + FIELD_9C]);
    }
    e.call(0x0048_5e20, &args![this, base + FIELD_9C, ARGUMENT]);
    if (e.call(0x0040_1500, &args![]).u32().to_le_bytes()[0]) != 0 {
        e.call(0x0069_3dc0, &args![base + FIELD_9C]);
    }
    let fade = engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_B4));
    e.call(0x0048_5910, &args![SIG_FNAM, fade]);
    let sound = e.mem.u32(base + FIELD_B8);
    if sound != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, sound)
        );
        e.call(0x0048_5910, &args![SIG_SNAM, id]);
    }
    e.call(0x0048_5680, &args![this]);
}

// Typed from 0050e620
pub fn test_3(e: &mut Engine, this: Ptr, value: u8) -> bool {
    e.call(0x0050_e640, &args![this, value]).bool()
}

// Typed from 0050e680
pub fn query_step(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const STEP: u32 = 0x8c;
    e.call(
        0x0050_e4f0,
        &args![Ptr::<()>::new(this.addr().wrapping_sub(STEP)), argument],
    )
    .u16()
}

// Typed from 00510110
pub fn invoke(e: &mut Engine, this: Ptr) {
    e.call(0x0051_02e0, &args![this]);
}

// Typed from 005102b0
pub fn query_offset(e: &mut Engine, this: Ptr, node: u32) -> u32 {
    const FIELD_8: u32 = 8;
    let tail = e.mem.u32(this.addr() + FIELD_8);
    e.call(0x0051_01e0, &args![this, tail, node]).u32()
}

// Typed from 005103a0
pub fn query_c_string_length(e: &mut Engine, this: Ptr, needle: u32, position: u32) -> u32 {
    let length = e.call(0x0044_a670, &args![needle]).u32();
    e.call(0x0051_03d0, &args![this, needle, position, length])
        .u32()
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
    e.call(0x0051_7610, &args![this]);
    e.call(0x0046_ffb0, &args![base + FIELD_88]);
    e.call(0x0047_5380, &args![base + FIELD_68]);
    e.call(0x0048_a490, &args![base + FIELD_3C]);
    e.call(0x0059_1300, &args![base + FIELD_30]);
    e.call(0x0050_f740, &args![this]);
}

// Typed from 00517630
pub fn query_object_proxy(e: &mut Engine, this: Ptr) -> u32 {
    const VALUE: u32 = 5;
    let proxy = e.call(0x004a_e750, &args![this]).u32();
    if proxy == 0 {
        VALUE
    } else {
        e.call(0x0051_7670, &args![Ptr::<()>::new(proxy)]).u32()
    }
}

// Typed from 00517670
pub fn query_plus_e0(e: &mut Engine, this: Ptr) -> u32 {
    let member = e.call(0x009d_9f40, &args![this]).u32();
    e.call(0x0051_7690, &args![Ptr::<()>::new(member)]).u32()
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
        e.call(0x0051_9270, &args![this, bits]);
    }
}

// Typed from 00519bf0
pub fn tesobjectdoor_destruct(e: &mut Engine, this: Ptr) {
    const POINTER_MAP_VTABLE: u32 = 0x0102_b3d0;
    e.mem.set_u32(this.addr(), POINTER_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0051_9c50, &args![this]);
}

// Typed from 0051d000
pub fn tesobjecttree_invoke_argument_3(e: &mut Engine, this: Ptr, mode: u16) {
    const ARGUMENT_3: u16 = 7;
    e.call(0x0051_d020, &args![this, mode, ARGUMENT_3, 0u16]);
}

// Typed from 0051d060
pub fn tesobjecttree_invoke_argument_3_2(e: &mut Engine, this: Ptr, on: u8) {
    const ARGUMENT_3: u16 = 8;
    e.call(0x0051_d080, &args![this, on, ARGUMENT_3]);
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
    e.call(0x0051_d190, &args![this]);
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
    e.call(
        0x00ec_5fce,
        &args![
            this.addr().wrapping_add(TEXTURE_NAMES_OFFSET),
            TEXTURE_NAME_SIZE,
            TEXTURE_NAME_COUNT,
            STRING_DESTRUCT
        ],
    );
    e.call(0x004a_7090, &args![this]);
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
    let cell = e.call(0x0052_7900, &args![this]).u32();
    if cell == 0 {
        return false;
    }
    let tes = e.mem.u32(TES_SINGLETON);
    e.call(0x0045_11e0, &args![tes, cell, 0u32]).bool()
}

// Typed from 00527ba0
pub fn bgs_world_location_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const ARGUMENT: u32 = 0xc;
    const P_SPACE: u32 = 0xc;
    e.call(0x0086_4980, &args![buffer, this, ARGUMENT]);
    let id = e.call(0x0086_48a0, &args![buffer]).u32();
    let space = e.call(0x0048_39c0, &args![id]).u32();
    e.mem.set_u32(this.byte_add(P_SPACE).addr(), space);
    let space = e.mem.u32(this.byte_add(P_SPACE).addr());
    if !e.call(0x0052_7b20, &args![space]).bool() {
        e.mem.set_u32(this.byte_add(P_SPACE).addr(), 0);
    }
}

// Typed from 0052d160
pub fn tesimagespacemodifier_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0052_d180, &args![this]);
    this
}

// Typed from 00540d10
pub fn teslandtexture_destruct(e: &mut Engine, this: Ptr) {
    const LAND_TEXTURE_VTABLE: u32 = 0x0102_e6c4;
    const FIELD_20: u32 = 0x20;
    e.mem.set_u32(this.addr(), LAND_TEXTURE_VTABLE);
    e.call(0x0054_0dc0, &args![this]);
    e.call(0x0046_ffb0, &args![this.addr() + FIELD_20]);
    e.call(0x0048_3630, &args![this]);
}

// Typed from 00581b00
pub fn tes_weather_init_item(e: &mut Engine, this: Ptr) {
    const IMAGE_SPACE_MODIFIERS: u32 = 0x18;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    e.call(
        0x0058_20a0,
        &args![Ptr::<()>::new(this.addr() + IMAGE_SPACE_MODIFIERS), this],
    );
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 00581be0
pub fn tes_weather_clear_data(e: &mut Engine, this: Ptr) {
    const SOUND_LIST: u32 = 0x1f8;
    e.call(
        0x0058_1f50,
        &args![Ptr::<()>::new(this.addr() + SOUND_LIST)],
    );
}

// Typed from 00581fd0
pub fn base_form_component_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const MODIFIABLE_COUNT_FORM_VTABLE: u32 = 0x0103_1838;
    e.call(0x0040_2d30, &args![this]);
    e.mem.set_u32(this.addr(), MODIFIABLE_COUNT_FORM_VTABLE);
    e.call(0x0058_2000, &args![this]);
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
        e.call(0x008d_7dc0, &args![next, previous]);
    }
    let array = e.mem.u32(this.addr() + FORM_ARRAY);
    e.call(0x0048_6b80, &args![array, index]);
    let array = e.mem.u32(this.addr() + FORM_ARRAY);
    e.call(0x0061_bdc0, &args![array]);
}

// Typed from 0058b7d0
pub fn destruct_8(e: &mut Engine, this: Ptr) {
    const MEMBER: u32 = 0x18;
    e.call(0x0058_b830, &args![Ptr::<()>::new(this.addr() + MEMBER)]);
    e.call(0x0058_b450, &args![this]);
}

// Typed from 0058bc30
pub fn ni_t_array_construct(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const CAMERA_PATH_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0103_2750;
    e.call(
        0x0058_bcc0,
        &args![
            this,
            u16::from_le_bytes([max_size.to_le_bytes()[0], max_size.to_le_bytes()[1]]),
            u16::from_le_bytes([grow_by.to_le_bytes()[0], grow_by.to_le_bytes()[1]])
        ],
    );
    e.mem
        .set_u32(this.addr(), CAMERA_PATH_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 0058f820
pub fn bgsimpactdataset_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const MAP_VTABLE: u32 = 0x0103_3470;
    e.call(0x0058_f880, &args![this, buckets]);
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 0058f900
pub fn bgsimpactdataset_destruct(e: &mut Engine, this: Ptr) {
    const MAP_VTABLE: u32 = 0x0103_3470;
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0058_f960, &args![this]);
}

// Typed from 0058fa90
pub fn bgs_list_form_destruct(e: &mut Engine, this: Ptr) {
    const LIST_FORM_VTABLE: u32 = 0x0103_34b4;
    const FIELD_18: u32 = 0x18;
    e.mem.set_u32(this.addr(), LIST_FORM_VTABLE);
    e.call(0x0058_fb00, &args![this]);
    e.call(0x0046_ffb0, &args![this.byte_add(FIELD_18)]);
    e.call(0x0048_3630, &args![this]);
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
    e.call(0x0059_06d0, &args![this]);
    e.call(0x0046_ffb0, &args![base + FIELD_30]);
    e.call(0x0059_1300, &args![base + FIELD_18]);
    e.call(0x0048_3630, &args![this]);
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
    e.call(0x0059_24d0, &args![this]);
    e.call(
        0x00ec_5fce,
        &args![base + TEXTURES, ARGUMENT, ARGUMENT_2, TEXTURE_DESTRUCTOR],
    );
    e.call(0x004a_7090, &args![base + FIELD_30]);
    e.call(0x0050_e9f0, &args![this]);
}

// Typed from 0059b940
pub fn tes_form_destruct_4(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0103_4b4c;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0103_4b38;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    e.call(0x0059_b9c0, &args![this]);
    e.call(0x0059_1300, &args![base + FIELD_18]);
    e.call(0x0048_3630, &args![this]);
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
    e.call(0x005a_6880, &args![this]);
    e.call(0x0040_37d0, &args![base + FIELD_38]);
    e.call(0x0046_ffb0, &args![base + FIELD_2C]);
    e.call(0x0048_e2e0, &args![base + FIELD_18]);
    e.call(0x0048_3630, &args![this]);
}

// Typed from 005a6880
pub fn tesloadscreen_clear(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    e.call(0x005a_6e50, &args![this]);
    e.mem.set_u32(this.addr() + FIELD_34, 0);
    e.call(0x0048_3710, &args![this]);
}

// Typed from 005e6540
pub fn bgsentrypointfunction_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ACTIVATE_CHOICE_VTABLE: u32 = 0x0104_6340;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_5C: u32 = 0x5c;
    e.call(0x005e_6420, &args![this]);
    e.mem.set_u32(this.addr(), ACTIVATE_CHOICE_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    e.call(0x005a_a0f0, &args![this.addr() + FIELD_8]);
    e.mem.set_u16(this.addr() + FIELD_5C, 0);
    e.call(0x005e_6c30, &args![this]);
    this
}

// Typed from 005e6600
pub fn bgsentrypointfunction_destruct(e: &mut Engine, this: Ptr) {
    const ACTIVATE_CHOICE_VTABLE: u32 = 0x0104_6340;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this.addr(), ACTIVATE_CHOICE_VTABLE);
    e.call(0x005e_6c60, &args![this, Ptr::<()>::NULL]);
    e.call(0x005a_a1a0, &args![this.addr() + FIELD_8]);
    e.call(0x005e_6470, &args![this]);
}

// Typed from 005e6760
pub fn bgs_entry_point_function_data_one_value_save(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const CHUNK_EPFD: u32 = 0x4446_5045;
    e.call(0x005e_6250, &args![this]);
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + FIELD_4));
    e.call(0x0048_5910, &args![CHUNK_EPFD, value]);
}

// Typed from 005e6ab0
pub fn bgs_entry_point_function_data_leveled_list_save(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const CHUNK_EPFD: u32 = 0x4446_5045;
    e.call(0x005e_6250, &args![this]);
    let list = e.mem.u32(this.addr() + FIELD_4);
    if list != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, list)
        );
        e.call(0x0048_5910, &args![CHUNK_EPFD, id]);
    }
}

// Typed from 005e6e50
pub fn bgs_entry_point_function_data_activate_choice_save(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const CHUNK_EPF2: u32 = 0x3246_5045;
    const FIELD_5C: u32 = 0x5c;
    const CHUNK_EPF3: u32 = 0x3346_5045;
    e.call(0x005e_6250, &args![this]);
    let label = e.mem.u32(this.addr() + FIELD_4);
    if (label != 0) && (e.call(0x00ec_6130, &args![label]).u32() != 0) {
        let label = e.mem.u32(this.addr() + FIELD_4);
        let length = e.call(0x0044_a670, &args![label]).u32();
        let label = e.mem.u32(this.addr() + FIELD_4);
        e.call(
            0x0048_56f0,
            &args![CHUNK_EPF2, label, length.wrapping_add(1)],
        );
    }
    let word = u32::from(e.mem.u16(this.addr() + FIELD_5C));
    e.call(0x0048_5950, &args![CHUNK_EPF3, word]);
    let script = e.call(0x0041_3f40, &args![this]).u32();
    e.call(0x005a_be00, &args![script]);
}

// Typed from 005e9130
pub fn bgsnote_update_p_note_data(e: &mut Engine, this: Ptr, sound: u32) {
    const P_NOTE_DATA: u32 = 0x6c;
    if e.call(0x005e_8d40, &args![this]).i32() == 0 {
        e.mem.set_u32(this.byte_add(P_NOTE_DATA).addr(), sound);
    }
}

// Typed from 005e9190
pub fn bgsnote_invoke_limit(e: &mut Engine, this: Ptr, value: u32) {
    const LIMIT: i32 = 2;
    const P_NOTE_DATA: u32 = 0x6c;
    const SLOT: u32 = 8;
    if e.call(0x005e_8d40, &args![this]).i32() == LIMIT {
        let data = e.mem.u32(this.byte_add(P_NOTE_DATA).addr());
        e.vcall(data, SLOT, &args![value]);
    }
}

// Typed from 005e9200
pub fn bgsnote_invoke_p_note_data(e: &mut Engine, this: Ptr, value: u32) {
    const P_NOTE_DATA: u32 = 0x6c;
    const SLOT: u32 = 8;
    if e.call(0x005e_8d40, &args![this]).i32() == 1 {
        let data = e.mem.u32(this.byte_add(P_NOTE_DATA).addr());
        e.vcall(data, SLOT, &args![value]);
    }
}

// Typed from 005e9270
pub fn bgsnote_update_limit(e: &mut Engine, this: Ptr, topic: u32) {
    const LIMIT: i32 = 3;
    const P_NOTE_DATA: u32 = 0x6c;
    if e.call(0x005e_8d40, &args![this]).i32() == LIMIT {
        e.mem.set_u32(this.byte_add(P_NOTE_DATA).addr(), topic);
    }
}

// Typed from 005e92a0
pub fn bgs_note_get_note_speaker(e: &mut Engine, this: Ptr) -> u32 {
    const LIMIT: i32 = 3;
    const P_SPEAKER: u32 = 0x70;
    if e.call(0x005e_8d40, &args![this]).i32() == LIMIT {
        e.mem.u32(this.byte_add(P_SPEAKER).addr())
    } else {
        0
    }
}

// Typed from 005e92d0
pub fn bgsnote_update_limit_2(e: &mut Engine, this: Ptr, speaker: u32) {
    const LIMIT: i32 = 3;
    const P_SPEAKER: u32 = 0x70;
    if e.call(0x005e_8d40, &args![this]).i32() == LIMIT {
        e.mem.set_u32(this.byte_add(P_SPEAKER).addr(), speaker);
    }
}

// Typed from 005e9800
pub fn bgsperk_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const QUEST_PERK_ENTRY_VTABLE: u32 = 0x0104_6b84;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.call(0x005e_9530, &args![this]);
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
    e.call(0x005e_9620, &args![this, 0u8]);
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
    if e.call(0x0040_1500, &args![]).bool() {
        e.call(0x0050_3210, &args![base + FIELD_8]);
    }
    e.call(0x0048_5990, &args![CHUNK_DATA, base + FIELD_8, ARGUMENT]);
    if e.call(0x0040_1500, &args![]).bool() {
        e.call(0x0050_3210, &args![base + FIELD_8]);
    }
    e.mem.set_u32(base + FIELD_8, quest);
    e.call(0x005e_9690, &args![this]);
}

// Typed from 005e9bd0
pub fn bgsperk_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const ABILITY_PERK_ENTRY_VTABLE: u32 = 0x0104_6c44;
    const FIELD_8: u32 = 8;
    e.call(0x005e_9530, &args![this]);
    e.mem.set_u32(this.addr(), ABILITY_PERK_ENTRY_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_8, 0);
    this
}

// Typed from 005e9dd0
pub fn bgs_ability_perk_entry_save(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const CHUNK_DATA: u32 = 0x4154_4144;
    e.call(0x005e_9620, &args![this, 1u8]);
    let ability = e.mem.u32(this.addr() + FIELD_8);
    if ability != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, ability)
        );
        e.call(0x0048_5910, &args![CHUNK_DATA, id]);
    }
    e.call(0x005e_9690, &args![this]);
}

// Typed from 005e9f60
pub fn bgsperk_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const ENTRY_POINT_PERK_ENTRY_VTABLE: u32 = 0x0104_6d0c;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_A: u32 = 0xa;
    const FIELD_9: u32 = 9;
    e.call(0x005e_9530, &args![this]);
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
    e.call(0x005e_a230, &args![this]);
    e.call(0x005e_9590, &args![this]);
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
        e.call(0x005e_a2c0, &args![Ptr::<()>::new(conditions), ARGUMENT_2]);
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
    e.call(0x005e_aca0, &args![this]);
    e.call(0x0046_ffb0, &args![base + FIELD_48]);
    e.call(0x0068_08b0, &args![base + FIELD_40]);
    e.call(0x0040_2c40, &args![base + FIELD_2C]);
    e.call(0x0059_1300, &args![base + FIELD_18]);
    e.call(0x0048_3630, &args![this]);
}

// Typed from 005ec5d0
pub fn player_character_update_quest_test(e: &mut Engine, this: Ptr, state: u32) {
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x2000_0000;
    const FIELD_20: u32 = 0x20;
    const PLAYER: u32 = 0x011d_ea3c;
    const LIMIT: u32 = 3;
    let base = this.addr();
    let quest = e.call(0x0044_edb0, &args![this]).u32();
    e.vcall(quest, SLOT, &args![RECORD]);
    if (state == 1) || (e.mem.u32(base + FIELD_20) == 0) {
        if state == 1 {
            if !e.call(0x0059_e400, &args![quest]).bool() {
                e.call(0x0060_c9c0, &args![quest, 1u32]);
                let player = e.mem.u32(PLAYER);
                if e.call(0x005c_bb50, &args![player]).u32() == 0 {
                    let player = e.mem.u32(PLAYER);
                    e.call(0x0095_29d0, &args![player, quest]);
                }
            }
            let text = e.call(0x005e_c330, &args![this]).u32();
            e.call(0x0077_a5b0, &args![text, 0u32, 0u32]);
            if !e.call(0x005e_c6e0, &args![Ptr::<()>::new(quest)]).bool() {
                e.call(0x0077_a480, &args![quest]);
                e.call(0x005e_c700, &args![Ptr::<()>::new(quest), 1u8]);
            }
        }
        let player = e.mem.u32(PLAYER);
        e.call(0x0095_2a20, &args![player, this]);
    }
    if ((state == LIMIT) && (e.mem.u32(base + FIELD_20) == 1))
        && (!e.call(0x0059_e400, &args![quest]).bool())
    {
        let text = e.call(0x005e_c330, &args![this]).u32();
        e.call(0x0077_a5b0, &args![text, 1u32, 0u32]);
    }
    e.mem.set_u32(base + FIELD_20, state);
}

// Typed from 005ec8f0
pub fn test_4(e: &mut Engine, this: Ptr, other: u32) -> bool {
    !e.call(0x005e_c760, &args![this, other]).bool()
}

// Typed from 005ece20
pub fn test_5(e: &mut Engine, this: Ptr, other: u32) -> bool {
    !e.call(0x005e_cd10, &args![this, other]).bool()
}

// Typed from 005ed1b0
pub fn test_6(e: &mut Engine, this: Ptr, other: u32) -> bool {
    !e.call(0x005e_d160, &args![this, other]).bool()
}

// Typed from 005ed760
pub fn construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_40: u32 = 0x40;
    e.mem.set_u8(this.addr(), 0);
    e.call(0x005e_d790, &args![Ptr::<()>::new(this.addr() + FIELD_4)]);
    e.call(0x005e_ee30, &args![this.addr() + FIELD_40]);
    this
}

// Typed from 005ed850
pub fn construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    e.mem.set_u8(this.addr(), 0);
    e.call(0x005e_d8c0, &args![Ptr::<()>::new(this.addr() + FIELD_4)]);
    e.call(0x005e_ede0, &args![this.addr() + FIELD_20]);
    e.call(0x005e_efc0, &args![this.addr() + FIELD_30]);
    this
}

// Typed from 005ed9f0
pub fn construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u8(this.addr(), 0);
    e.call(0x0040_37b0, &args![this.addr() + FIELD_4]);
    e.call(0x005e_da60, &args![Ptr::<()>::new(this.addr() + FIELD_C)]);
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
    e.call(0x005e_dfb0, &args![this]);
    e.call(0x0059_1300, &args![base + FIELD_118]);
    e.call(0x005e_dbd0, &args![Ptr::<()>::new(base + FIELD_F4)]);
    e.call(0x005e_db70, &args![Ptr::<()>::new(base + FIELD_D0)]);
    e.call(0x005e_db10, &args![Ptr::<()>::new(base + FIELD_90)]);
    e.call(0x005e_daf0, &args![Ptr::<()>::new(base + FIELD_40)]);
    e.call(0x0048_9070, &args![base + FIELD_18]);
    e.call(0x0048_3630, &args![this]);
}

// Typed from 005ef1a0
pub fn bgsragdoll_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const LOOK_IK_ARRAY_VTABLE: u32 = 0x0104_730c;
    e.mem.set_u32(this.addr(), LOOK_IK_ARRAY_VTABLE);
    e.call(0x005e_fb30, &args![this, 0u32, 0u32]);
    this
}

// Typed from 005ef380
pub fn bgsragdoll_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const GRAB_IK_ARRAY_VTABLE: u32 = 0x0104_7320;
    e.mem.set_u32(this.addr(), GRAB_IK_ARRAY_VTABLE);
    e.call(0x005e_fd40, &args![this, 0u32, 0u32]);
    this
}

// Typed from 005f60e0
pub fn update_offset_2(e: &mut Engine, this: Ptr, amount: u32) {
    const FIELD_6C: u32 = 0x6c;
    let at = this.addr() + FIELD_6C;
    let value = e.mem.u32(at).wrapping_add(amount);
    e.mem.set_u32(at, value);
    e.call(0x005f_5800, &args![this]);
}

// Typed from 005f6e20
pub fn tesclass_test_is_valid_skill(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x20;
    let skill = e.call(0x005f_6dd0, &args![this]).u32();
    if e.call(0x0047_f060, &args![skill]).bool() {
        true
    } else {
        e.call(0x005f_6df0, &args![this, ARGUMENT]);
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
    if e.call(0x0046_1580, &args![base + FLAGS_OBJECT_OFFSET_30, ARGUMENT])
        .bool()
    {
        let sounds = e.mem.u32(base + FIELD_128);
        if sounds != 0 {
            e.call(0x005f_7bf0, &args![Ptr::<()>::new(sounds), 1u32]);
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
    if e.call(0x0046_1580, &args![base + FLAGS_OBJECT_OFFSET_30, ARGUMENT])
        .bool()
    {
        if sound != 0 {
            let sounds = e.mem.u32(base + FIELD_128);
            if sounds != 0 {
                e.call(0x005f_7bf0, &args![Ptr::<()>::new(sounds), 1u32]);
            }
            e.call(0x0047_dd50, &args![base + FIELD_30, ARGUMENT, 0u32, 1u32]);
            e.mem.set_u32(base + FIELD_128, sound);
        }
    } else {
        e.mem.set_u32(base + FIELD_128, sound);
    }
}

// Typed from 005fc3a0
pub fn tes_eyes_invoke_dynamic_cast(e: &mut Engine, this: Ptr, source: u32) {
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
    e.call(0x0048_51b0, &args![this, source]);
    let flag = e.call(0x005f_c4d0, &args![Ptr::<()>::new(other)]).bool();
    e.call(0x005f_c4f0, &args![this, u8::from(flag)]);
    let flag = e.call(0x005f_c530, &args![Ptr::<()>::new(other)]).bool();
    e.call(0x005f_c550, &args![this, u8::from(flag)]);
    let flag = e.call(0x005f_c590, &args![Ptr::<()>::new(other)]).bool();
    e.call(0x005f_c5b0, &args![this, u8::from(flag)]);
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
        e.call(0x0067_3400, &args![next, previous]);
    }
    let children = e.mem.u32(this.addr() + FIELD_40);
    e.call(0x0048_6b80, &args![children, index]);
    let children = e.mem.u32(this.addr() + FIELD_40);
    e.call(0x0061_bdc0, &args![children]);
}

// Typed from 005ff5d0
pub fn invoke_offset(e: &mut Engine, this: Ptr, form: u32) {
    const FIELD_40: u32 = 0x40;
    if (form != 0) && ((e.mem.u32(this.addr() + FIELD_40)) != 0) {
        let index = e.call(0x005f_f520, &args![this, form]).u32();
        e.call(0x005f_f560, &args![this, index]);
    }
}

// Typed from 005ffaf0
pub fn tes_idle_manager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x25;
    const MANAGER_LOADED_IDLE_ARRAY: u32 = 0x18;
    const MANAGER_INITIALIZED: u32 = 0x14;
    e.call(0x0060_0ad0, &args![this, ARGUMENT, 1u8]);
    e.call(
        0x0060_0d10,
        &args![
            Ptr::<()>::new(this.addr() + MANAGER_LOADED_IDLE_ARRAY),
            0u32,
            1u32
        ],
    );
    e.mem.set_u8(this.addr() + MANAGER_INITIALIZED, 0);
    this
}

// Typed from 005ffb60
pub fn tes_idle_manager_destruct(e: &mut Engine, this: Ptr) {
    const MANAGER_LOADED_IDLE_ARRAY: u32 = 0x18;
    e.call(0x005f_fd20, &args![this]);
    e.call(
        0x005f_fbd0,
        &args![Ptr::<()>::new(this.addr() + MANAGER_LOADED_IDLE_ARRAY)],
    );
    e.call(0x0060_0b00, &args![this]);
}

// Typed from 00600b00
pub fn tesidlemanager_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0104_a040;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0060_0d70, &args![this]);
}

// Typed from 00600e50
pub fn ni_t_map_base_destruct(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_VTABLE: u32 = 0x0104_a090;
    e.mem.set_u32(this.addr(), NI_T_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0060_0eb0, &args![this]);
}

// Typed from 00600fd0
pub fn ni_t_string_template_map_copy_construct(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    copy: u8,
) -> Ptr {
    const STRING_MAP_VTABLE: u32 = 0x0104_a0d0;
    e.call(0x0060_10a0, &args![this, size, copy]);
    e.mem.set_u32(this.addr(), STRING_MAP_VTABLE);
    this
}

// Typed from 006010a0
pub fn ni_t_map_copy_construct(e: &mut Engine, this: Ptr, size: u32, copy: u8) -> Ptr {
    const STRING_TEMPLATE_MAP_VTABLE: u32 = 0x0104_a070;
    const MAP_COPY_KEYS: u32 = 0x10;
    e.call(0x0060_10d0, &args![this, size]);
    e.mem.set_u32(this.addr(), STRING_TEMPLATE_MAP_VTABLE);
    e.mem.set_u8(this.addr() + MAP_COPY_KEYS, copy);
    this
}

// Typed from 006010d0
pub fn ni_t_map_base_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const MAP_VTABLE: u32 = 0x0104_a090;
    e.call(0x0060_1100, &args![this, size]);
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 006041d0
pub fn tesnpc_get_race_height(e: &mut Engine, this: Ptr) -> f32 {
    let race = e.call(0x004a_c110, &args![this]).u32();
    if race != 0 {
        let sex = e.call(0x005f_0cc0, &args![this]).i32();
        e.call(0x0060_4210, &args![Ptr::<()>::new(race), sex]).f32()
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
    e.call(0x0060_b3f0, &args![this, rows.wrapping_mul(columns)]);
}

// Typed from 0060b3f0
pub fn tesnpc_invoke(e: &mut Engine, this: Ptr, count: u32) {
    e.call(0x0060_b410, &args![this, count, 0.0]);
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
    e.call(
        0x0060_bc10,
        &args![destination, count, value.addr(), this.addr() + FIELD_8],
    );
    destination.wrapping_add(count.wrapping_mul(STRIDE))
}

// Typed from 0060b8e0
pub fn tesnpc_query(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    e.call(0x0060_b900, &args![this, count]);
    this
}

// Typed from 0060b9e0
pub fn ni_t_array_construct_2(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const VTABLE_NI_T_PRIMITIVE_ARRAY: u32 = 0x0104_aae8;
    e.call(
        0x0060_bd20,
        &args![
            this,
            u16::from_le_bytes([max_size.to_le_bytes()[0], max_size.to_le_bytes()[1]]),
            u16::from_le_bytes([grow_by.to_le_bytes()[0], grow_by.to_le_bytes()[1]])
        ],
    );
    e.mem.set_u32(this.addr(), VTABLE_NI_T_PRIMITIVE_ARRAY);
    this
}

// Typed from 0060ba10
pub fn tesnpc_query_m_us_size(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const M_US_SIZE: u32 = 0xa;
    let index = u32::from(e.mem.u16(this.byte_add(M_US_SIZE).addr()));
    e.call(0x0060_bd90, &args![this, index, value]).u32()
}

// Typed from 0060ba40
pub fn bs_simple_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_BS_SCRAP_ARRAY: u32 = 0x0104_aaf0;
    const FIELD_10: u32 = 0x10;
    e.call(0x0060_bdd0, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_BS_SCRAP_ARRAY);
    let manager = e.call(0x0040_1020, &args![]).u32();
    let heap = e.call(0x00aa_42e0, &args![manager]).u32();
    e.mem.set_u32(this.addr() + FIELD_10, heap);
    e.call(0x006b_3eb0, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0060bae0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_BS_SCRAP_ARRAY: u32 = 0x0104_aaf0;
    e.mem.set_u32(this.addr(), VTABLE_BS_SCRAP_ARRAY);
    e.call(0x0084_54f0, &args![this, 1u32]);
    e.call(0x0060_bac0, &args![this]);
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
    e.call(
        0x0060_be00,
        &args![first, last, destination, this.addr() + FIELD_8],
    )
    .u32()
}

// Typed from 00616a60
pub fn query_in_order_7(e: &mut Engine, this: Ptr, which: i32) -> f32 {
    if which == 1 {
        e.call(0x0061_6a20, &args![this]).f32()
    } else {
        e.call(0x0061_6a40, &args![this]).f32()
    }
}

// Typed from 00616ce0
pub fn get_response_list_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const P_SPEAKER_IDLE: u32 = 0x20;
    const P_LISTENER_IDLE: u32 = 0x24;
    const P_NEXT: u32 = 0x28;
    e.call(0x0061_6d70, &args![this]);
    let text = this.addr() + FIELD_18;
    e.call(0x0040_37b0, &args![text]);
    e.call(0x0040_37f0, &args![text, 0u32, 0u32]);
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
    let kind = e.call(0x0040_1170, &args![form]).i32();
    if (kind == LIMIT) || ((kind > LIMIT_2) && (kind <= LIMIT_3)) {
        let form = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, speaker)
        ));
        return e
            .call(0x0061_6fa0, &args![this, form, quest, topic, info, result])
            .bool();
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
    e.call(0x0040_1460, &args![this, data, RESPONSE_DATA_SIZE]);
    let text = e.call(0x0061_6de0, &args![source]).u32();
    e.call(0x0040_37f0, &args![this.addr() + FIELD_18, text, 0u32]);
    let speaker = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, source)
    );
    e.call(0x0050_f9c0, &args![this, speaker]);
    let listener = e.call(0x0059_bb30, &args![source]).u32();
    e.call(0x0070_37c0, &args![this, listener]);
}

// Typed from 00617530
pub fn tes_response_load(e: &mut Engine, this: Ptr, file: Ptr) {
    const CHUNK_TRDT: u32 = 0x5444_5254;
    const RESPONSE_DATA_SIZE: u32 = 0x18;
    if file.is_null() {
        return;
    }
    if e.call(0x0047_26b0, &args![file]).u32() != CHUNK_TRDT {
        return;
    }
    e.call(0x0047_2890, &args![file, this, RESPONSE_DATA_SIZE]);
    if e.call(0x0040_1680, &args![file]).u8() != 0 {
        e.call(0x0061_6c70, &args![this]);
    }
}

// Typed from 006188c0
pub fn destruct_9(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    e.call(0x0061_bf50, &args![this.addr() + FIELD_1C]);
    e.call(0x0061_8920, &args![this.byte_add(FIELD_4)]);
}

// Typed from 00618920
pub fn invoke_2(e: &mut Engine, this: Ptr) {
    e.call(0x0061_8940, &args![this]);
}

// Typed from 00619740
pub fn testopic_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    e.call(0x0061_97c0, &args![this.byte_add(FIELD_4)]);
    e.call(0x0061_bf20, &args![this.byte_add(FIELD_1C)]);
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + FIELD_2C, 0);
    e.mem.set_u8(base + FIELD_30, 0);
    this
}

// Typed from 006197c0
pub fn testopic_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0104_d338;
    e.call(0x0061_bef0, &args![this, 0u32, 1u32]);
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
    e.call(
        0x0061_a790,
        &args![this, said, speaker, target, 0u8, 0u32, 0u32],
    )
    .u32()
}

// Typed from 0061cc60
pub fn testopicinfo_update(e: &mut Engine, this: Ptr, response: u32) {
    let first = e.mem.u32(this.addr());
    if first == 0 {
        e.mem.set_u32(this.addr(), response);
    } else {
        e.call(0x0061_cc90, &args![Ptr::<()>::new(first), response]);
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
    e.call(0x0040_3d30, &args![base + FIELD_23, 0u32, ARGUMENT]);
    e.mem.set_u32(base + INFO_FILE_OFFSET, 0);
    e.mem.set_u8(base + FIELD_22, 0);
    e.mem.set_u16(base + FIELD_20, u16::MAX);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u32(base + FIELD_38, 0);
    e.mem.set_u32(base + FIELD_48, 0);
    e.call(0x0061_cfd0, &args![this, EMPTY_STRING]);
    e.call(0x0040_9480, &args![this, 0u32]);
    e.call(0x0087_ce80, &args![this, 0u32]);
    e.call(0x0087_ce80, &args![this, 0u32]);
    e.call(0x008d_8040, &args![this, 1u32]);
}

// Typed from 0061d230
pub fn testopicinfo_invoke_shared_responses(e: &mut Engine, _this: Ptr) {
    const SHARED_RESPONSES: u32 = 0x011c_c07c;
    e.call(0x0061_cad0, &args![Ptr::<()>::new(SHARED_RESPONSES)]);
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
        e.call(0x0064_4490, &args![this, buffer, size]);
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
    let value = e
        .call(
            0x0064_7d10,
            &args![actor, second, third, 0u8, fourth, fifth, sixth],
        )
        .f32();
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
    let limited = e.call(0x004a_8f20, &args![value, ARGUMENT_2]).i32();
    e.call(
        0x0064_8c10,
        &args![limited, i32::from_ne_bytes(level.to_ne_bytes())],
    )
    .i32()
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
    let reference = e.call(0x0067_f2a0, &args![this, actor]).ptr::<()>();
    if reference.is_null() {
        return false;
    }
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let form_type = e.call(0x0040_1170, &args![form]).u32();
    if form_type != LIMIT {
        return false;
    }
    let object = e.call(0x0062_ddb0, &args![reference]).u32();
    if object == 0 {
        return true;
    }
    let value = e.call(0x0062_df20, &args![object, second, reference]).u8();
    e.mem.set_u8(result.addr(), value);
    true
}

// Typed from 0067f970
pub fn package_location_is_location_generic(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: i32 = 3;
    e.call(0x0067_8ca0, &args![this]).i32() > LIMIT
}

// Typed from 00854f00
pub fn ni_t_pointer_map_destruct(e: &mut Engine, this: Ptr) {
    const CHANGES_MAP_VTABLE: u32 = 0x0108_04a8;
    e.mem.set_u32(this.addr(), CHANGES_MAP_VTABLE);
    e.call(0x0085_4f60, &args![this]);
    e.call(0x0086_3640, &args![this]);
}

// Typed from 00855130
pub fn change_data_query(e: &mut Engine, this: Ptr, form: Ptr) -> Ptr {
    let key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    e.call(0x0085_5100, &args![this, key]).ptr::<()>()
}

// Typed from 008551f0
pub fn tessaveloadgame_test(e: &mut Engine, this: Ptr, form: Ptr, force: u8) -> bool {
    let key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    e.call(0x0085_5220, &args![this, key, force]).bool()
}

// Typed from 00856c70
pub fn tes_save_load_game_remove_changes(e: &mut Engine, this: Ptr, form: Ptr, force: u8) {
    if !e.call(0x0040_77c0, &args![form]).bool() {
        let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
        e.call(0x0085_51f0, &args![changes, form, force]);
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
    e.call(0x0085_72f0, &args![Ptr::<()>::new(this.addr() + FIELD_10)]);
    this
}

// Typed from 008579b0
pub fn tessaveloadgame_invoke_memcpy(e: &mut Engine, this: Ptr, data: Ptr, size: u32) {
    const M_P_BUFFER: u32 = 0x14;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    e.call(0x0040_1460, &args![buffer, data, size]);
    e.call(0x0085_7bd0, &args![this, size]);
}

// Typed from 008579e0
pub fn tessaveloadgame_invoke_memcpy_2(e: &mut Engine, this: Ptr, data: Ptr, size: u32) {
    const M_P_BUFFER: u32 = 0x14;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    e.call(0x0040_1460, &args![data, buffer, size]);
    e.call(0x0085_7bd0, &args![this, size]);
}

// Typed from 008586a0
pub fn tes_save_load_game_write_file(e: &mut Engine, this: Ptr, file: Ptr, buffer: Ptr, size: u32) {
    e.call(0x0085_7b50, &args![this, file, buffer, size]);
}

// Typed from 008586d0
pub fn tessaveloadgame_query(e: &mut Engine, this: Ptr, file: Ptr, buffer: Ptr, size: u32) -> u32 {
    e.call(0x0085_7ba0, &args![this, file, buffer, size]).u32()
}

// Typed from 008598d0
pub fn tessaveloadgame_invoke_log_error(e: &mut Engine, this: Ptr, form_id: u32) {
    const MSG_CELL_REFERENCE_NO_FLAG: u32 = 0x0108_0864;
    let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
    let change_data = e.call(0x0085_5100, &args![changes, form_id]).ptr::<()>();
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
    e.call(0x0085_a290, &args![this, form_id]);
    let form = e
        .call(0x0067_0b90, &args![u32::from(form_type)])
        .ptr::<()>();
    e.vcall(form.addr(), SLOT, &args![form_id, 1u32]);
    form
}

// Typed from 0085a290
pub fn tessaveloadgame_invoke_lookup_form(e: &mut Engine, this: Ptr, form_id: u32) {
    let form = e.call(0x0048_39c0, &args![form_id]).u32();
    if form != 0 {
        e.call(0x0085_a2e0, &args![this, Ptr::<()>::new(form)]);
    } else {
        let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
        e.call(0x0085_5220, &args![changes, form_id, 1u8]);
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
    e.call(0x0085_efc0, &args![this, map, key, size]);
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
    e.call(0x0085_efc0, &args![this, map, key, size]);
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
    e.call(0x0085_efc0, &args![this, map, key, size]);
}

// Typed from 00862370
pub fn tessaveloadgame_query_m_i_next_save_number(e: &mut Engine, this: Ptr) -> u32 {
    const M_I_NEXT_SAVE_NUMBER: u32 = 0x8c;
    if e.mem.u32(this.byte_add(M_I_NEXT_SAVE_NUMBER).addr()) == 0 {
        e.call(0x0086_22a0, &args![this]);
    }
    e.mem.u32(this.byte_add(M_I_NEXT_SAVE_NUMBER).addr())
}

// Typed from 00863360
pub fn tessaveloadgame_destruct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const CHANGES_MAP_BASE_VTABLE: u32 = 0x0108_1e30;
    e.call(0x0086_35d0, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), CHANGES_MAP_BASE_VTABLE);
    this
}

// Typed from 00863390
pub fn tessaveloadgame_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const INTERIOR_MAP_BASE_VTABLE: u32 = 0x0108_1e50;
    e.call(0x0086_36d0, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), INTERIOR_MAP_BASE_VTABLE);
    this
}

// Typed from 008633c0
pub fn tessaveloadgame_construct_3(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const EXTERIOR_MAP_BASE_VTABLE: u32 = 0x0108_1e70;
    e.call(0x0086_37d0, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), EXTERIOR_MAP_BASE_VTABLE);
    this
}

// Typed from 008633f0
pub fn tessaveloadgame_construct_4(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NUMERIC_ID_MAP_BASE_VTABLE: u32 = 0x0108_1e90;
    e.call(0x0086_38f0, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), NUMERIC_ID_MAP_BASE_VTABLE);
    this
}

// Typed from 00863420
pub fn tessaveloadgame_construct_5(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const STATS_MAP_BASE_VTABLE: u32 = 0x0108_1eb0;
    e.call(0x0086_39f0, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), STATS_MAP_BASE_VTABLE);
    this
}

// Typed from 008635a0
pub fn tessaveloadgame_construct_6(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const STATS_LIST_MAP_VTABLE: u32 = 0x0108_1ef0;
    e.call(0x0086_4160, &args![this, first, second]);
    e.mem.set_u32(this.addr(), STATS_LIST_MAP_VTABLE);
    this
}

// Typed from 00863e00
pub fn tessaveloadgame_construct_7(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const FORM_ARRAY_DERIVED_VTABLE: u32 = 0x0108_1fa0;
    e.call(0x0086_41d0, &args![this, max_size, grow_by]);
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
        entry!(0x004b_5a20, globalfunc_query_dynamic_cast(Ptr) -> u32),
        entry!(0x004b_5a80, globalfunc_query_3(Ptr) -> u32),
        entry!(0x004b_5ad0, globalfunc_query_dynamic_cast_2(Ptr) -> u32),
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
        entry!(0x004f_de40, bgsprojectile_test_rt_dynamic_cast(Ptr, u32, u32, u8, u32, u32) -> bool),
        entry!(0x004f_ede0, bgs_talking_activator_is_radio_station(Ptr) -> bool),
        entry!(0x004f_ee20, bgstalkingactivator_test_activator_test_5113_d0(Ptr) -> bool),
        entry!(0x004f_ee60, bgstalkingactivator_test_form_type(Ptr) -> bool),
        entry!(0x004f_fba0, destruct_7(Ptr)),
        entry!(0x0050_0960, terminal_menu_item_construct(Ptr) -> Ptr),
        entry!(0x0050_1270, bgs_terminal_get_hack_mini_game_value(Ptr, u32) -> i32),
        entry!(0x0050_1830, terminal_menu_item_run_result_script(Ptr, u32)),
        entry!(0x0050_1a80, bgsterminal_invoke_extra_data(Ptr, u32, u32)),
        entry!(0x0050_1c30, test(Ptr, u32) -> bool),
        entry!(0x0050_1c60, test_2(Ptr, u32) -> bool),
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
        entry!(0x005f_c3a0, tes_eyes_invoke_dynamic_cast(Ptr, u32)),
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
