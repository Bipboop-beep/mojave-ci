//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00401400
pub fn bgs_dehydration_stage_invoke_dynamic_cast(e: &mut Engine, this: Ptr, source: Ptr) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_DEHYDRATION_STAGE: u32 = 0x0118_3004;
    const ARGUMENT: u32 = 8;
    let stage = e
        .call(
            0x00ec_43fb,
            &args![source, 0u32, TYPE_TES_FORM, TYPE_DEHYDRATION_STAGE, 0u32],
        )
        .u32();
    if stage == 0 {
        return;
    }
    e.call(0x0048_51b0, &args![this, stage]);
    let from = e.call(0x0050_0940, &args![stage]).u32();
    let to = e.call(0x0050_0940, &args![this]).u32();
    e.call(0x0040_1460, &args![to, from, ARGUMENT]);
}

// Typed from 00401480
pub fn bgs_dehydration_stage_test_dynamic_cast(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_DEHYDRATION_STAGE: u32 = 0x0118_3004;
    const ARGUMENT: u32 = 8;
    let stage = e
        .call(
            0x00ec_43fb,
            &args![other, 0u32, TYPE_TES_FORM, TYPE_DEHYDRATION_STAGE, 0u32],
        )
        .u32();
    if stage == 0 {
        return true;
    }
    if e.call(0x0048_5270, &args![this, stage]).u8() != 0 {
        return true;
    }
    let theirs = e.call(0x0050_0940, &args![stage]).u32();
    let mine = e.call(0x0050_0940, &args![this]).u32();
    e.call(0x00ec_4835, &args![mine, theirs, ARGUMENT]).u32() != 0
}

// Typed from 0040e980
pub fn initialize_offset(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    if other.addr() == 0 {
        return;
    }
    let owner = e.mem.u32(other.addr());
    e.mem.set_u32(this.addr(), owner);
    let word = e.mem.u32(other.addr() + FIELD_4);
    e.mem.set_u32(this.addr() + FIELD_4, word);
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(other.addr() + FIELD_8));
    e.mem.set_u32(this.addr() + FIELD_8, value);
}

// Typed from 0040ecd0
pub fn bs_extra_data_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0040_ecb0, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 00438c10
pub fn invoke_add_chunk_byte(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x4d41_4e46;
    const RECORD_2: u32 = 0x4c4c_5546;
    const FIELD_E: u32 = 0xe;
    const RECORD_3: u32 = 0x4d41_4e54;
    const FIELD_10: u32 = 0x10;
    const RECORD_4: u32 = 0x3149_4d57;
    let flags = e.mem.u8(this.addr() + FIELD_C);
    e.call(0x0048_58f0, &args![RECORD, u32::from(flags)]);
    let length = e.call(0x0048_cee0, &args![this]).u32();
    let text = e.call(0x0040_8da0, &args![this]).u32();
    e.call(0x0048_56f0, &args![RECORD_2, text, length.wrapping_add(1)]);
    let kind = e.mem.u16(this.addr() + FIELD_E);
    e.call(0x0048_5950, &args![RECORD_3, u32::from(kind)]);
    let form = e.mem.u32(this.addr() + FIELD_10);
    if form != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, form)
        );
        e.call(0x0048_5910, &args![RECORD_4, id]);
    }
}

// Typed from 00438f30
pub fn get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_E: u32 = 0xe;
    u32::from(e.mem.u16(this.addr() + FIELD_E))
}

// Typed from 0044fac0
pub fn object_get(e: &mut Engine, _this: Ptr, node: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, node)
    )
}

// Typed from 00460160
pub fn tesdatahandler_initialize_globals_flag(e: &mut Engine) {
    const FLAG: u32 = 0x011c_a830;
    e.mem.set_u32(FLAG, 0u32);
}

// Typed from 00460190
pub fn tesdatahandler_initialize_globals_flag_2(e: &mut Engine) {
    const FLAG: u32 = 0x011c_9520;
    e.mem.set_u32(FLAG, 0u32);
}

// Typed from 004601d0
pub fn tes_data_handler_load_form(e: &mut Engine, form: Ptr, file: Ptr) -> u8 {
    const SLOT: u32 = 0x20;
    const SLOT_2: u32 = 0xc8;
    let had_master_flag = e.call(0x0046_0250, &args![form]).bool();
    let loaded = e.vcall(form.addr(), SLOT, &args![file]).u8();
    if had_master_flag {
        e.call(0x0048_44f0, &args![form, 1u32]);
    } else {
        let is_master = e.call(0x0047_1c20, &args![file]).u8();
        e.call(0x0048_44f0, &args![form, u32::from(is_master)]);
    }
    if e.call(0x0047_1d60, &args![file]).bool() {
        e.vcall(form.addr(), SLOT_2, &args![1u32]);
    }
    loaded
}

// Typed from 00460270
pub fn tes_data_handler_save_form(e: &mut Engine, this: Ptr, form: Ptr, _is_master: u8) -> u8 {
    const P_ACTIVE_FILE: u32 = 0x20c;
    const SLOT: u32 = 0x34;
    const SLOT_2: u32 = 0x28;
    let active_file = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTIVE_FILE).addr()));
    if active_file.is_null() {
        return 0;
    }
    let file = e.call(0x0048_4e60, &args![form, -1]).ptr::<()>();
    let in_active_file =
        (file == active_file) && (!e.call(0x0047_1c20, &args![active_file]).bool());
    if (!in_active_file) && (!e.call(0x0046_0340, &args![form]).bool()) {
        return 0;
    }
    if e.call(0x0046_0250, &args![form]).bool() {
        return e.vcall(form.addr(), SLOT, &args![active_file]).u8();
    }
    if engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, form)
    ) {
        return 0;
    }
    e.vcall(form.addr(), SLOT_2, &args![active_file]).u8()
}

// Typed from 00461580
pub fn tesdatahandler_get_offset(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_4: u32 = 4;
    ((e.mem.u32(this.addr() + FIELD_4)) & mask) != 0
}

// Typed from 004616c0
pub fn tes_data_handler_get_sound_ov2(e: &mut Engine, _this: Ptr, name: Ptr) -> Ptr {
    const LIMIT: u32 = 0xd;
    let form = e.call(0x0048_3a00, &args![name]).u32();
    if (form != 0) && (e.call(0x0040_1170, &args![form]).u32() == LIMIT) {
        Ptr::<()>::new(form)
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 00461930
pub fn tesdatahandler_call_member_addon_node_get_index(e: &mut Engine, this: Ptr, node: Ptr) {
    const ARRAY_ADDON_NODES: u32 = 0x1ec;
    if node.is_null() {
        return;
    }
    let index = e.call(0x0068_a830, &args![node]).u32();
    e.call(0x009e_98d0, &args![this.byte_add(ARRAY_ADDON_NODES), index]);
}

// Typed from 00462e10
pub fn tesdatahandler_clear(e: &mut Engine, this: Ptr, mask: u8, set: bool) -> u8 {
    let flags = e.mem.u8(this.addr());
    let flags = if set { flags | mask } else { flags & (!mask) };
    e.mem.set_u8(this.addr(), flags);
    flags
}

// Typed from 00469760
pub fn tesdatahandler_test_form_by_id(e: &mut Engine, _this: Ptr, form_id: u32) -> bool {
    const OBJECT: u32 = 0x011d_df38;
    if e.call(0x0048_39c0, &args![form_id]).u32() != 0 {
        return true;
    }
    let object = e.mem.u32(OBJECT);
    e.call(0x0084_aad0, &args![object, form_id]).bool()
}

// Typed from 004697a0
pub fn tesdatahandler_initialize_i_next_id(e: &mut Engine, this: Ptr) {
    const I_NEXT_ID: u32 = 0x208;
    const MASK: u32 = 0x00ff_ffff;
    const LIMIT: u32 = 0x007f_ffff;
    const MASK_2: u32 = 0xff00_0000;
    const STEP: u32 = 0x800;
    let next = e.mem.u32(this.byte_add(I_NEXT_ID).addr()).wrapping_add(1);
    e.mem.set_u32(this.byte_add(I_NEXT_ID).addr(), next);
    let next = e.mem.u32(this.byte_add(I_NEXT_ID).addr());
    if (next & MASK) >= LIMIT {
        e.mem.set_u32(
            this.byte_add(I_NEXT_ID).addr(),
            (next & MASK_2).wrapping_add(STEP),
        );
    }
}

// Typed from 0046a010
pub fn tesdatahandler_clear_offset(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x0020_0000;
    const MASK_2: u32 = 0xffdf_ffff;
    let word = e.mem.u32(this.addr() + FIELD_8);
    let word = if flag != 0 {
        word | MASK
    } else {
        word & MASK_2
    };
    e.mem.set_u32(this.addr() + FIELD_8, word);
}

// Typed from 0046a330
pub fn tesdatahandler_invoke_warnings_file_name(e: &mut Engine, _this: Ptr, code: u32) {
    const LIMIT: u32 = 3;
    const HANDLER_UNRECOGNIZED_FORM_FORMAT: u32 = 0x0101_8c68;
    const HANDLER_ERROR_MESSAGE: u32 = 0x0101_8c4c;
    if code == LIMIT {
        let file_name = e.call(0x00c3_bb80, &args![]).u32();
        e.call(
            0x005b_5e40,
            &args![HANDLER_UNRECOGNIZED_FORM_FORMAT, file_name],
        );
    } else {
        e.call(0x005b_5e40, &args![HANDLER_ERROR_MESSAGE]);
    }
}

// Typed from 0046e8e0
pub fn tesdatahandler_invoke_texture_info(
    e: &mut Engine,
    _this: Ptr,
    texture: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    const TEXTURE_SINK_RTTI: u32 = 0x011f_444c;
    if texture != 0 {
        let info = e.call(0x0055_85e0, &args![texture]).u32();
        e.call(0x0065_3270, &args![TEXTURE_SINK_RTTI, info]);
    }
}

// Typed from 0046faf0
pub fn tes_data_handler_clear_barter_container(e: &mut Engine, this: Ptr) {
    const P_BARTER_CONTAINER: u32 = 0x628;
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(P_BARTER_CONTAINER).addr()));
    if !container.is_null() {
        e.call(0x004d_3660, &args![container]);
    }
}

// Typed from 0046fb20
pub fn tesdatahandler_invoke_inventory_changes_clear_all(e: &mut Engine, this: Ptr) {
    const P_RECIPE_CONTAINER: u32 = 0x62c;
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(P_RECIPE_CONTAINER).addr()));
    if !container.is_null() {
        e.call(0x004d_3660, &args![container]);
    }
}

// Typed from 0046fdd0
pub fn tesdatahandler_get_offset_2(e: &mut Engine, this: Ptr, value: u32) -> bool {
    const FIELD_38: u32 = 0x38;
    (e.mem.u32(this.addr() + FIELD_38)) == value
}

// Typed from 0046fe90
pub fn tesdatahandler_get(e: &mut Engine, this: Ptr, mask: u8) -> bool {
    (i32::from(e.mem.i8(this.addr())) & i32::from(i8::from_ne_bytes(mask.to_ne_bytes()))) != 0
}

// Typed from 00471110
pub fn tesfile_set_file_header_info(e: &mut Engine, this: Ptr, version: f32) {
    const FILE_HEADER_INFO: u32 = 0x3dc;
    e.mem.set_f32(
        this.byte_add(FILE_HEADER_INFO).addr(),
        engine_core::x87::x87_quiet(version),
    );
}

// Typed from 004720a0
pub fn tesfile_get_offset(e: &mut Engine, file: Ptr) -> u32 {
    const FIELD_38: u32 = 0x38;
    const FIELD_150: u32 = 0x150;
    let first = e.mem.u32(file.addr() + FIELD_38);
    if first != u32::MAX {
        first
    } else {
        e.mem.u32(file.addr() + FIELD_150)
    }
}

// Typed from 00472100
pub fn tesfile_address_of_m_currentform(e: &mut Engine, this: Ptr) -> bool {
    const M_CURRENTFORM: u32 = 0x240;
    const RECORD_TAG: u32 = 0x0118_7020;
    const FLAGS: u32 = 8;
    const RECORD_FLAG_COMPRESSED: u32 = 0x0004_0000;
    let form = this.byte_add(M_CURRENTFORM);
    let tag = e.mem.u32(RECORD_TAG);
    (e.mem.u32(form.addr()) != tag)
        && ((e.mem.u32(form.byte_add(FLAGS).addr()) & RECORD_FLAG_COMPRESSED) != 0)
}

// Typed from 004724c0
pub fn tesfile_query_form_header_size(e: &mut Engine, this: Ptr) -> u32 {
    const M_FILEOFFSET: u32 = 0x264;
    const M_FORMOFFSET: u32 = 0x268;
    let header_size = e.call(0x0047_1840, &args![this]).u32();
    e.mem
        .u32(this.byte_add(M_FILEOFFSET).addr())
        .wrapping_add(header_size)
        .wrapping_add(e.mem.u32(this.byte_add(M_FORMOFFSET).addr()))
}

// Typed from 004731c0
pub fn tesfile_set_m_flags(e: &mut Engine, this: Ptr, value: u32) {
    const M__FLAGS: u32 = 0x3e8;
    const MASK: u32 = 0x00ff_ffff;
    const SHIFT: u32 = 0x18;
    let flags = e.mem.u32(this.byte_add(M__FLAGS).addr()) & MASK;
    e.mem
        .set_u32(this.byte_add(M__FLAGS).addr(), flags | (value << SHIFT));
}

// Typed from 00473210
pub fn tesfile_initialize_file_header_info(e: &mut Engine, this: Ptr, index: u8) {
    const FILE_HEADER_INFO: u32 = 0x3dc;
    const I_NEXT_FORM_ID: u32 = 8;
    const SHIFT: u32 = 0x18;
    const MASK: u32 = 0x00ff_ffff;
    const C_COMPILE_INDEX: u32 = 0x40c;
    let header = this.byte_add(FILE_HEADER_INFO);
    let next = e.mem.u32(header.byte_add(I_NEXT_FORM_ID).addr());
    e.mem.set_u32(
        header.byte_add(I_NEXT_FORM_ID).addr(),
        ((u32::from(index)) << SHIFT) | (next & MASK),
    );
    e.mem.set_u8(this.byte_add(C_COMPILE_INDEX).addr(), index);
}

// Typed from 00473930
pub fn tesfile_query_decompress_current_form(e: &mut Engine, this: Ptr) -> u32 {
    const P_DECOMPRESSED_FORM_BUFFER: u32 = 0x420;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_DECOMPRESSED_FORM_BUFFER).addr()))).is_null() {
        e.call(0x0047_40a0, &args![this]);
    }
    (Ptr::<()>::new(e.mem.u32(this.byte_add(P_DECOMPRESSED_FORM_BUFFER).addr()))).addr()
}

// Typed from 00473960
pub fn tesfile_clear(e: &mut Engine, this: Ptr) {
    const P_DECOMPRESSED_FORM_BUFFER: u32 = 0x420;
    const I_DECOMPRESSED_FORM_BUFFER_SIZE: u32 = 0x424;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DECOMPRESSED_FORM_BUFFER).addr()));
    if !buffer.is_null() {
        e.call(0x0040_1030, &args![buffer]);
        e.mem.set_u32(
            this.byte_add(P_DECOMPRESSED_FORM_BUFFER).addr(),
            (Ptr::<()>::NULL).addr(),
        );
        e.mem
            .set_u32(this.byte_add(I_DECOMPRESSED_FORM_BUFFER_SIZE).addr(), 0);
    }
}

// Typed from 00473ce0
pub fn tesfile_set_default_buffer_size(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const DEFAULT_BUFFER_SIZE: u32 = 0x0118_6740;
    const M_UI_BUFFER_ALLOC_SIZE: u32 = 0x22c;
    let size = e.mem.u32(DEFAULT_BUFFER_SIZE);
    e.mem
        .set_u32(this.byte_add(M_UI_BUFFER_ALLOC_SIZE).addr(), size);
}

// Typed from 00474880
pub fn tesfile_construct(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const VTABLE_KEY_ARRAY_BASE: u32 = 0x0101_a3a4;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE_KEY_ARRAY_BASE);
    e.mem.set_u16(
        this.byte_add(M_US_MAX_SIZE).addr(),
        u16::from_le_bytes([max_size.to_le_bytes()[0], max_size.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        this.byte_add(M_US_GROW_BY).addr(),
        u16::from_le_bytes([grow_by.to_le_bytes()[0], grow_by.to_le_bytes()[1]]),
    );
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
    let max = e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr());
    if max == 0 {
        e.mem.set_u32(this.byte_add(M_P_BASE).addr(), 0);
    } else {
        let elements = e.call(0x0096_afc0, &args![u32::from(max)]).u32();
        e.mem.set_u32(this.byte_add(M_P_BASE).addr(), elements);
    }
    this
}

// Typed from 00475310
pub fn destruct(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x10;
    let owned = e.mem.u32(this.addr() + FIELD_14);
    if owned != 0 {
        e.vcall(owned, SLOT, &args![1u32]);
    }
}

// Typed from 00476c00
pub fn bgsdestructibleobjectform_initialize_globals(e: &mut Engine) -> Ptr {
    const RANDOM_GENERATOR_INITIALIZED: u32 = 0x011c_4b4c;
    const RANDOM_GENERATOR: u32 = 0x011c_4180;
    let guard = e.mem.u32(RANDOM_GENERATOR_INITIALIZED);
    if (guard & 1) == 0 {
        e.mem.set_u32(RANDOM_GENERATOR_INITIALIZED, guard | 1);
        e.call(0x00aa_5140, &args![RANDOM_GENERATOR]);
    }
    Ptr::<()>::new(RANDOM_GENERATOR)
}

// Typed from 004778a0
pub fn bgsdestructibleobjectform_invoke_queued_file_assign(e: &mut Engine, this: Ptr) {
    const P_DATA: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const I_REPLACEMENT_MODEL_REF_COUNT: u32 = 0xc;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()));
    if data.is_null() {
        return;
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, data.addr() + FIELD_10)
    )) == 0
    {
        return;
    }
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()));
    e.call(0x0040_19a0, &args![data.addr() + FIELD_C]);
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()));
    if e.mem
        .i32(data.byte_add(I_REPLACEMENT_MODEL_REF_COUNT).addr())
        <= 0
    {
        e.call(0x006f_74f0, &args![data.addr() + FIELD_10, 0u32]);
    }
}

// Typed from 00477ce0
pub fn bgs_destructible_object_form_set_self_damage(
    e: &mut Engine,
    reference: Ptr,
    damage_per_second: u32,
) {
    const DESTRUCTIBLE_OBJECTS: u32 = 0x011c_4104;
    if damage_per_second == 0 {
        e.call(0x0040_5430, &args![DESTRUCTIBLE_OBJECTS, reference]);
    } else {
        e.call(
            0x0084_4700,
            &args![DESTRUCTIBLE_OBJECTS, reference, damage_per_second],
        );
    }
}

// Typed from 00478570
pub fn bgsdestructibleobjectform_update_operator_new(e: &mut Engine, this: Ptr) {
    const P_REPLACEMENT_MODEL: u32 = 0x14;
    const ARGUMENT: u32 = 0x20;
    if !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_REPLACEMENT_MODEL).addr()))).is_null()) {
        return;
    }
    let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    let model = if block != 0 {
        e.call(0x0048_a3d0, &args![block]).u32()
    } else {
        0u32
    };
    e.mem.set_u32(
        this.byte_add(P_REPLACEMENT_MODEL).addr(),
        (Ptr::<()>::new(model)).addr(),
    );
}

// Typed from 004791f0
pub fn bgsdestructibleobjectform_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const RECORD: u32 = 0x0101_a91c;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u32(this.addr() + FIELD_4, size);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    let buckets = e.call(0x00aa_1070, &args![size << SHIFT]).u32();
    e.mem.set_u32(this.addr() + FIELD_8, buckets);
    let buckets = e.mem.u32(this.addr() + FIELD_8);
    let size = (e.mem.u32(this.addr() + FIELD_4)) << SHIFT;
    e.call(0x0040_3d30, &args![buckets, 0u32, size]);
    this
}

// Typed from 0047a240
pub fn bgs_message_icon_save(e: &mut Engine, this: Ptr, chunk: u32) {
    const FIELD_4: u32 = 4;
    let texture = this.addr() + FIELD_4;
    if e.call(0x0048_cee0, &args![texture]).u32() == 0 {
        return;
    }
    let size = e.call(0x0048_cee0, &args![texture]).u32().wrapping_add(1);
    let text = e.call(0x0040_8da0, &args![texture]).u32();
    e.call(0x0048_56f0, &args![chunk, text, size]);
}

// Typed from 0047aaf0
pub fn bgsopencloseform_initialize_offset(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD_681: u32 = 0x681;
    const FIVE: u32 = 0x0101_712c;
    const FIELD_684: u32 = 0x684;
    let at = this.addr();
    e.mem.set_u8(at + FIELD_681, value);
    let stored = if value != 0 {
        engine_core::x87::x87_quiet_bits(e.mem.u32(FIVE))
    } else {
        0.0f32.to_bits()
    };
    e.mem.set_u32(at + FIELD_684, stored);
}

// Typed from 0047b4d0
pub fn get_step(e: &mut Engine, this: Ptr, mask: u16) -> bool {
    const STEP: u32 = 0xc;
    (e.mem.u16(this.addr().wrapping_add(STEP)) & mask) != 0
}

// Typed from 0047b560
pub fn bgs_pickup_putdown_sounds_save(e: &mut Engine, this: Ptr) {
    const SIG_YNAM: u32 = 0x4d41_4e59;
    const SIG_ZNAM: u32 = 0x4d41_4e5a;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    )) != 0
    {
        let sound = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, this)
        );
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, sound)
        );
        e.call(0x0048_5910, &args![SIG_YNAM, id]);
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    )) != 0
    {
        let sound = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, this)
        );
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, sound)
        );
        e.call(0x0048_5910, &args![SIG_ZNAM, id]);
    }
}

// Typed from 0047b8a0
pub fn bgs_repair_item_list_save(e: &mut Engine, this: Ptr) {
    const P_LIST_FORM: u32 = 4;
    const SIG_REPL: u32 = 0x4c50_4552;
    let list = e.mem.u32(this.byte_add(P_LIST_FORM).addr());
    if list != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, list)
        );
        e.call(0x0048_5910, &args![SIG_REPL, id]);
    }
}

// Typed from 0047bd70
pub fn tes_enchantable_form_save(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x4d54_4945;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x544d_4145;
    let enchantment = e.mem.u32(this.addr() + FIELD_4);
    if enchantment != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, enchantment)
        );
        e.call(0x0048_5910, &args![RECORD, id]);
    }
    let amount = e.mem.u16(this.addr() + FIELD_8);
    if amount != 0 {
        e.call(0x0048_5950, &args![RECORD_2, u32::from(amount)]);
    }
}

// Typed from 0047bdd0
pub fn bgs_touch_spell_form_invoke_rt_dynamic_cast(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_BGS_TOUCH_SPELL_FORM: u32 = 0x0118_6a8c;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_BGS_TOUCH_SPELL_FORM,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return;
    }
    let value = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    e.call(0x006e_cd40, &args![this, value]);
    let short = e.call(0x004a_8ae0, &args![source]).u16();
    e.call(0x0048_3170, &args![this, u32::from(short)]);
}

// Typed from 0047be30
pub fn bgs_touch_spell_form_test_rt_dynamic_cast(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_BGS_TOUCH_SPELL_FORM: u32 = 0x0118_6a8c;
    let cast = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_BGS_TOUCH_SPELL_FORM,
                0u32
            ],
        )
        .u32();
    if cast == 0 {
        return true;
    }
    let mine = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    let theirs = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, cast)
    );
    if mine != theirs {
        return true;
    }
    let mine = e.call(0x004a_8ae0, &args![this]).u16();
    let theirs = e.call(0x004a_8ae0, &args![cast]).u16();
    mine != theirs
}

// Typed from 0047fd90
pub fn tes_animation_has_kf_files(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    !(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, this.byte_add(FIELD_4))
    ))
}

// Typed from 0047fe30
pub fn tes_attack_damage_form_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_ATTACK_DAMAGE_FORM: u32 = 0x0118_6c90;
    const SLOT: u32 = 0x10;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_ATTACK_DAMAGE_FORM,
                0u32
            ],
        )
        .u32();
    if source != 0 {
        let damage = e.vcall(source, SLOT, &args![]).u16();
        e.call(0x0047_ff50, &args![this, u32::from(damage)]);
    }
}

// Typed from 0047fe80
pub fn tes_attack_damage_form_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_ATTACK_DAMAGE_FORM: u32 = 0x0118_6c90;
    const SLOT: u32 = 0x10;
    let cast = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_ATTACK_DAMAGE_FORM,
                0u32
            ],
        )
        .u32();
    if cast == 0 {
        return true;
    }
    let mine = e.vcall(this.addr(), SLOT, &args![]).u16();
    let theirs = e.vcall(cast, SLOT, &args![]).u16();
    mine != theirs
}

// Typed from 0047fef0
pub fn tesattackdamageform_query_dynamic_cast(e: &mut Engine, form: Ptr) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_ATTACK_DAMAGE_FORM: u32 = 0x0118_6c90;
    const SLOT: u32 = 0x10;
    let part = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_ATTACK_DAMAGE_FORM, 0u32],
        )
        .u32();
    if part == 0 {
        0
    } else {
        e.vcall(part, SLOT, &args![]).u32()
    }
}

// Typed from 00480ad0
pub fn tesbipedmodelform_get_offset(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    ((e.mem.u32(this.addr() + FIELD_4)) & (e.mem.u32(other.addr() + FIELD_4))) != 0
}

// Typed from 00480d50
pub fn tesbipedmodelform_clear_offset(e: &mut Engine, this: Ptr, set: bool) {
    const FIELD_8: u32 = 8;
    const MASK: u8 = 0x10;
    const MASK_2: u8 = 0xef;
    let flags = e.mem.u8(this.addr() + FIELD_8);
    let flags = if set { flags | MASK } else { flags & MASK_2 };
    e.mem.set_u8(this.addr() + FIELD_8, flags);
}

// Typed from 00481760
pub fn tescontainer_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0048_7620, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 00481f10
pub fn tes_container_is_gold(e: &mut Engine, form: Ptr) -> bool {
    const LIMIT: u32 = 0xf;
    (!form.is_null())
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, form)
        )) == LIMIT)
}

// Typed from 00482720
pub fn tes_full_name_get_full_name(e: &mut Engine, form: Ptr) -> Ptr {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_FULL_NAME: u32 = 0x0118_3158;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let full_name = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_FULL_NAME, 0u32],
        )
        .u32();
    if full_name == 0 {
        Ptr::<()>::new(EMPTY_STRING)
    } else {
        e.call(0x0040_8da0, &args![full_name]).ptr::<()>()
    }
}

// Typed from 00482d50
pub fn tes_description_load_description_data(e: &mut Engine, first: Ptr, second: Ptr) {
    if first.is_null() || second.is_null() {
        return;
    }
    let value = e.call(0x0046_7bb0, &args![second]).u32();
    e.call(0x006e_cd40, &args![first, value]);
}

// Typed from 00482d80
pub fn tes_description_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const CAST_FROM: u32 = 0x0118_38f8;
    const SLOT: u32 = 0x10;
    const CHUNK_DESC: u32 = 0x4353_4544;
    const DESCRIPTION_TEXT: u32 = 0x011c_5498;
    const DESCRIPTION_OFFSET: u32 = 4;
    let source = e
        .call(
            0x00ec_43fb,
            &args![other, 0u32, TYPE_BASE_FORM_COMPONENT, CAST_FROM, 0u32],
        )
        .u32();
    if source == 0 {
        return;
    }
    let text = e.vcall(source, SLOT, &args![0u32, CHUNK_DESC]).u32();
    e.call(0x0040_37f0, &args![DESCRIPTION_TEXT, text, 0u32]);
    let offset = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    e.mem
        .set_u32(this.addr().wrapping_add(DESCRIPTION_OFFSET), offset);
}

// Typed from 00483100
pub fn tes_enchantable_form_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_ENCHANTABLE_FORM: u32 = 0x0118_39b4;
    const SLOT: u32 = 0x10;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_ENCHANTABLE_FORM,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return;
    }
    let enchantment = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    e.call(0x006e_cd40, &args![this, enchantment]);
    let amount = e.call(0x004a_8ae0, &args![source]).u16();
    e.call(0x0048_3170, &args![this, amount]);
    let value = e.vcall(source, SLOT, &args![]).u32();
    e.call(0x0041_fd00, &args![this, value]);
}

// Typed from 00483190
pub fn tes_enchantable_form_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_ENCHANTABLE_FORM: u32 = 0x0118_39b4;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_ENCHANTABLE_FORM,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return true;
    }
    let own = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    if own
        != (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, source)
        ))
    {
        return true;
    }
    let own = e.call(0x004a_8ae0, &args![this]).u16();
    own != e.call(0x004a_8ae0, &args![source]).u16()
}

// Typed from 00486fa0
pub fn construct_bucket_map(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const RECORD: u32 = 0x0101_cb18;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 2;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u32(this.addr() + FIELD_4, buckets);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    let bytes = buckets.wrapping_shl(STEP);
    let buffer = e.call(0x00aa_1070, &args![bytes]).u32();
    e.mem.set_u32(this.addr() + FIELD_8, buffer);
    let bytes = (e.mem.u32(this.addr() + FIELD_4)).wrapping_shl(STEP);
    e.call(0x0040_3d30, &args![buffer, 0u32, bytes]);
    this
}

// Typed from 00487010
pub fn tes_full_name_save(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x4c4c_5546;
    if e.call(0x0048_cee0, &args![this]).u32() == 0 {
        return;
    }
    let size = e.call(0x0048_cee0, &args![this]).u32().wrapping_add(1);
    let text = e.call(0x0040_8da0, &args![this]).u32();
    e.call(0x0048_56f0, &args![RECORD, text, size]);
}

// Typed from 00487240
pub fn tes_health_form_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_HEALTH_FORM: u32 = 0x0118_6c3c;
    const FIELD_4: u32 = 4;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_HEALTH_FORM,
                0u32
            ],
        )
        .u32();
    if source != 0 {
        let health = e.mem.u32(source + FIELD_4);
        e.call(0x006e_cd40, &args![this, health]);
    }
}

// Typed from 00487290
pub fn tes_health_form_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_HEALTH_FORM: u32 = 0x0118_6c3c;
    const FIELD_4: u32 = 4;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_HEALTH_FORM,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return true;
    }
    (e.mem.u32(this.addr() + FIELD_4)) != e.mem.u32(source + FIELD_4)
}

// Typed from 004873d0
pub fn tes_health_form_get_form_health(e: &mut Engine, form: Ptr) -> u32 {
    const SLOT: u32 = 0x10;
    let part = e.call(0x0048_72e0, &args![form]).u32();
    if part == 0 {
        0
    } else {
        e.vcall(part, SLOT, &args![]).u32()
    }
}

// Typed from 00489040
pub fn tes_model_initialize_data_component(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const C_FLAGS: u32 = 0x14;
    let name = this.addr() + FIELD_4;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, name)
    )) != 0
    {
        e.call(0x0040_37f0, &args![name, 0u32, 0u32]);
    }
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
}

// Typed from 00489240
pub fn tes_model_save_flags(e: &mut Engine, this: Ptr, chunk: u32) {
    let flags = e.call(0x0084_3150, &args![this]).u32().to_le_bytes()[0];
    if flags != 0 {
        e.call(0x0048_58f0, &args![chunk, u32::from(flags)]);
    }
}

// Typed from 0048af70
pub fn tesmodeltextureswap_get_bool(e: &mut Engine, this: Ptr) -> bool {
    const GLOBAL: u32 = 0x0109_b220;
    e.mem.u32(this.addr()) != e.mem.u32(GLOBAL)
}

// Typed from 0048af90
pub fn ni_fixed_string_equals_no_case(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let mine = e.mem.u32(this.addr());
    if mine == other {
        return true;
    }
    if (other == 0) || (e.mem.u32(this.addr()) == 0) {
        return false;
    }
    let mine = e.mem.u32(this.addr());
    e.call(0x00aa_1360, &args![mine, other]).u32() == 0
}

// Typed from 0048b3e0
pub fn tesmodeltextureswap_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const MAP_BASE_VTABLE: u32 = 0x0101_d274;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let map = this.addr();
    e.mem.set_u32(map, MAP_BASE_VTABLE);
    e.mem.set_u32(map + FIELD_4, size);
    e.mem.set_u32(map + FIELD_C, 0);
    if size != 0 {
        let bytes = e.mem.u32(map + FIELD_4) << SHIFT;
        let buckets = e.call(0x0040_1000, &args![bytes]).u32();
        e.mem.set_u32(map + FIELD_8, buckets);
        let bytes = e.mem.u32(map + FIELD_4) << SHIFT;
        let buckets = e.mem.u32(map + FIELD_8);
        e.call(0x00ec_61c0, &args![buckets, 0u32, bytes]);
    }
    this
}

// Typed from 0048b4c0
pub fn tesmodeltextureswap_destruct(e: &mut Engine, this: Ptr) {
    const MAP_BASE_VTABLE: u32 = 0x0101_d274;
    const FIELD_8: u32 = 8;
    let map = this.addr();
    e.mem.set_u32(map, MAP_BASE_VTABLE);
    if e.mem.u32(map + FIELD_8) != 0 {
        let buckets = e.mem.u32(map + FIELD_8);
        e.call(0x0040_1030, &args![buckets]);
    }
}

// Typed from 0048b670
pub fn tesproduceform_invoke_memcpy(e: &mut Engine, this: Ptr, source: u32) {
    const PRODUCE_CHANCE: u32 = 8;
    const ARGUMENT: u32 = 4;
    if source != 0 {
        e.call(
            0x0040_1460,
            &args![this.addr() + PRODUCE_CHANCE, source, ARGUMENT],
        );
    }
}

// Typed from 0048b870
pub fn tes_race_form_copy_component(e: &mut Engine, this: Ptr, source: Ptr) {
    const BASE_FORM_COMPONENT_TYPE: u32 = 0x0118_3040;
    const RACE_FORM_TYPE: u32 = 0x0118_6bc0;
    let race_form = e
        .call(
            0x00ec_43fb,
            &args![source, 0u32, BASE_FORM_COMPONENT_TYPE, RACE_FORM_TYPE, 0u32],
        )
        .u32();
    if race_form == 0 {
        return;
    }
    let race = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, race_form)
    );
    e.call(0x006e_cd40, &args![this, race]);
}

// Typed from 0048b8c0
pub fn tes_race_form_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const BASE_FORM_COMPONENT_TYPE: u32 = 0x0118_3040;
    const RACE_FORM_TYPE: u32 = 0x0118_6bc0;
    let race_form = e
        .call(
            0x00ec_43fb,
            &args![other, 0u32, BASE_FORM_COMPONENT_TYPE, RACE_FORM_TYPE, 0u32],
        )
        .u32();
    if race_form == 0 {
        return true;
    }
    let mine = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    let theirs = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, race_form)
    );
    mine != theirs
}

// Typed from 0048cce0
pub fn tesscriptableform_invoke_rt_dynamic_cast(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_SCRIPTABLE_FORM: u32 = 0x0118_3254;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_TES_SCRIPTABLE_FORM,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return;
    }
    let script = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    e.call(0x006e_cd40, &args![this, script]);
}

// Typed from 0048cd30
pub fn tesscriptableform_test_rt_dynamic_cast(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_SCRIPTABLE_FORM: u32 = 0x0118_3254;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_TES_SCRIPTABLE_FORM,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return true;
    }
    let mine = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    let theirs = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    mine != theirs
}

// Typed from 0048cf00
pub fn tes_sound_file_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_SOUND_FILE: u32 = 0x0118_6b50;
    const SLOT: u32 = 0x10;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_TES_SOUND_FILE,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return;
    }
    let text = e.call(0x0040_8da0, &args![source]).u32();
    e.vcall(this.addr(), SLOT, &args![text]);
}

// Typed from 0048cf50
pub fn tes_sound_file_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_SOUND_FILE: u32 = 0x0118_6b50;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_TES_SOUND_FILE,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return true;
    }
    if (e.call(0x0048_cee0, &args![this]).u32() == 0)
        && (e.call(0x0048_cee0, &args![source]).u32() == 0)
    {
        return false;
    }
    let own_length = e.call(0x0048_cee0, &args![this]).u32();
    if own_length != e.call(0x0048_cee0, &args![source]).u32() {
        return true;
    }
    let other_text = e.call(0x0040_8da0, &args![source]).u32();
    let own_text = e.call(0x0040_8da0, &args![this]).u32();
    e.call(0x0040_4dc0, &args![own_text, other_text]).u32() != 0
}

// Typed from 0048e370
pub fn tes_texture_save(e: &mut Engine, this: Ptr, chunk: u32) {
    if e.call(0x0048_cee0, &args![this]).u32() == 0 {
        return;
    }
    let size = e.call(0x0048_cee0, &args![this]).u32().wrapping_add(1);
    let text = e.call(0x0040_8da0, &args![this]).u32();
    e.call(0x0048_56f0, &args![chunk, text, size]);
}

// Typed from 0048e3b0
pub fn tes_texture_is_texture_chunk(_e: &mut Engine, chunk: u32) -> bool {
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    chunk == CHUNK_ICON
}

// Typed from 0048e4a0
pub fn testexture_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_TEXTURE: u32 = 0x0118_3218;
    const STEP: u32 = 4;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_TES_TEXTURE,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return;
    }
    let text = e.call(0x0040_8da0, &args![source]).u32();
    e.call(
        0x0040_37f0,
        &args![this.addr().wrapping_add(STEP), text, 0u32],
    );
}

// Typed from 0048e4f0
pub fn testexture_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_TEXTURE: u32 = 0x0118_3218;
    let source = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_BASE_FORM_COMPONENT,
                TYPE_TES_TEXTURE,
                0u32
            ],
        )
        .u32();
    if source == 0 {
        return true;
    }
    if (e.call(0x0048_cee0, &args![this]).u32() == 0)
        && (e.call(0x0048_cee0, &args![source]).u32() == 0)
    {
        return false;
    }
    let length = e.call(0x0048_cee0, &args![this]).u32();
    if length != e.call(0x0048_cee0, &args![source]).u32() {
        return true;
    }
    let theirs = e.call(0x0040_8da0, &args![source]).u32();
    let mine = e.call(0x0040_8da0, &args![this]).u32();
    e.call(0x0040_4dc0, &args![mine, theirs]).u32() != 0
}

// Typed from 0048e960
pub fn tesvalueform_update_rt_dynamic_cast(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_4: u32 = 4;
    const TYPE_TES_VALUE_FORM: u32 = 0x0118_6b6c;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    e.mem.set_u32(this.addr() + FIELD_4, value);
    let form = e
        .call(
            0x00ec_43fb,
            &args![this, 0u32, TYPE_TES_VALUE_FORM, TYPE_TES_FORM, 0u32],
        )
        .u32();
    if form != 0 {
        e.vcall(form, SLOT, &args![ARGUMENT]);
    }
}

// Typed from 0048e9e0
pub fn tes_value_form_save_game(e: &mut Engine, this: Ptr, flags: u32) {
    const MASK: u32 = 2;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 4;
    if (flags & MASK) != 0 {
        let slg = e.mem.u32(SAVE_LOAD_GAME);
        e.call(
            0x0085_79b0,
            &args![slg, this.addr().wrapping_add(STEP), ARGUMENT],
        );
    }
}

// Typed from 0048ea10
pub fn tes_value_form_load_game(e: &mut Engine, this: Ptr, flags: u32, _unused_2: u32) {
    const MASK: u32 = 2;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 4;
    if (flags & MASK) != 0 {
        let slg = e.mem.u32(SAVE_LOAD_GAME);
        e.call(
            0x0085_79e0,
            &args![slg, this.addr().wrapping_add(STEP), ARGUMENT],
        );
    }
}

// Typed from 004937c0
pub fn tes_anim_group_is_aim_action(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_10: u32 = 0x10;
    let group = u32::from(e.mem.u16(this.addr() + FIELD_10));
    e.call(0x005f_2630, &args![group]).u32()
}

// Typed from 004937e0
pub fn tes_anim_group_is_attack_action(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_10: u32 = 0x10;
    let group = u32::from(e.mem.u16(this.addr() + FIELD_10));
    e.call(0x005f_2540, &args![group]).bool()
}

// Typed from 00493830
pub fn get_offset_2(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_104: u32 = 0x104;
    !(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, this.addr() + FIELD_104)
    ))
}

// Typed from 0049c6d0
pub fn update_free_node(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let list = this.addr();
    let node = e.mem.u32(list);
    let next = e.mem.u32(node);
    e.mem.set_u32(list, next);
    if next != 0 {
        e.mem.set_u32(next + FIELD_4, 0);
    } else {
        e.mem.set_u32(list + FIELD_4, 0);
    }
    let value = e.mem.u32(node + FIELD_8);
    e.call(0x0055_9c90, &args![this, node]);
    let count = e.mem.u32(list + FIELD_8);
    e.mem.set_u32(list + FIELD_8, count.wrapping_sub(1));
    value
}

// Typed from 0049c740
pub fn update_free_node_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let list = this.addr();
    let node = e.mem.u32(list + FIELD_4);
    let previous = e.mem.u32(node + FIELD_4);
    e.mem.set_u32(list + FIELD_4, previous);
    if previous != 0 {
        e.mem.set_u32(previous, 0);
    } else {
        e.mem.set_u32(list, 0);
    }
    let value = e.mem.u32(node + FIELD_8);
    e.call(0x0055_9c90, &args![this, node]);
    let count = e.mem.u32(list + FIELD_8);
    e.mem.set_u32(list + FIELD_8, count.wrapping_sub(1));
    value
}

// Typed from 0049faf0
pub fn update_release_elements(e: &mut Engine, this: Ptr, free: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    let storage = e.mem.u32(base + FIELD_4);
    if storage == 0 {
        return;
    }
    let count = e.mem.u32(base + FIELD_8);
    e.call(0x0049_fc80, &args![this, storage, count]);
    if (free.to_le_bytes()[0]) != 0 {
        e.call(0x006a_8500, &args![this]);
        e.mem.set_u32(base + FIELD_4, 0);
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base + FIELD_8, 0);
}

// Typed from 004a46b0
pub fn get_stride(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const STRIDE: i32 = 0x60;
    let base = e.mem.u32(this.addr());
    u32::from_ne_bytes(
        index
            .wrapping_mul(STRIDE)
            .wrapping_add(i32::from_ne_bytes(base.to_ne_bytes()))
            .to_ne_bytes(),
    )
}

// Typed from 004a4960
pub fn initialize_offset_2(e: &mut Engine, this: Ptr, data: u32, size: u32, capacity: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const DONT_FREE_BUFFER: u32 = 0x8000_0000;
    let base = this.addr();
    e.mem.set_u32(base, data);
    e.mem.set_u32(base + FIELD_4, size);
    e.mem.set_u32(base + FIELD_8, capacity | DONT_FREE_BUFFER);
    this
}

// Typed from 004a49e0
pub fn update_list_free_node(e: &mut Engine, this: Ptr, node: u32) {
    const M_ELEMENT: u32 = 8;
    const FIELD_8: u32 = 8;
    e.mem
        .set_u32(((Ptr::<()>::new(node)).byte_add(M_ELEMENT)).addr(), 0);
    e.call(0x0045_cee0, &args![this.addr() + FIELD_8, node]);
}

// Typed from 004a4a40
pub fn setting_construct(e: &mut Engine, this: Ptr, name: u32, value: u32) -> Ptr {
    const RENDERER_SETTING_VTABLE: u32 = 0x0101_84fc;
    const SLOT: u32 = 4;
    e.call(0x0040_4920, &args![this, name, value]);
    e.mem.set_u32(this.addr(), RENDERER_SETTING_VTABLE);
    let collection = e.call(0x0045_d180, &args![]).u32();
    e.vcall(collection, SLOT, &args![this]);
    this
}

// Typed from 004a8b00
pub fn query_pointer_getter(e: &mut Engine, arg: Ptr) -> u32 {
    const SLOT: u32 = 0x38;
    let object = e.call(0x0068_38b0, &args![arg]).u32();
    if object == 0 {
        0
    } else {
        e.vcall(object, SLOT, &args![]).u32()
    }
}

// Typed from 004a8f20
pub fn object_get_2(_e: &mut Engine, first: i32, second: i32) -> i32 {
    first.min(second)
}

// Typed from 004b0e20
pub fn update_singleton(e: &mut Engine, create: u32) -> u32 {
    const SINGLETON: u32 = 0x011c_5f40;
    const ARGUMENT: u32 = 8;
    if (e.mem.u32(SINGLETON) == 0) && ((create.to_le_bytes()[0]) != 0) {
        let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
        let object = if block != 0 {
            e.call(0x004b_0880, &args![block]).u32()
        } else {
            0u32
        };
        e.mem.set_u32(SINGLETON, object);
    }
    e.mem.u32(SINGLETON)
}

// Typed from 004b0f70
pub fn invoke_handle_test(e: &mut Engine, this: Ptr, handle: u32) {
    if !e.call(0x0082_2510, &args![handle, 0u32]).bool() {
        e.call(0x006e_5cc0, &args![this, handle]);
    }
}

// Typed from 004b1030
pub fn get_mask(e: &mut Engine, this: Ptr) -> u32 {
    const MASK: u32 = 0xffff_0000;
    (this.addr() & MASK) | u32::from(e.mem.u16(this.addr()))
}

// Typed from 004b1050
pub fn get_mask_2(e: &mut Engine, this: Ptr) -> u32 {
    const MASK: u32 = 0xffff_0000;
    const STEP: u32 = 2;
    (this.addr() & MASK) | u32::from(e.mem.u16(this.addr().wrapping_add(STEP)))
}

// Typed from 004b51a0
pub fn bhk_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    e.call(0x00c8_7970, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x00aa_1460, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 004b51e0
pub fn bhk_unary_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    e.call(0x00c8_6720, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x00aa_1460, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 004b5400
pub fn globalfunc_query_body_of_object(e: &mut Engine, this: Ptr) -> f32 {
    let body = e.call(0x004a_e750, &args![this]).u32();
    if body == 0 {
        0.0
    } else {
        e.call(0x004b_4ea0, &args![body]).f32()
    }
}

// Typed from 004b59a0
pub fn globalfunc_get_step(e: &mut Engine, this: Ptr) -> i32 {
    const STEP: u32 = 4;
    i32::from(e.mem.i8(this.addr().wrapping_add(STEP)))
}

// Typed from 004b59d0
pub fn globalfunc_get_step_2(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x10;
    let offset = i32::from(e.mem.i8(this.addr().wrapping_add(STEP)));
    this.addr()
        .wrapping_add(u32::from_ne_bytes(offset.to_ne_bytes()))
}

// Typed from 004b5aa0
pub fn globalfunc_get(e: &mut Engine, object: Ptr) -> u32 {
    if object.is_null() {
        0
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, object)
        )
    }
}

// Typed from 004b5b00
pub fn globalfunc_get_step_3(e: &mut Engine, this: Ptr, index: u16) -> u32 {
    const STEP: u32 = 0x34;
    const STRIDE: u32 = 0x30;
    let base = e.mem.u32(this.addr().wrapping_add(STEP));
    ((u32::from(index)).wrapping_mul(STRIDE)).wrapping_add(base)
}

// Typed from 004b5fa0
pub fn globalfunc_test_extra_data_test(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x20;
    e.call(0x0044_8a60, &args![this, ARGUMENT]).u32() != 0
}

// Typed from 004b70d0
pub fn globalfunc_get_step_4(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x3c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(STEP))
    )
}

// Typed from 004bc3f0
pub fn read_global_global_pointer_slot(e: &mut Engine) -> u32 {
    const GLOBAL_POINTER_SLOT: u32 = 0x011c_73b4;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, GLOBAL_POINTER_SLOT)
    )
}

// Typed from 004bc400
pub fn query_setting_value_byte(e: &mut Engine) -> u8 {
    const SETTING_BOOL: u32 = 0x011c_75a4;
    let value = e.call(0x0040_8d60, &args![SETTING_BOOL]).ptr::<()>();
    e.mem.u8(value.addr())
}

// Typed from 004bc420
pub fn initialize_value_pair_first(e: &mut Engine, first: f32, second: f32) {
    const TABLE_PAIR_FIRST: u32 = 0x011f_d874;
    const TABLE_PAIR_SECOND: u32 = 0x011f_d878;
    e.mem.set_f32(TABLE_PAIR_FIRST, first);
    e.mem.set_f32(TABLE_PAIR_SECOND, second);
}

// Typed from 004be330
pub fn tes_enchantable_form_get_form_enchanting(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_ENCHANTABLE_FORM: u32 = 0x0118_39b4;
    let enchantable = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_ENCHANTABLE_FORM, 0u32],
        )
        .u32();
    if enchantable == 0 {
        return 0;
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, enchantable)
    )
}

// Typed from 004bf0e0
pub fn inventorychanges_initialize_fcontainerweight(e: &mut Engine, this: Ptr) {
    const FCONTAINERWEIGHT: u32 = 8;
    const FPREVIOUS_CONTAINER_WEIGHT: u32 = 0xc;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const P_REF: u32 = 4;
    const SLOT: u32 = 0x100;
    const SLOT_2: u32 = 0x30c;
    let weight = e.mem.f32(this.byte_add(FCONTAINERWEIGHT).addr());
    e.mem
        .set_f32(this.byte_add(FPREVIOUS_CONTAINER_WEIGHT).addr(), weight);
    let none = e.mem.f32(MINUS_ONE_FLOAT);
    e.mem.set_f32(this.byte_add(FCONTAINERWEIGHT).addr(), none);
    let owner = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()))).addr();
    if (owner != 0) && e.vcall(owner, SLOT, &args![]).bool() {
        let owner = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()))).addr();
        let none = e.mem.f32(MINUS_ONE_FLOAT);
        e.vcall(owner, SLOT_2, &args![none]);
    }
}

// Typed from 004c1c40
pub fn inventorychanges_destruct(e: &mut Engine) {
    const TEMP_REF_GLOBAL: u32 = 0x011c_6444;
    const SLOT: u32 = 0x10;
    let temp_ref = e.mem.u32(TEMP_REF_GLOBAL);
    if temp_ref != 0 {
        e.vcall(temp_ref, SLOT, &args![1u32]);
    }
    e.mem.set_u32(TEMP_REF_GLOBAL, 0);
}

// Typed from 004ce300
pub fn tes_scriptable_form_set_form_script(e: &mut Engine, form: u32, script: u32) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_SCRIPTABLE_FORM: u32 = 0x0118_3254;
    let scriptable = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_SCRIPTABLE_FORM, 0u32],
        )
        .u32();
    if scriptable != 0 {
        e.call(0x006e_cd40, &args![scriptable, script]);
    }
}

// Typed from 004d5b60
pub fn misc_stat_construct(
    e: &mut Engine,
    this: Ptr,
    display_name: u32,
    index: u32,
    ival: i32,
) -> Ptr {
    const I_VAL: u32 = 4;
    const ARGUMENT: u32 = 0xd;
    const SETTING_NAME_FORMAT: u32 = 0x0102_0d58;
    const ARGUMENT_2: u32 = 0xc;
    e.mem.set_i32(this.byte_add(I_VAL).addr(), ival);
    let name = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    e.call(
        0x0040_6d00,
        &args![name, ARGUMENT, SETTING_NAME_FORMAT, index],
    );
    let block = e.call(0x0040_1000, &args![ARGUMENT_2]).u32();
    let setting = if block == 0 {
        0u32
    } else {
        e.call(0x0040_c150, &args![block, name, display_name]).u32()
    };
    e.mem.set_u32(this.addr(), setting);
    this
}

// Typed from 004d5c20
pub fn miscstats_destruct(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0;
    let setting = e.mem.u32(this.addr());
    if setting != 0 {
        e.vcall(setting, SLOT, &args![1u32]);
    }
}

// Typed from 004d7d50
pub fn get_offset_3(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C8: u32 = 0xc8;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + FIELD_C8)
    )
}

// Typed from 004d8530
pub fn query_slot(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0xd0;
    let inner = e.vcall(this.addr(), SLOT, &args![]).u32();
    e.call(0x004b_5a80, &args![inner]).u32()
}

// Typed from 004d8610
pub fn query_offset(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    let slot = e
        .call(0x0062_e150, &args![this.addr() + FIELD_18, index])
        .u32();
    e.mem.u32(slot)
}

// Typed from 004d8670
pub fn get_offset_4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this.addr() + FIELD_10)
    )
}

// Typed from 004d9000
pub fn construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const RECORD: u32 = 0x0102_1004;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_4, size);
    e.mem.set_u32(base + FIELD_C, 0);
    let bytes = e.mem.u32(base + FIELD_4) << SHIFT;
    let block = e.call(0x00aa_1070, &args![bytes]).u32();
    e.mem.set_u32(base + FIELD_8, block);
    let bytes = e.mem.u32(base + FIELD_4) << SHIFT;
    let block = e.mem.u32(base + FIELD_8);
    e.call(0x0040_3d30, &args![block, 0u32, bytes]);
    this
}

// Typed from 004d9210
pub fn construct_2(e: &mut Engine, this: Ptr, capacity: u16, growth: u16) -> Ptr {
    const RECORD: u32 = 0x0102_102c;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FIELD_A: u32 = 0xa;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u16(base + FIELD_8, capacity);
    e.mem.set_u16(base + FIELD_E, growth);
    e.mem.set_u16(base + FIELD_A, 0);
    e.mem.set_u16(base + FIELD_C, 0);
    let capacity = e.mem.u16(base + FIELD_8);
    if capacity == 0 {
        e.mem.set_u32(base + FIELD_4, 0);
    } else {
        let block = e.call(0x0096_afc0, &args![u32::from(capacity)]).u32();
        e.mem.set_u32(base + FIELD_4, block);
    }
    this
}

// Typed from 004de550
pub fn ini_pref_setting_collection_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0045_d240, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 004de580
pub fn bs_custom_splatter_extra_data_initialize_globals(e: &mut Engine) {
    const ARGUMENT: u32 = 4;
    const SPLATTER_TAG_TEXT: u32 = 0x0102_2898;
    const SPLATTER_TAG: u32 = 0x011c_77e4;
    let block = e.call(0x0040_1000, &args![ARGUMENT]).ptr::<()>();
    let tag = if block.is_null() {
        0u32
    } else {
        e.call(0x0043_8170, &args![block, SPLATTER_TAG_TEXT]).u32()
    };
    e.mem.set_u32(SPLATTER_TAG, tag);
}

// Typed from 004e0870
pub fn initialize_globals(e: &mut Engine) {
    const SPLATTER_ENABLED: u32 = 0x011c_7834;
    const SPLATTER_OBJECT: u32 = 0x011c_786c;
    const SPLATTER_WORD: u32 = 0x011c_7828;
    if e.mem.u8(SPLATTER_ENABLED) == 0 {
        return;
    }
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SPLATTER_OBJECT)
    );
    e.call(0x004d_ef90, &args![object]);
    e.mem.set_u32(SPLATTER_WORD, 0);
}

// Typed from 004e1610
pub fn initialize_globals_2(e: &mut Engine) {
    const PENDING_COUNT: u32 = 0x011c_7870;
    const LIMIT: u32 = 0x14;
    const VALUE: u32 = 0x14;
    if e.mem.u32(PENDING_COUNT) != 0 {
        if e.mem.u32(PENDING_COUNT) > LIMIT {
            e.mem.set_u32(PENDING_COUNT, VALUE);
        }
        let count = e.mem.u32(PENDING_COUNT);
        e.call(0x0040_fca0, &args![count]);
        e.mem.set_u32(PENDING_COUNT, 0u32);
    }
}

// Typed from 004e2160
pub fn query_setting_value(e: &mut Engine) -> u8 {
    const WATER_SETTING_B20: u32 = 0x011c_7b20;
    let value = e.call(0x0040_8d60, &args![WATER_SETTING_B20]).u32();
    e.mem.u8(value)
}

// Typed from 004e2190
pub fn get_offset_5(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_88: u32 = 0x88;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_88)
    ))
}

// Typed from 004ede90
pub fn get_m_pk_prev(e: &mut Engine, this: Ptr, position: u32, node: u32) -> u32 {
    const M_PK_PREV: u32 = 4;
    const M_UI_COUNT: u32 = 8;
    let position = Ptr::<()>::new(position);
    let item = Ptr::<()>::new(node);
    e.mem.set_u32(item.addr(), position.addr());
    let previous = e.mem.u32(position.byte_add(M_PK_PREV).addr());
    e.mem.set_u32(item.byte_add(M_PK_PREV).addr(), previous);
    if previous == 0 {
        e.mem.set_u32(this.addr(), node);
    } else {
        e.mem.set_u32((Ptr::<()>::new(previous)).addr(), node);
    }
    e.mem.set_u32(position.byte_add(M_PK_PREV).addr(), node);
    let count = e.mem.u32(this.byte_add(M_UI_COUNT).addr());
    e.mem
        .set_u32(this.byte_add(M_UI_COUNT).addr(), count.wrapping_add(1));
    node
}

// Typed from 004edf00
pub fn update_m_pk_tail(e: &mut Engine, this: Ptr) -> u32 {
    const M_PK_TAIL: u32 = 4;
    const M_PK_PREV: u32 = 4;
    const M_ELEMENT: u32 = 8;
    const M_UI_COUNT: u32 = 8;
    let node = e.mem.u32(this.byte_add(M_PK_TAIL).addr());
    let previous = e
        .mem
        .u32(((Ptr::<()>::new(node)).byte_add(M_PK_PREV)).addr());
    e.mem.set_u32(this.byte_add(M_PK_TAIL).addr(), previous);
    if previous == 0 {
        e.mem.set_u32(this.addr(), 0);
    } else {
        e.mem.set_u32((Ptr::<()>::new(previous)).addr(), 0);
    }
    let element = e
        .mem
        .u32(((Ptr::<()>::new(node)).byte_add(M_ELEMENT)).addr());
    e.call(0x004a_49e0, &args![this, node]);
    let count = e.mem.u32(this.byte_add(M_UI_COUNT).addr());
    e.mem
        .set_u32(this.byte_add(M_UI_COUNT).addr(), count.wrapping_sub(1));
    element
}

// Typed from 004f92e0
pub fn bgs_addon_node_sound_handle_extra_initialize_globals(e: &mut Engine) {
    const ARGUMENT: u32 = 4;
    const SOUND_HANDLE_EXTRA_TAG_TEXT: u32 = 0x0102_4468;
    const SOUND_HANDLE_EXTRA_TAG: u32 = 0x011c_8058;
    let block = e.call(0x0040_1000, &args![ARGUMENT]).ptr::<()>();
    let tag = if block.is_null() {
        0u32
    } else {
        e.call(0x0043_8170, &args![block, SOUND_HANDLE_EXTRA_TAG_TEXT])
            .u32()
    };
    e.mem.set_u32(SOUND_HANDLE_EXTRA_TAG, tag);
}

// Typed from 004f9360
pub fn bgs_addon_node_sound_handle_extra_destruct(e: &mut Engine) {
    const SOUND_HANDLE_EXTRA_TAG: u32 = 0x011c_8058;
    let tag = e.mem.u32(SOUND_HANDLE_EXTRA_TAG);
    if tag != 0 {
        e.call(0x004b_9900, &args![tag, 1u32]);
    }
    e.mem.set_u32(SOUND_HANDLE_EXTRA_TAG, 0);
}

// Typed from 004f9b80
pub fn update_record(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_9c78;
    const FIELD_AC: u32 = 0xac;
    const FIELD_B0: u32 = 0xb0;
    let base = this.addr();
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast == 0 {
        return;
    }
    e.call(0x0051_af50, &args![this, cast]);
    let word = e.call(0x004f_9bf0, &args![cast]).u32();
    e.mem.set_u32(base + FIELD_AC, word);
    let started = e.call(0x009e_e040, &args![cast]).u32();
    e.mem.set_u32(base + FIELD_B0, started);
}

// Typed from 004f9c10
pub fn test_record(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_9c78;
    const FIELD_AC: u32 = 0xac;
    const FIELD_B0: u32 = 0xb0;
    let base = this.addr();
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast == 0 {
        return true;
    }
    if e.call(0x0051_afb0, &args![this, cast]).bool() {
        return true;
    }
    if e.mem.u32(base + FIELD_AC) != e.call(0x004f_9bf0, &args![cast]).u32() {
        return true;
    }
    let started = e.call(0x009e_e040, &args![cast]).u32();
    e.mem.u32(base + FIELD_B0) != started
}

// Typed from 004fa610
pub fn test_string_length(e: &mut Engine, this: Ptr, entry: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 0x004f_a4b0;
    if ((entry.addr() == 0) || (e.mem.i8(entry.addr()) == 0))
        || ((e.mem.u32(entry.addr() + FIELD_4)) == 0)
    {
        return false;
    }
    let name = e.mem.u32(entry.addr() + FIELD_4);
    if e.call(0x0044_a670, &args![name]).u32() == 0 {
        return false;
    }
    e.call(0x007a_7eb0, &args![this.addr() + FIELD_1C, entry, ARGUMENT]);
    true
}

// Typed from 004fa670
pub fn update_free(e: &mut Engine, this: Ptr, name: u32) {
    const FIELD_4: u32 = 4;
    let old = e.mem.u32(this.addr() + FIELD_4);
    if old != 0 {
        e.call(0x0040_1030, &args![old]);
    }
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    if name != 0 {
        let size = e.call(0x0044_a670, &args![name]).u32().wrapping_add(1);
        let block = e.call(0x0040_1000, &args![size]).u32();
        e.mem.set_u32(this.addr() + FIELD_4, block);
        let destination = e.mem.u32(this.addr() + FIELD_4);
        e.call(0x0040_6d30, &args![destination, size, name]);
    }
}

// Typed from 004fa950
pub fn get_offset_6(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_1: u32 = 1;
    ((i32::from(i8::from_ne_bytes(
        (e.mem.u8(this.addr() + FIELD_1)).to_ne_bytes(),
    ))) & 1)
        != 0
}

// Typed from 004fbf20
pub fn bgs_movable_static_save(e: &mut Engine, this: Ptr) {
    const OBJECT_OFFSET: u32 = 0x14;
    const MODEL_OFFSET: u32 = 0x30;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const DESTRUCTIBLE_BACKWARD: u32 = 8;
    const DATA_OFFSET: u32 = 0x5c;
    const SOUND_OFFSET: u32 = 0x58;
    const CHUNK_SNAM: u32 = 0x4d41_4e53;
    let base = this.addr();
    e.call(0x0048_55a0, &args![this]);
    e.call(0x0048_7010, &args![base.wrapping_sub(OBJECT_OFFSET)]);
    e.call(
        0x0048_a520,
        &args![
            base.wrapping_add(MODEL_OFFSET),
            CHUNK_MODL,
            CHUNK_MODT,
            CHUNK_MODS
        ],
    );
    e.call(
        0x0047_7f20,
        &args![base.wrapping_sub(DESTRUCTIBLE_BACKWARD)],
    );
    let data = base.wrapping_add(DATA_OFFSET);
    if e.call(0x0040_1500, &args![]).u8() != 0 {
        e.call(0x0048_3710, &args![data]);
    }
    e.call(0x0048_5e20, &args![this, data, 1u32]);
    if e.call(0x0040_1500, &args![]).u8() != 0 {
        e.call(0x0048_3710, &args![data]);
    }
    let sound = e.mem.u32(base.wrapping_add(SOUND_OFFSET));
    if sound != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, sound)
        );
        e.call(0x0048_5910, &args![CHUNK_SNAM, id]);
    }
    e.call(0x0048_5680, &args![this]);
}

// Typed from 004fc130
pub fn movable_static_data_get(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.mem.u8(this.addr()) != e.mem.u8(other.addr())
}

// Typed from 004fc420
pub fn bgsplaceablewater_invoke_set_flag_bits(e: &mut Engine, this: Ptr, value: u8) {
    const RECORD: u32 = 0x8000_0000;
    let set = u32::from(value == 0);
    e.call(0x004f_c990, &args![this, RECORD, set]);
}

// Typed from 004fc860
pub fn tes_form_invoke_flags_address(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_9d70;
    const ARGUMENT: u32 = 8;
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast == 0 {
        return;
    }
    e.call(0x0048_51b0, &args![this, cast]);
    let source = e.call(0x0062_4700, &args![cast]).u32();
    let destination = e.call(0x0062_4700, &args![this]).u32();
    e.call(0x0040_1460, &args![destination, source, ARGUMENT]);
}

// Typed from 004fc8c0
pub fn tes_form_test_flags_address(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_9d70;
    const FIELD_48: u32 = 0x48;
    const ARGUMENT: u32 = 8;
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast == 0 {
        return true;
    }
    if e.call(0x0048_5270, &args![this, cast]).bool() {
        return true;
    }
    let theirs = e.call(0x0062_4700, &args![cast]).u32();
    (e.call(
        0x00ec_4835,
        &args![this.addr() + FIELD_48, theirs, ARGUMENT],
    )
    .u32())
        != 0
}

// Typed from 004fc940
pub fn query_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4C: u32 = 0x4c;
    let base = this.addr();
    if (e.mem.u32(base + FIELD_4C) != 0) && e.call(0x0040_13e0, &args![this]).bool() {
        let form = e.mem.u32(base + FIELD_4C);
        if e.call(0x004f_b070, &args![form]).u32() != 0 {
            let form = e.mem.u32(base + FIELD_4C);
            return e.call(0x004f_b070, &args![form]).u32();
        }
    }
    e.mem.u32(base + FIELD_4C)
}

// Typed from 004fc990
pub fn clear(e: &mut Engine, this: Ptr, mask: u32, value: u8) {
    if value != 0 {
        let flags = e.call(0x0062_4700, &args![this]).u32();
        let word = e.mem.u32(flags) | mask;
        e.mem.set_u32(flags, word);
    } else {
        let flags = e.call(0x0062_4700, &args![this]).u32();
        let word = (!mask) & e.mem.u32(flags);
        e.mem.set_u32(flags, word);
    }
}

// Typed from 004fd420
pub fn test(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    let flags = e.call(0x004e_a950, &args![this]).u32();
    (e.mem.u32(flags) & mask) != 0
}

// Typed from 004fe560
pub fn init_item_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    e.call(0x0048_aa80, &args![this.addr() + FIELD_30, this]);
    e.call(0x0048_4ab0, &args![this, true]);
}

// Typed from 004fe5a0
pub fn tes_form_copy_all_components(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_9ddc;
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast != 0 {
        e.call(0x0048_51b0, &args![this, cast]);
    }
}

// Typed from 004fe5e0
pub fn tes_form_test_record(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_9ddc;
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast == 0 {
        return true;
    }
    e.call(0x0048_5270, &args![this, cast]).bool()
}

// Typed from 004ffa60
pub fn initialize_offset_3(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(source.addr()));
    e.mem.set_u32(this.addr(), value);
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    this
}

// Typed from 005012c0
pub fn bgs_terminal_is_terminal_ref_in_use(e: &mut Engine, reference: u32) -> bool {
    if reference == 0 {
        return false;
    }
    let object = e.call(0x0056_9b80, &args![reference]).u32();
    if (object == 0) || (!e.call(0x0056_8680, &args![object]).bool()) {
        return false;
    }
    !e.call(0x0056_8260, &args![object, 1u32]).bool()
}

// Typed from 00501870
pub fn bgs_terminal_is_hacked(e: &mut Engine, reference: u32) -> bool {
    const MASK: u8 = 0x80;
    if reference == 0 {
        return false;
    }
    let extra = e.call(0x005d_43c0, &args![reference]).u32();
    let state = e.call(0x0041_bf50, &args![extra]).u8();
    (state & MASK) != 0
}

// Typed from 005018b0
pub fn bgs_terminal_set_hacked(e: &mut Engine, reference: u32, hacked: u32) {
    const MASK: u8 = 0x80;
    const MASK_2: u8 = 0x7f;
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    if reference == 0 {
        return;
    }
    let extra = e.call(0x005d_43c0, &args![reference]).u32();
    let state = e.call(0x0041_bf50, &args![extra]).u8();
    let state = if (hacked.to_le_bytes()[0]) != 0 {
        state | MASK
    } else {
        state & MASK_2
    };
    let extra = e.call(0x005d_43c0, &args![reference]).u32();
    e.call(0x0041_be10, &args![extra, u32::from(state)]);
    e.vcall(reference, SLOT, &args![RECORD]);
}

// Typed from 00501a10
pub fn bgsterminal_invoke_extra_data(e: &mut Engine, reference: u32) {
    const ARGUMENT: u32 = 0x50;
    if reference != 0 {
        let extra = e.call(0x005d_43c0, &args![reference]).u32();
        e.call(0x0041_0140, &args![extra, ARGUMENT]);
    }
}

// Typed from 00501b40
pub fn invoke_record(e: &mut Engine, this: Ptr, reference: u32) {
    const RECORD: u32 = 0xffff_fffe;
    if reference == 0 {
        return;
    }
    let value = if e.call(0x0050_15d0, &args![this]).bool() {
        u32::MAX
    } else {
        RECORD
    };
    let list = e.call(0x005d_43c0, &args![reference]).u32();
    e.call(0x0041_bf80, &args![list, value]);
}

// Typed from 00501c90
pub fn query(e: &mut Engine, this: Ptr, text: u32, flag: u8) -> i32 {
    let other = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, text)
    );
    e.call(0x0040_8a80, &args![this, other, u32::from(flag)])
        .i32()
}

// Typed from 00503e90
pub fn tes_casino_chips_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_80: u32 = 0x80;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_88: u32 = 0x88;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    let base = this.addr();
    e.call(0x0047_8be0, &args![base + FIELD_80, this]);
    e.call(0x0048_aa80, &args![base + FIELD_3C, this]);
    e.call(0x0047_b6a0, &args![base + FIELD_88, this]);
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 00504280
pub fn tes_casino_chips_save(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const FIELD_5C: u32 = 0x5c;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const FIELD_68: u32 = 0x68;
    const CHUNK_MICO: u32 = 0x4f43_494d;
    const FIELD_80: u32 = 0x80;
    const FIELD_88: u32 = 0x88;
    const FIELD_94: u32 = 0x94;
    const CHUNK_ONAM: u32 = 0x4d41_4e4f;
    let base = this.addr();
    e.call(0x0048_55a0, &args![this]);
    e.call(0x0048_7010, &args![base + FIELD_30]);
    e.call(
        0x0048_a520,
        &args![base + FIELD_3C, CHUNK_MODL, CHUNK_MODT, CHUNK_MODS],
    );
    e.call(0x0048_e370, &args![base + FIELD_5C, CHUNK_ICON]);
    e.call(0x0047_a240, &args![base + FIELD_68, CHUNK_MICO]);
    e.call(0x0047_7f20, &args![base + FIELD_80]);
    e.call(0x0047_b560, &args![base + FIELD_88]);
    if e.call(0x0040_48e0, &args![base + FIELD_94]).u32() != 0 {
        let size = e
            .call(0x0040_48e0, &args![base + FIELD_94])
            .u32()
            .wrapping_add(1);
        let text = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_94)
        );
        e.call(0x0048_56f0, &args![CHUNK_ONAM, text, size]);
    }
    e.call(0x0048_5680, &args![this]);
}

// Typed from 00504e00
pub fn get_shift(_e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const SHIFT: u32 = 5;
    const STEP: u32 = 0x24;
    this.addr().wrapping_add(index << SHIFT).wrapping_add(STEP)
}

// Typed from 00504e20
pub fn get_stride_2(_e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 0xc;
    const STEP: u32 = 0x164;
    this.addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP)
}

// Typed from 00507040
pub fn teseffectshader_test_data(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    let data = e.call(0x0050_0940, &args![this]).u32();
    (u32::from(e.mem.u8(data)) & mask) != 0
}

// Typed from 00507570
pub fn teseffectshader_set_offset(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_80: u32 = 0x80;
    e.mem.set_u32(
        this.addr() + FIELD_80,
        engine_core::x87::x87_quiet_bits(value),
    );
}

// Typed from 005076e0
pub fn teseffectshader_set_offset_2(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_F4: u32 = 0xf4;
    e.mem.set_u32(
        this.addr() + FIELD_F4,
        engine_core::x87::x87_quiet_bits(value),
    );
}

// Typed from 00507720
pub fn teseffectshader_set_offset_3(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_100: u32 = 0x100;
    e.mem.set_u32(
        this.addr() + FIELD_100,
        engine_core::x87::x87_quiet_bits(value),
    );
}

// Typed from 00507d80
pub fn get_offset_7(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_DC: u32 = 0xdc;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_DC)
    )
}

// Typed from 005094f0
pub fn tes_furniture_is_sleep_marker(_e: &mut Engine, marker: u32) -> bool {
    const LIMIT: u32 = 0xa;
    marker < LIMIT
}

// Typed from 00509890
pub fn tesfurniture_initialize_offset(e: &mut Engine, this: Ptr, marker_type: u8) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_E: u32 = 0xe;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    );
    e.mem.set_u16(this.addr() + FIELD_C, 0);
    e.mem.set_u8(this.addr() + FIELD_E, marker_type);
    this
}

// Typed from 005098e0
pub fn tesfurniture_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_15C: u32 = 0x15c;
    const FIELD_15D: u32 = 0x15d;
    ((e.mem.u8(this.addr() + FIELD_15C)) != 0) || ((e.mem.u8(this.addr() + FIELD_15D)) != 0)
}

// Typed from 00509b40
pub fn get_offset_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_64: u32 = 0x64;
    ((i32::from(i8::from_ne_bytes(
        (e.mem.u8(this.addr() + FIELD_64)).to_ne_bytes(),
    ))) & 1)
        != 0
}

// Typed from 00509bb0
pub fn get_offset_9(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_64: u32 = 0x64;
    const MASK: i32 = 2;
    ((i32::from(i8::from_ne_bytes(
        (e.mem.u8(this.addr() + FIELD_64)).to_ne_bytes(),
    ))) & MASK)
        != 0
}

// Typed from 00509c20
pub fn get_offset_10(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_64: u32 = 0x64;
    const MASK: i32 = 4;
    ((i32::from(i8::from_ne_bytes(
        (e.mem.u8(this.addr() + FIELD_64)).to_ne_bytes(),
    ))) & MASK)
        != 0
}

// Typed from 00509d30
pub fn get_limit(e: &mut Engine, this: Ptr, value: u8) -> bool {
    const LIMIT: i32 = 0x64;
    const FIELD_48: u32 = 0x48;
    if i32::from(value) > LIMIT {
        return false;
    }
    e.mem.set_u8(this.addr() + FIELD_48, value);
    true
}

// Typed from 00509d60
pub fn get_limit_2(e: &mut Engine, this: Ptr, value: u8) -> bool {
    const LIMIT: i32 = 0x5a;
    const FIELD_4A: u32 = 0x4a;
    const FIELD_49: u32 = 0x49;
    if (i32::from(value) > LIMIT) || (value > (e.mem.u8(this.addr() + FIELD_4A))) {
        return false;
    }
    e.mem.set_u8(this.addr() + FIELD_49, value);
    true
}

// Typed from 00509da0
pub fn get_limit_3(e: &mut Engine, this: Ptr, value: u8) -> bool {
    const LIMIT: i32 = 0x5a;
    const FIELD_49: u32 = 0x49;
    const FIELD_4A: u32 = 0x4a;
    if (i32::from(value) > LIMIT) || (value < (e.mem.u8(this.addr() + FIELD_49))) {
        return false;
    }
    e.mem.set_u8(this.addr() + FIELD_4A, value);
    true
}

// Typed from 00509f50
pub fn invoke_form_flag_8(e: &mut Engine, this: Ptr) {
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 0050a240
pub fn invoke_dynamic_cast(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_a260;
    const ARGUMENT: u32 = 0x20;
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast == 0 {
        return;
    }
    e.call(0x0048_51b0, &args![this, cast]);
    let source = e.call(0x0062_4700, &args![cast]).u32();
    let destination = e.call(0x0062_4700, &args![this]).u32();
    e.call(0x0040_1460, &args![destination, source, ARGUMENT]);
}

// Typed from 0050a550
pub fn get_offset_11(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_34: u32 = 0x34;
    const RECORD: u32 = 0x0101_1584;
    let member = this.addr() + FIELD_34;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, member)
    )) != 0
    {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, member)
        )
    } else {
        RECORD
    }
}

// Typed from 0050acb0
pub fn tes_form_copy_all_components_2(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_a280;
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast != 0 {
        e.call(0x0048_51b0, &args![this, other]);
    }
}

// Typed from 0050acf0
pub fn tes_form_test_dynamic_cast(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_a280;
    let cast = e
        .call(0x00ec_43fb, &args![other, 0u32, RECORD, RECORD_2, 0u32])
        .u32();
    if cast == 0 {
        return true;
    }
    e.call(0x0048_5270, &args![this, cast]).bool()
}

// Typed from 0050ad40
pub fn tes_lev_creature_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_4C: u32 = 0x4c;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    e.call(0x0048_8570, &args![this.addr() + FIELD_30, this]);
    e.call(0x0048_aa80, &args![this.addr() + FIELD_4C, this]);
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 0050b890
pub fn init_item_invoke_form_skips_init(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x30;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    e.call(0x0048_8570, &args![this.addr().wrapping_add(STEP), this]);
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 0050c990
pub fn fld1_construct(e: &mut Engine, this: Ptr) {
    const FIELD_9C: u32 = 0x9c;
    const ARGUMENT: u32 = 0x18;
    const FIELD_B4: u32 = 0xb4;
    const GLOBAL: u32 = 0x0102_49d8;
    const FIELD_B0: u32 = 0xb0;
    let base = this.addr();
    e.call(0x0050_c9e0, &args![this, 0u32]);
    e.call(0x0040_3d30, &args![base + FIELD_9C, 0u32, ARGUMENT]);
    e.mem.set_u32(base + FIELD_B4, 1.0f32.to_bits());
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
    e.mem.set_u32(base + FIELD_B0, value);
}

// Typed from 0050dd20
pub fn update_after_change(e: &mut Engine, this: Ptr, value: f32) {
    const STEP: u32 = 0xc4;
    e.mem.set_u32(
        this.addr().wrapping_add(STEP),
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
    e.call(0x004b_c2c0, &args![this]);
}

// Typed from 0050ddb0
pub fn teslight_clear_offset(e: &mut Engine, this: Ptr, on: u8) {
    const FIELD_A8: u32 = 0xa8;
    const MASK: u32 = 0xffff_fffe;
    let flags = e.mem.u32(this.addr() + FIELD_A8);
    let flags = if on != 0 { flags | 1 } else { flags & MASK };
    e.mem.set_u32(this.addr() + FIELD_A8, flags);
}

// Typed from 0050e4b0
pub fn test_in_order(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    flag: u8,
    fourth: u32,
    fifth: u32,
) -> bool {
    if !e.call(0x0046_f070, &args![this]).bool() {
        return false;
    }
    e.call(
        0x0050_f670,
        &args![this, first, second, u32::from(flag), fourth, fifth],
    )
    .bool()
}

// Typed from 0050e640
pub fn get_offset_12(e: &mut Engine, this: Ptr, value: u8) -> bool {
    const FIELD_4: u32 = 4;
    if this.is_null() {
        return false;
    }
    (e.mem.u8(this.addr() + FIELD_4)) == value
}

// Typed from 0050e690
pub fn destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const STEP: u32 = 0x3c;
    let base = this.addr().wrapping_sub(STEP);
    e.call(0x0050_c840, &args![base, flags]).u32()
}

// Typed from 005104d0
pub fn query_memchr(e: &mut Engine, start: u32, count: u32, character: u32) -> u32 {
    let value = i32::from(i8::from_ne_bytes(e.mem.u8(character).to_ne_bytes()));
    e.call(0x00ec_a2e0, &args![start, value, count]).u32()
}

// Typed from 005113d0
pub fn get_mask_3(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u32 = 0x1000_0000;
    ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    )) & MASK)
        != 0
}

// Typed from 00511d10
pub fn start_form_invoke_start_form(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const FIELD_38: u32 = 0x38;
    const CHUNK_DATA: u32 = 0x4154_4144;
    e.call(0x0048_55a0, &args![this]);
    e.call(
        0x0048_a520,
        &args![this.addr() + FIELD_18, CHUNK_MODL, CHUNK_MODT, CHUNK_MODS],
    );
    let member = e.mem.u32(this.addr() + FIELD_38);
    if member != 0 {
        let value = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, member)
        );
        e.call(0x0048_5910, &args![CHUNK_DATA, value]);
    }
    e.call(0x0048_5680, &args![this]);
}

// Typed from 00512030
pub fn tes_object_arma_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_74: u32 = 0x74;
    const SLOT: u32 = 0x130;
    const NO_BIPED_SLOTS_FORMAT: u32 = 0x0102_a4a0;
    const DESTRUCTIBLE: u32 = 0x14c;
    const FIELD_70: u32 = 0x70;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    let base = this.addr();
    if e.mem.u32(base + FIELD_74) == 0 {
        let name = e.vcall(base, SLOT, &args![]).u32();
        e.call(0x005b_5e40, &args![NO_BIPED_SLOTS_FORMAT, name]);
    }
    e.call(0x0047_8be0, &args![base + DESTRUCTIBLE, this]);
    e.call(0x0048_0750, &args![base + FIELD_70, this]);
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 00512840
pub fn tes_object_arma_save(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_70: u32 = 0x70;
    const FIELD_154: u32 = 0x154;
    const FIELD_178: u32 = 0x178;
    const CHUNK_DNAM: u32 = 0x4d41_4e44;
    const ARGUMENT: u32 = 0xc;
    let base = this.addr();
    e.call(0x0048_55a0, &args![this]);
    e.call(0x0048_7010, &args![base + FIELD_30]);
    e.call(0x0048_0610, &args![base + FIELD_70]);
    e.call(0x0047_9350, &args![base + FIELD_154]);
    e.call(0x0048_5e00, &args![this]);
    if (e.call(0x0040_1500, &args![]).u32().to_le_bytes()[0]) != 0 {
        e.call(0x0053_5aa0, &args![base + FIELD_178]);
    }
    e.call(0x0048_5990, &args![CHUNK_DNAM, base + FIELD_178, ARGUMENT]);
    if (e.call(0x0040_1500, &args![]).u32().to_le_bytes()[0]) != 0 {
        e.call(0x0053_5aa0, &args![base + FIELD_178]);
    }
    e.call(0x0048_5680, &args![this]);
}

// Typed from 005128e0
pub fn tes_object_armo_invoke_rt_dynamic_cast(e: &mut Engine, this: Ptr, source: u32) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_ARMO: u32 = 0x0118_3a34;
    const FIELD_178: u32 = 0x178;
    const STEP: u32 = 0x178;
    const ARGUMENT: u32 = 0xc;
    let cast = e
        .call(
            0x00ec_43fb,
            &args![source, 0u32, TYPE_TES_FORM, TYPE_TES_OBJECT_ARMO, 0u32],
        )
        .u32();
    if cast == 0 {
        return;
    }
    e.call(
        0x0040_1460,
        &args![this.addr() + FIELD_178, source.wrapping_add(STEP), ARGUMENT],
    );
    e.call(0x0048_51b0, &args![this, source]);
}

// Typed from 00512940
pub fn tes_object_arma_test_rt_dynamic_cast(e: &mut Engine, this: Ptr, form: u32) -> bool {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_ARMA: u32 = 0x0118_a620;
    const FIELD_178: u32 = 0x178;
    const STEP: u32 = 0x178;
    const ARGUMENT: u32 = 0xc;
    let other = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_OBJECT_ARMA, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    if e.call(0x0048_5270, &args![this, other]).bool() {
        return true;
    }
    let order = e
        .call(
            0x00ec_4835,
            &args![this.addr() + FIELD_178, other.wrapping_add(STEP), ARGUMENT],
        )
        .u32();
    order != 0
}

// Typed from 00514fd0
pub fn tesobjectbook_query_to_actor_value(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C1: u32 = 0xc1;
    const ARGUMENT: u32 = 2;
    if (e.mem.i8(this.addr() + FIELD_C1)) == (-1) {
        return u32::MAX;
    }
    let skill = u32::from(e.mem.u8(this.addr() + FIELD_C1));
    e.call(0x0066_ec10, &args![ARGUMENT, skill]).u32()
}

// Typed from 00515290
pub fn invoke_offset(e: &mut Engine, this: Ptr, flags: u32) {
    const FIELD_84: u32 = 0x84;
    const MASK: u32 = 0x20;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_C1: u32 = 0xc1;
    e.call(0x0048_4c20, &args![this, flags]);
    e.call(0x0048_e9e0, &args![this.addr() + FIELD_84, flags]);
    if (flags & MASK) != 0 {
        let target = e.mem.u32(SAVE_LOAD_GAME);
        e.call(0x0085_79b0, &args![target, this.addr() + FIELD_C1, 1u32]);
    }
}

// Typed from 005152e0
pub fn invoke_offset_2(e: &mut Engine, this: Ptr, flags: u32, second: u32) {
    const FIELD_84: u32 = 0x84;
    const MASK: u32 = 0x20;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_C1: u32 = 0xc1;
    e.call(0x0048_4c50, &args![this, flags, second]);
    e.call(0x0048_ea10, &args![this.addr() + FIELD_84, flags, second]);
    if (flags & MASK) != 0 {
        let target = e.mem.u32(SAVE_LOAD_GAME);
        e.call(0x0085_79e0, &args![target, this.addr() + FIELD_C1, 1u32]);
    }
}

// Typed from 00517380
pub fn tes_object_cont_handle_open_finish(e: &mut Engine, _this: Ptr, reference: Ptr, actor: Ptr) {
    const PLAYER: u32 = 0x011d_ea3c;
    if reference.is_null() || actor.addr() != e.mem.u32(PLAYER) {
        return;
    }
    e.call(0x0070_9470, &args![1u32, reference, 0u32, 0u32, 1u32, 0u32]);
    e.call(0x0047_a560, &args![reference, actor, 0u32]);
}

// Typed from 005173d0
pub fn destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const STEP: u32 = 0x48;
    let base = this.addr().wrapping_sub(STEP);
    e.call(0x0051_6210, &args![base, flags]).u32()
}

// Typed from 00518030
pub fn tesobjectdoor_clear_offset(e: &mut Engine, this: Ptr, on: u8) {
    const FIELD_84: u32 = 0x84;
    const MASK: u8 = 8;
    const MASK_2: u8 = 0xf7;
    let flags = e.mem.u8(this.addr() + FIELD_84);
    let flags = if on != 0 {
        flags | MASK
    } else {
        flags & MASK_2
    };
    e.mem.set_u8(this.addr() + FIELD_84, flags);
}

// Typed from 00518e60
pub fn tes_object_door_can_actor_ignore_lock(
    e: &mut Engine,
    lock: Ptr,
    actor: Ptr,
    reference: Ptr,
    first_flag: u8,
    second_flag: u8,
) -> u8 {
    const SLOT: u32 = 0x128;
    const PLAYER_REFERENCE: u32 = 0x011d_ea3c;
    const SLOT_2: u32 = 0x448;
    if actor.is_null() || lock.is_null() {
        return 0;
    }
    if e.call(0x0088_42c0, &args![actor]).bool() {
        let acquire = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, actor)
        );
        let target = e.vcall(acquire, SLOT, &args![]).u32();
        if (target == e.mem.u32(PLAYER_REFERENCE))
            && (e.call(0x0056_8e50, &args![reference]).u32() != 0)
        {
            return 1;
        }
    }
    if e.vcall(actor.addr(), SLOT_2, &args![]).bool() {
        return 1;
    }
    e.call(
        0x0050_1fd0,
        &args![lock, actor, u32::from(first_flag), u32::from(second_flag)],
    )
    .u8()
}

// Typed from 00518f80
pub fn base_process_invoke_find_reference_for_3_d(e: &mut Engine, object: u32) {
    const LIMIT: u32 = 0x1c;
    const PLAYER: u32 = 0x011d_ea3c;
    const TYPE_BASE_PROCESS: u32 = 0x0118_a6b8;
    const TYPE_HIGH_PROCESS: u32 = 0x0118_a6d4;
    const SLOT: u32 = 0x610;
    const LIMIT_2: u32 = 4;
    let reference = e.call(0x0056_f930, &args![object]).u32();
    if reference == 0 {
        return;
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    if e.call(0x0040_1170, &args![base]).u32() != LIMIT {
        return;
    }
    if e.call(0x0047_7ba0, &args![reference]).bool() {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    let high = e
        .call(
            0x00ec_43fb,
            &args![process, 0u32, TYPE_BASE_PROCESS, TYPE_HIGH_PROCESS, 0u32],
        )
        .u32();
    if high == 0 {
        return;
    }
    if e.vcall(high, SLOT, &args![]).u32() == LIMIT_2 {
        return;
    }
    let player = e.mem.u32(PLAYER);
    e.call(0x0051_9020, &args![Ptr::<()>::new(player), reference]);
}

// Typed from 00519270
pub fn clear_step(e: &mut Engine, this: Ptr, bits: u32) {
    const STEP: u32 = 0xc;
    let flags = e.mem.u32(this.addr().wrapping_add(STEP));
    e.mem
        .set_u32(this.addr().wrapping_add(STEP), (!bits) & flags);
}

// Typed from 005194d0
pub fn address_of_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_88: u32 = 0x88;
    !(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, this.byte_add(FIELD_88))
    ))
}

// Typed from 00519b80
pub fn tesobjectdoor_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const MAP_BASE_VTABLE: u32 = 0x0102_b3f0;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let map = this.addr();
    e.mem.set_u32(map, MAP_BASE_VTABLE);
    e.mem.set_u32(map + FIELD_4, size);
    e.mem.set_u32(map + FIELD_C, 0);
    let bytes = e.mem.u32(map + FIELD_4) << SHIFT;
    let buckets = e.call(0x00aa_1070, &args![bytes]).u32();
    e.mem.set_u32(map + FIELD_8, buckets);
    let bytes = e.mem.u32(map + FIELD_4) << SHIFT;
    let buckets = e.mem.u32(map + FIELD_8);
    e.call(0x0040_3d30, &args![buckets, 0u32, bytes]);
    this
}

// Typed from 00519fc0
pub fn tes_object_imod_init_item(e: &mut Engine, this: Ptr) {
    const SCRIPT: u32 = 0x68;
    const DESTRUCTIBLE: u32 = 0x8c;
    const MODEL: u32 = 0x3c;
    const SOUNDS: u32 = 0xa4;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    let base = this.addr();
    e.call(0x0048_cd90, &args![base + SCRIPT, this]);
    e.call(0x0047_8be0, &args![base + DESTRUCTIBLE, this]);
    e.call(0x0048_aa80, &args![base + MODEL, this]);
    e.call(0x0047_b6a0, &args![base + SOUNDS, this]);
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 0051c330
pub fn tesobjecttree_test_pair_equals(e: &mut Engine, this: Ptr, other: u32) -> bool {
    (e.call(0x0045_2df0, &args![this, other]).u32().to_le_bytes()[0]) == 0
}

// Typed from 0051cee0
pub fn tesobjecttree_query_object(e: &mut Engine) -> u32 {
    const STEP: u32 = 0xc;
    let object = e.call(0x0066_4840, &args![1u32]).u32();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, object.wrapping_add(STEP))
    )
}

// Typed from 0051f4f0
pub fn tesobjectweap_set_critical_data(e: &mut Engine, this: Ptr, value: Ptr) {
    const CRITICAL_DATA: u32 = 0x1c0;
    const P_EFFECT: u32 = 0xc;
    e.mem.set_u32(
        this.byte_add(CRITICAL_DATA).byte_add(P_EFFECT).addr(),
        value.addr(),
    );
}

// Typed from 00523020
pub fn tes_value_form_query_form_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const VALUE_FORM: u32 = 0x84;
    let form_part = e.call(0x0048_4bf0, &args![this, argument]).u16();
    let value_part = e
        .call(0x0048_e9b0, &args![this.addr() + VALUE_FORM, argument])
        .u16();
    form_part.wrapping_add(value_part)
}

// Typed from 00524c90
pub fn tesobjectweap_read_global(e: &mut Engine) -> u32 {
    const SINGLETON: u32 = 0x011d_eb7c;
    let word = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SINGLETON)
    );
    e.call(0x0066_29f0, &args![word]).u32()
}

// Typed from 005256b0
pub fn tesobjectweap_query_weapon_flag_20_test(e: &mut Engine, this: Ptr) -> u32 {
    const PROJECTILE_NODE_NAME: u32 = 0x0102_cb10;
    if e.call(0x0046_e8c0, &args![this]).bool() && (e.call(0x0052_2c00, &args![this]).u32() != 0) {
        let name = e.call(0x0052_2c00, &args![this]).u32();
        if e.mem.i8(name) != 0 {
            return e.call(0x0052_2c00, &args![this]).u32();
        }
    }
    PROJECTILE_NODE_NAME
}

// Typed from 00525ae0
pub fn combat_formulas_get_arm_condition(e: &mut Engine, this: Ptr, owner: Ptr) -> Ptr {
    const ACTOR_VALUE_OWNER: u32 = 0xa4;
    let actor = if owner.is_null() {
        Ptr::<()>::NULL
    } else {
        Ptr::<()>::new(owner.addr().wrapping_sub(ACTOR_VALUE_OWNER))
    };
    e.call(0x0052_5a90, &args![this, actor]).ptr::<()>()
}

// Typed from 0052b260
pub fn tesclimate_set_offset(e: &mut Engine, this: Ptr, on: u8) {
    const FIELD_55: u32 = 0x55;
    const MASK: u8 = 0x80;
    const MASK_2: u8 = 0x7f;
    let at = this.addr() + FIELD_55;
    let flags = e.mem.u8(at);
    e.mem.set_u8(
        at,
        if on != 0 {
            flags | MASK
        } else {
            flags & MASK_2
        },
    );
}

// Typed from 0052b2c0
pub fn tesclimate_set_offset_2(e: &mut Engine, this: Ptr, on: u8) {
    const FIELD_55: u32 = 0x55;
    const MASK: u8 = 0x40;
    const MASK_2: u8 = 0xbf;
    let at = this.addr() + FIELD_55;
    let flags = e.mem.u8(at);
    e.mem.set_u8(
        at,
        if on != 0 {
            flags | MASK
        } else {
            flags & MASK_2
        },
    );
}

// Typed from 0052b630
pub fn tes_image_space_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const CHUNK_DNAM: u32 = 0x4d41_4e44;
    const ARGUMENT: u32 = 0x98;
    let data = this.addr() + FIELD_18;
    e.call(0x0048_55a0, &args![this]);
    if e.call(0x0040_1500, &args![]).u8() != 0 {
        e.call(0x00b8_ad00, &args![data]);
    }
    e.call(0x0048_5990, &args![CHUNK_DNAM, data, ARGUMENT]);
    if e.call(0x0040_1500, &args![]).u8() != 0 {
        e.call(0x00b8_ad00, &args![data]);
    }
    e.call(0x0048_5680, &args![this]);
}

// Typed from 0052bad0
pub fn tesimagespacemodifier_get_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_CC: u32 = 0xcc;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_CC)
    );
    this
}

// Typed from 0052ce20
pub fn tesimagespacemodifier_set(e: &mut Engine, this: Ptr, time: f32) {
    e.mem.set_u32(
        this.addr(),
        engine_core::x87::x87_quiet_bits(time.to_bits()),
    );
}

// Typed from 0052cf90
pub fn ni_float_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    e.call(0x00a3_cc80, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x00aa_1460, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 0052d130
pub fn ni_color_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    e.call(0x00a3_d120, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x00aa_1460, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 0052d180
pub fn tesimagespacemodifier_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    );
    e.call(
        0x0041_4430,
        &args![this.addr() + FIELD_4, 0.0f32, 0.0f32, 0.0f32, 0.0f32],
    );
    this
}

// Typed from 00541250
pub fn teslandtexture_set_offset(e: &mut Engine, this: Ptr, clear: bool) {
    const FIELD_84: u32 = 0x84;
    const MASK: u16 = 0xfffe;
    let flags = e.mem.u16(this.addr() + FIELD_84);
    let flags = if clear { flags & MASK } else { flags | 1 };
    e.mem.set_u16(this.addr() + FIELD_84, flags);
}

// Typed from 00541540
pub fn tes_land_texture_queue_texture(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const P_TEXTURE_SET: u32 = 0x18;
    let set = e.mem.u32(this.byte_add(P_TEXTURE_SET).addr());
    if set != 0 {
        e.call(0x0059_30e0, &args![set, first, second, 1u32]);
    }
}

// Typed from 0057fda0
pub fn bs_string_t_get_water_material_id(e: &mut Engine, this: Ptr) -> u32 {
    const WATER_MATERIAL_ID: u32 = 0x74;
    const EMPTY_TEXT: u32 = 0x0101_1584;
    let string = this.addr() + WATER_MATERIAL_ID;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, string)
    )) == 0
    {
        return EMPTY_TEXT;
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, string)
    )
}

// Typed from 00580680
pub fn initialize_offset_4(e: &mut Engine, this: Ptr, other: u32) {
    const FIELD_80: u32 = 0x80;
    const SLOT: u32 = 0x4c;
    const CHANGE_BIT: u32 = 0x8000_0000;
    const SLOT_2: u32 = 0x48;
    let base = this.addr();
    if base == other {
        e.mem.set_u32(base + FIELD_80, 0);
        e.vcall(base, SLOT, &args![CHANGE_BIT]);
    } else {
        e.mem.set_u32(base + FIELD_80, other);
        e.vcall(base, SLOT_2, &args![CHANGE_BIT]);
    }
}

// Typed from 00582be0
pub fn get_step_2(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    const STEP: u32 = 4;
    let a = e.mem.u32(first.addr().wrapping_add(STEP));
    let b = e.mem.u32(second.addr().wrapping_add(STEP));
    if a > b {
        -1
    } else {
        i32::from(a < b)
    }
}

// Typed from 00582c20
pub fn create_form_of_type_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const RECORD: u32 = 0x0103_195c;
    const RECORD_2: u32 = 0x0103_1948;
    const RECORD_3: u32 = 0x0103_1928;
    const FIELD_38: u32 = 0x38;
    const FIELD_50: u32 = 0x50;
    const ARGUMENT: u32 = 0x25;
    const FIELD_60: u32 = 0x60;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_E0: u32 = 0xe0;
    const ARGUMENT_2: u32 = 0x41;
    const FIELD_3C: u32 = 0x3c;
    const ARGUMENT_3: u32 = 0x10;
    const FIELD_30: u32 = 0x30;
    const FIELD_68: u32 = 0x68;
    const FIELD_34: u32 = 0x34;
    const GLOBAL: u32 = 0x0101_6970;
    const FIELD_A4: u32 = 0xa4;
    const GLOBAL_2: u32 = 0x0101_5f5c;
    const FIELD_AC: u32 = 0xac;
    let base = this.addr();
    e.call(0x0048_3370, &args![this]);
    e.call(0x0040_2d00, &args![base + FIELD_18]);
    e.call(0x0048_e270, &args![base + FIELD_24]);
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    e.mem.set_u32(base + FIELD_24, RECORD_3);
    e.call(0x0057_cd10, &args![base + FIELD_38]);
    e.call(0x0058_8fa0, &args![base + FIELD_50, ARGUMENT]);
    e.call(0x0096_a2d0, &args![base + FIELD_60]);
    e.call(0x0063_3c90, &args![base + FIELD_6C, 0u32]);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, base + FIELD_A0)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, base + FIELD_A8)
    );
    e.call(0x0058_8fd0, &args![base + FIELD_B0, ARGUMENT]);
    e.call(0x0040_37b0, &args![base + FIELD_C0]);
    e.call(0x0048_e270, &args![base + FIELD_D4]);
    e.call(0x0048_e270, &args![base + FIELD_E0]);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u32(base + FIELD_3C, 0);
    let allocated = e.call(0x0040_1000, &args![ARGUMENT_3]).u32();
    let object = if allocated != 0 {
        e.call(0x0058_9000, &args![allocated, ARGUMENT]).u32()
    } else {
        0u32
    };
    e.mem.set_u32(base + FIELD_30, object);
    e.mem.set_u32(base + FIELD_68, 0);
    e.mem.set_u32(base + FIELD_34, 0);
    let first = e.mem.f32(GLOBAL);
    e.mem.set_f32(base + FIELD_A4, first);
    e.mem.set_f32(base + FIELD_A0, first);
    let second = e.mem.f32(GLOBAL_2);
    e.mem.set_f32(base + FIELD_AC, second);
    e.mem.set_f32(base + FIELD_A8, second);
    e.call(0x0058_3070, &args![this]);
    this
}

// Typed from 00583040
pub fn destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x006f_c980, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 00583180
pub fn ni_pointer_clear(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x6c;
    const IMPACT_SWAP: u32 = 0x48;
    let base = this.addr();
    e.call(0x0066_b0d0, &args![base.wrapping_add(STEP), 0u32]);
    let swap = e.mem.u32(base.wrapping_add(IMPACT_SWAP));
    if swap != 0 {
        e.call(0x0040_f2a0, &args![swap, 1u32]);
    }
    e.mem.set_u32(base.wrapping_add(IMPACT_SWAP), 0);
}

// Typed from 005831d0
pub fn ni_pointer_query_ni_allocate(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x6c;
    const ARGUMENT: u32 = 0x78;
    let holder = this.addr().wrapping_add(STEP);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, holder)
    )) == 0
    {
        let block = e.call(0x00aa_13e0, &args![ARGUMENT]).u32();
        let object = if block != 0 {
            e.call(0x00c5_a9d0, &args![block]).u32()
        } else {
            0u32
        };
        e.call(0x0066_b0d0, &args![holder, object]);
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, holder)
    )
}

// Typed from 00583270
pub fn ni_pointer_invoke_scene_graph(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x6c;
    let holder = this.addr().wrapping_add(STEP);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, holder)
    )) == 0
    {
        return;
    }
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, holder)
    );
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, object)
    )) != 1
    {
        return;
    }
    let scene = e.call(0x0045_0b80, &args![0u32]).u32();
    let node = e.call(0x0045_4b30, &args![scene]).u32();
    if node
        == (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, holder)
        ))
    {
        let scene = e.call(0x0045_0b80, &args![0u32]).u32();
        e.call(0x00b5_ddf0, &args![scene, 0u32]);
    }
    e.call(0x0066_b0d0, &args![holder, 0u32]);
}

// Typed from 005832f0
pub fn get_step_3(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0xc0;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let name = this.addr().wrapping_add(STEP);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, name)
    )) != 0
    {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, name)
        )
    } else {
        EMPTY_STRING
    }
}

// Typed from 00589560
pub fn invoke_name_length(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x4c4c_5546;
    const FIELD_24: u32 = 0x24;
    const RECORD_2: u32 = 0x4d41_4e43;
    const FIELD_28: u32 = 0x28;
    const RECORD_3: u32 = 0x4d41_4e42;
    const FIELD_C: u32 = 0xc;
    const RECORD_4: u32 = 0x4d41_4e4d;
    const FIELD_10: u32 = 0x10;
    const RECORD_5: u32 = 0x4d41_4e4e;
    let at = this.addr();
    let size = e.call(0x0048_cee0, &args![this]).u32().wrapping_add(1);
    let name = e.call(0x0040_8da0, &args![this]).u32();
    e.call(0x0048_56f0, &args![RECORD, name, size]);
    let word = e.mem.u32(at + FIELD_24);
    if word != 0 {
        e.call(0x0048_5910, &args![RECORD_2, word]);
    }
    let set = u32::from(e.mem.u8(at + FIELD_28) != 0);
    e.call(0x0048_5910, &args![RECORD_3, set]);
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(at + FIELD_C));
    e.call(0x0048_5910, &args![RECORD_4, value]);
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(at + FIELD_10));
    e.call(0x0048_5910, &args![RECORD_5, value]);
}

// Typed from 0058b4a0
pub fn get_path_flags(e: &mut Engine, this: Ptr) -> bool {
    const PATH_FLAGS: u32 = 0x28;
    const MASK: u8 = 2;
    if ((e.mem.u8(this.addr() + PATH_FLAGS)) & 1) != 0 {
        return false;
    }
    ((e.mem.u8(this.addr() + PATH_FLAGS)) & MASK) == 0
}

// Typed from 0058b600
pub fn get_form_array(e: &mut Engine, this: Ptr) -> u32 {
    const FORM_ARRAY: u32 = 0x2c;
    let array = e.mem.u32(this.addr() + FORM_ARRAY);
    if array != 0 {
        return engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, array)
        );
    }
    0
}

// Typed from 0058b630
pub fn ni_form_array_get_form_at(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const FORM_ARRAY: u32 = 0x2c;
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const BGS_CAMERA_PATH_TYPE: u32 = 0x0118_c268;
    let array = e.mem.u32(this.addr() + FORM_ARRAY);
    if array == 0 {
        return Ptr::<()>::NULL;
    }
    let form = e.call(0x004d_6170, &args![array, index]).u32();
    e.call(
        0x00ec_43fb,
        &args![form, 0u32, TES_FORM_TYPE, BGS_CAMERA_PATH_TYPE, 0u32],
    )
    .ptr::<()>()
}

// Typed from 0058b680
pub fn ni_form_array_get_index_for_form(e: &mut Engine, this: Ptr, form: u32) -> u32 {
    const FORM_ARRAY: u32 = 0x2c;
    let array = e.mem.u32(this.addr() + FORM_ARRAY);
    if array == 0 {
        return u32::MAX;
    }
    e.call(0x004d_6100, &args![array, form]).u32()
}

// Typed from 0058bcc0
pub fn construct_3(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const CAMERA_PATH_ARRAY_VTABLE: u32 = 0x0103_2748;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), CAMERA_PATH_ARRAY_VTABLE);
    e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
    e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
    let capacity = e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr());
    let elements = if capacity != 0 {
        e.call(0x0096_afc0, &args![u32::from(capacity)]).u32()
    } else {
        0u32
    };
    e.mem.set_u32(this.byte_add(M_P_BASE).addr(), elements);
    this
}

// Typed from 0058be60
pub fn bgs_camera_shot_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0058_be90, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0058cba0
pub fn hit_me_get_offset(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_58: u32 = 0x58;
    ((e.mem.u32(this.addr() + FIELD_58)) & mask) != 0
}

// Typed from 0058dc90
pub fn bgs_impact_data_update_memset(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const ARGUMENT: u32 = 0x18;
    const GLOBAL: u32 = 0x0101_622c;
    const FIELD_34: u32 = 0x34;
    const VALUE: u32 = 2;
    const GLOBAL_2: u32 = 0x0101_e580;
    const FIELD_38: u32 = 0x38;
    const GLOBAL_3: u32 = 0x0101_e57c;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    const FIELD_40: u32 = 0x40;
    let base = this.addr();
    e.call(0x0040_3d30, &args![base + FIELD_30, 0u32, ARGUMENT]);
    let duration = e.mem.f32(GLOBAL);
    e.mem
        .set_f32(base + FIELD_30, engine_core::x87::x87_quiet(duration));
    e.mem.set_u32(base + FIELD_34, VALUE);
    let angle = e.mem.f32(GLOBAL_2);
    e.mem
        .set_f32(base + FIELD_38, engine_core::x87::x87_quiet(angle));
    let radius = e.mem.f32(GLOBAL_3);
    e.mem
        .set_f32(base + FIELD_3C, engine_core::x87::x87_quiet(radius));
    e.mem.set_u32(base + FIELD_48, 0);
    e.mem.set_u32(base + FIELD_4C, 0);
    e.mem.set_u32(base + FIELD_50, 0);
    e.mem.set_u32(base + FIELD_40, 1);
}

// Typed from 0058e730
pub fn bgsimpactdata_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_54: u32 = 0x54;
    if !e.call(0x0058_de80, &args![this]).bool() {
        return;
    }
    let base = this.addr();
    if e.call(0x0067_33e0, &args![this]).u32() != 0 {
        let owner = e.call(0x0067_33e0, &args![this]).u32();
        let record = e.call(0x0056_a880, &args![owner]).u32();
        e.call(0x0059_32b0, &args![base + FIELD_54, record]);
    } else {
        let record = e.call(0x0056_a8c0, &args![]).u32();
        e.call(0x0059_32b0, &args![base + FIELD_54, record]);
    }
}

// Typed from 0058e800
pub fn destruct_5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const STEP: u32 = 0x18;
    let base = this.addr().wrapping_sub(STEP);
    e.call(0x0058_dbe0, &args![base, flags]).u32()
}

// Typed from 0058eb30
pub fn bgsimpactdataset_invoke_dynamic_cast(e: &mut Engine, this: Ptr, source: u32) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_IMPACT_DATA_SET: u32 = 0x0118_62dc;
    const SLOTS: u32 = 0x1c;
    const ARGUMENT: u32 = 0x30;
    let set = e
        .call(
            0x00ec_43fb,
            &args![source, 0u32, TYPE_TES_FORM, TYPE_IMPACT_DATA_SET, 0u32],
        )
        .u32();
    if set == 0 {
        return;
    }
    e.call(0x0048_51b0, &args![this, set]);
    e.call(
        0x0040_1460,
        &args![this.addr() + SLOTS, set + SLOTS, ARGUMENT],
    );
}

// Typed from 0058eb90
pub fn bgsimpactdataset_test_dynamic_cast(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_IMPACT_DATA_SET: u32 = 0x0118_62dc;
    const SLOTS: u32 = 0x1c;
    const ARGUMENT: u32 = 0x30;
    let set = e
        .call(
            0x00ec_43fb,
            &args![other, 0u32, TYPE_TES_FORM, TYPE_IMPACT_DATA_SET, 0u32],
        )
        .u32();
    if set == 0 {
        return true;
    }
    if e.call(0x0048_5270, &args![this, set]).bool() {
        return true;
    }
    (e.call(
        0x00ec_4835,
        &args![this.addr() + SLOTS, set + SLOTS, ARGUMENT],
    )
    .u32())
        != 0
}

// Typed from 0058f880
pub fn bgsimpactdataset_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const MAP_BASE_VTABLE: u32 = 0x0103_3490;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, MAP_BASE_VTABLE);
    e.mem.set_u32(base + FIELD_4, buckets);
    e.mem.set_u32(base + FIELD_C, 0);
    if buckets != 0 {
        let size = e.mem.u32(base + FIELD_4) << SHIFT;
        let table = e.call(0x0040_1000, &args![size]).u32();
        e.mem.set_u32(base + FIELD_8, table);
        let size = e.mem.u32(base + FIELD_4) << SHIFT;
        let table = e.mem.u32(base + FIELD_8);
        e.call(0x00ec_61c0, &args![table, 0u32, size]);
    }
    this
}

// Typed from 0058f960
pub fn bgsimpactdataset_destruct(e: &mut Engine, this: Ptr) {
    const MAP_BASE_VTABLE: u32 = 0x0103_3490;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    let table = e.mem.u32(this.addr() + FIELD_8);
    if table != 0 {
        e.call(0x0040_1030, &args![table]);
    }
}

// Typed from 00592cc0
pub fn bgstextureset_invoke_set_string(e: &mut Engine, this: Ptr, index: i32, text: Ptr) {
    const LIMIT: i32 = 6;
    const TEXTURES: u32 = 0x38;
    const STRIDE: u32 = 0xc;
    if index < LIMIT {
        let texture = this
            .addr()
            .wrapping_add(TEXTURES)
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
        e.call(0x0048_9100, &args![texture, text]);
    }
}

// Typed from 00592cf0
pub fn bgs_texture_set_get_as_shader_texture_set(_e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_30: u32 = 0x30;
    if this.is_null() {
        0
    } else {
        this.addr() + FIELD_30
    }
}

// Typed from 00593210
pub fn initialize_globals_3(e: &mut Engine) {
    const TABLE: u32 = 0x011c_a898;
    e.mem.set_u32(TABLE, 0u32);
}

// Typed from 005932b0
pub fn invoke_argument(e: &mut Engine, this: Ptr, source: Ptr) {
    const ARGUMENT: u32 = 0x24;
    if !source.is_null() {
        e.call(0x0040_1460, &args![this, source, ARGUMENT]);
    }
}

// Typed from 005932e0
pub fn test_memcmp(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const ARGUMENT: u32 = 0x24;
    if other == 0 {
        return true;
    }
    e.call(0x00ec_4835, &args![this, other, ARGUMENT]).u32() != 0
}

// Typed from 00593450
pub fn tes_file_invoke_tes_file_get_chunk_data(e: &mut Engine, this: Ptr, file: Ptr) {
    const ARGUMENT: u32 = 0x24;
    e.call(0x0047_2890, &args![file, this, ARGUMENT]);
    if e.call(0x0040_1680, &args![file]).bool() {
        e.call(0x0059_3370, &args![this]);
    }
}

// Typed from 0059a6c0
pub fn tes_caravan_card_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_3C: u32 = 0x3c;
    const FIELD_80: u32 = 0x80;
    const FIELD_8C: u32 = 0x8c;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    let base = this.addr();
    e.call(0x0048_aa80, &args![base + FIELD_3C, this]);
    e.call(0x0048_cd90, &args![base + FIELD_80, this]);
    e.call(0x0047_b6a0, &args![base + FIELD_8C, this]);
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 0059b160
pub fn tes_caravan_money_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_3C: u32 = 0x3c;
    const FIELD_80: u32 = 0x80;
    if e.call(0x0040_13e0, &args![this]).bool() {
        return;
    }
    let base = this.addr();
    e.call(0x0048_aa80, &args![base + FIELD_3C, this]);
    e.call(0x0047_b6a0, &args![base + FIELD_80, this]);
    e.call(0x0048_4ab0, &args![this, 1u32]);
}

// Typed from 0059b270
pub fn save_get_step(_e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const STEP: u32 = 0x8c;
    const STEP_2: u32 = 5;
    Ptr::<()>::new(
        this.addr()
            .wrapping_add(STEP)
            .wrapping_add(index.wrapping_shl(STEP_2)),
    )
}

// Typed from 0059b9f0
pub fn tes_caravan_deck_construct(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 8;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    let list = if block == 0 {
        0u32
    } else {
        e.call(0x0096_a2d0, &args![block]).u32()
    };
    let base = this.addr();
    e.mem.set_u32(base + FIELD_24, list);
    e.mem.set_u32(base + FIELD_28, 0);
}

// Typed from 005a6e10
pub fn tesloadscreen_get_offset(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let text = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_14))
    );
    if text == 0 {
        EMPTY_STRING
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_14))
        )
    }
}

// Typed from 005e2c30
pub fn tessound_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_3C: u32 = 0x3c;
    const EMPTY_TEXT: u32 = 0x0101_1584;
    let string = this.addr() + FIELD_3C;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, string)
    )) != 0
    {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, string)
        )
    } else {
        EMPTY_TEXT
    }
}

// Typed from 005e6250
pub fn bgsentrypointfunction_invoke_add_byte_chunk(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 4;
    const CHUNK_EPFT: u32 = 0x5446_5045;
    let data_type = e.vcall(this.addr(), SLOT, &args![]).u8();
    e.call(0x0048_58f0, &args![CHUNK_EPFT, u32::from(data_type)]);
}

// Typed from 005e6790
pub fn bgs_entry_point_function_data_one_value_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    const LIMIT: u32 = 4;
    const FIELD_4: u32 = 4;
    if e.call(0x0040_1660, &args![file]).u32() != LIMIT {
        return false;
    }
    e.call(0x0047_2890, &args![file, this.addr() + FIELD_4, 0u32]);
    if e.call(0x0040_1680, &args![file]).bool() {
        e.call(0x0040_1080, &args![this.addr() + FIELD_4, 0u32]);
    }
    true
}

// Typed from 005e6a60
pub fn bgs_entry_point_function_data_leveled_list_compare(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> bool {
    const TYPE_FUNCTION_DATA: u32 = 0x0119_7440;
    const TYPE_LEVELED_LIST: u32 = 0x0119_7498;
    const FIELD_4: u32 = 4;
    let cast = e
        .call(
            0x00ec_43fb,
            &args![other, 0u32, TYPE_FUNCTION_DATA, TYPE_LEVELED_LIST, 0u32],
        )
        .u32();
    if cast == 0 {
        return true;
    }
    (e.mem.u32(this.addr() + FIELD_4)) != e.mem.u32(cast + FIELD_4)
}

// Typed from 005e6c60
pub fn bgs_entry_point_function_data_activate_choice_set_label(
    e: &mut Engine,
    this: Ptr,
    label: Ptr,
) {
    const FIELD_4: u32 = 4;
    let old = e.mem.u32(this.addr() + FIELD_4);
    e.call(0x0040_1030, &args![old]);
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    if label.is_null() {
        return;
    }
    let length = e.call(0x0044_a670, &args![label]).u32();
    let copy = e.call(0x0040_1000, &args![length.wrapping_add(1)]).u32();
    e.mem.set_u32(this.addr() + FIELD_4, copy);
    e.call(0x0040_46f0, &args![copy, label]);
}

// Typed from 005e6d80
pub fn bgs_entry_point_function_data_activate_choice_compare(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> bool {
    const TYPE_FUNCTION_DATA: u32 = 0x0119_7440;
    const TYPE_ACTIVATE_CHOICE: u32 = 0x0119_74cc;
    const FIELD_4: u32 = 4;
    const FIELD_5C: u32 = 0x5c;
    let cast = e
        .call(
            0x00ec_43fb,
            &args![other, 0u32, TYPE_FUNCTION_DATA, TYPE_ACTIVATE_CHOICE, 0u32],
        )
        .u32();
    if cast == 0 {
        return true;
    }
    let mine = e.mem.u32(this.addr() + FIELD_4);
    let theirs = e.mem.u32(cast + FIELD_4);
    if (mine == 0) != (theirs == 0) {
        return true;
    }
    if ((mine != 0) && (theirs != 0)) && (e.call(0x0040_8b20, &args![mine, theirs]).u32() != 0) {
        return true;
    }
    let their_script = e.call(0x0041_3f40, &args![cast]).u32();
    let my_script = e.call(0x0041_3f40, &args![this]).u32();
    if e.call(0x005a_b240, &args![my_script, their_script]).bool() {
        return true;
    }
    (e.mem.u16(this.addr() + FIELD_5C)) != e.mem.u16(cast + FIELD_5C)
}

// Typed from 005e7230
pub fn bgs_entry_point_function_data_activate_choice_init_item(
    e: &mut Engine,
    this: Ptr,
    owner: Ptr,
) {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x130;
    const RESULT_SCRIPT_ERRORS: u32 = 0x0104_63f0;
    let saved = e.call(0x0046_e8a0, &args![]).u32();
    e.call(0x0043_b2b0, &args![1u32]);
    e.call(0x004f_ffe0, &args![0u32]);
    e.call(0x005a_b400, &args![this.addr() + FIELD_8, owner]);
    e.call(0x0043_b2b0, &args![0u32]);
    let errors = e.call(0x0046_e8a0, &args![]).u32();
    e.call(0x004f_ffe0, &args![saved]);
    if errors != 0 {
        let owner_id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, owner)
        );
        let editor_id = e.vcall(owner.addr(), SLOT, &args![]).u32();
        e.call(
            0x005b_5e40,
            &args![RESULT_SCRIPT_ERRORS, editor_id, owner_id],
        );
    }
}

// Typed from 005e8d40
pub fn bgsnote_address_of_c_type(e: &mut Engine, this: Ptr) -> i32 {
    const C_TYPE: u32 = 0x7c;
    i32::from(i8::from_ne_bytes(
        e.mem.u8(this.byte_add(C_TYPE).addr()).to_ne_bytes(),
    ))
}

// Typed from 005e95e0
pub fn bgs_perk_entry_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const FIELD_5: u32 = 5;
    ((e.mem.u8(this.addr() + FIELD_4)) != (e.mem.u8(other.addr() + FIELD_4)))
        || ((e.mem.u8(this.addr() + FIELD_5)) != (e.mem.u8(other.addr() + FIELD_5)))
}

// Typed from 005e9ba0
pub fn bgs_quest_perk_entry_apply_perk_entry(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let quest = e.mem.u32(this.addr() + FIELD_8);
    if quest != 0 {
        let stage = e.mem.u8(this.addr() + FIELD_C);
        e.call(0x0060_d510, &args![quest, u32::from(stage)]);
    }
}

// Typed from 005e9ee0
pub fn bgs_ability_perk_entry_apply_perk_entry(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    _unused_2: u32,
) {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x3e0;
    let ability = e.mem.u32(this.addr() + FIELD_8);
    if ability == 0 {
        return;
    }
    e.vcall(actor.addr(), SLOT, &args![ability]);
    e.call(0x008c_3c40, &args![actor, 0u32, 0u32]);
}

// Typed from 005e9f20
pub fn bgs_ability_perk_entry_remove_perk_entry(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    _unused_2: u32,
) {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x3e4;
    let ability = e.mem.u32(this.addr() + FIELD_8);
    if ability == 0 {
        return;
    }
    e.vcall(actor.addr(), SLOT, &args![ability]);
    e.call(0x008c_3c40, &args![actor, 0u32, 0u32]);
}

// Typed from 005eb460
pub fn bgsperk_query_entry_rank(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    const SLOT: u32 = 0x10;
    let a = e.call(0x004f_1540, &args![first]).u8();
    let b = e.call(0x004f_1540, &args![second]).u8();
    if a < b {
        return -1;
    }
    let a = e.call(0x004f_1540, &args![first]).u8();
    let b = e.call(0x004f_1540, &args![second]).u8();
    if a > b {
        return 1;
    }
    let a = e.call(0x004f_6de0, &args![first]).u8();
    let b = e.call(0x004f_6de0, &args![second]).u8();
    if a > b {
        return -1;
    }
    let a = e.call(0x004f_6de0, &args![first]).u8();
    let b = e.call(0x004f_6de0, &args![second]).u8();
    if a < b {
        return 1;
    }
    let a = e.vcall(first.addr(), SLOT, &args![]).i32();
    let b = e.vcall(second.addr(), SLOT, &args![]).i32();
    if a < b {
        return -1;
    }
    let a = e.vcall(first.addr(), SLOT, &args![]).i32();
    let b = e.vcall(second.addr(), SLOT, &args![]).i32();
    if a > b {
        return 1;
    }
    0
}

// Typed from 005eb550
pub fn bgsperk_query_entry_priority(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let a = e.call(0x004f_6de0, &args![first]).u8();
    let b = e.call(0x004f_6de0, &args![second]).u8();
    if a > b {
        return -1;
    }
    let a = e.call(0x004f_6de0, &args![first]).u8();
    let b = e.call(0x004f_6de0, &args![second]).u8();
    if a < b {
        return 1;
    }
    let a = e.call(0x004f_1540, &args![first]).u8();
    let b = e.call(0x004f_1540, &args![second]).u8();
    if a < b {
        return -1;
    }
    let a = e.call(0x004f_1540, &args![first]).u8();
    let b = e.call(0x004f_1540, &args![second]).u8();
    if a > b {
        return 1;
    }
    0
}

// Typed from 005eb680
pub fn bgsperk_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    u32::from(e.mem.u16(this.addr() + FIELD_8))
}

// Typed from 005ec330
pub fn bgsquestobjective_get_c_display_text(e: &mut Engine, this: Ptr) -> u32 {
    const C_DISPLAY_TEXT: u32 = 8;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let text = this.byte_add(C_DISPLAY_TEXT);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, text)
    )) == 0
    {
        EMPTY_STRING
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, text)
        )
    }
}

// Typed from 005ec4d0
pub fn destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0060_ffe0, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 005ec6e0
pub fn test_quest_flags(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x20;
    let flags = e.call(0x005a_8080, &args![this]).u32();
    (e.mem.u8(flags) & MASK) != 0
}

// Typed from 005ec700
pub fn clear_2(e: &mut Engine, this: Ptr, set: u8) {
    const MASK: u8 = 0x20;
    const MASK_2: u8 = 0xdf;
    let flags = e.call(0x005a_8080, &args![this]).u32();
    let value = e.mem.u8(flags);
    if set != 0 {
        e.mem.set_u8(flags, value | MASK);
    } else {
        e.mem.set_u8(flags, value & MASK_2);
    }
}

// Typed from 005f5930
pub fn get_offset_13(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_5C: u32 = 0x5c;
    (u32::from(e.mem.u16(this.addr() + FIELD_5C))) & 1
}

// Typed from 005f5f60
pub fn get_offset_14(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_5C: u32 = 0x5c;
    const MASK: u32 = 2;
    (u32::from(e.mem.u16(this.addr() + FIELD_5C))) & MASK
}

// Typed from 005f6dd0
pub fn tesclass_address_of_c_training_skill(e: &mut Engine, this: Ptr) -> u32 {
    const C_TRAINING_SKILL: u32 = 0x5c;
    const FIELD_20: u32 = 0x20;
    u32::from(e.mem.u8(this.byte_add(C_TRAINING_SKILL).addr())) + FIELD_20
}

// Typed from 005f6df0
pub fn tesclass_update_is_valid_skill(e: &mut Engine, this: Ptr, skill: u32) {
    const C_TRAINING_SKILL: u32 = 0x5c;
    const STEP: u32 = 0x20;
    if e.call(0x0047_f060, &args![skill]).u8() != 0 {
        e.mem.set_u8(
            this.byte_add(C_TRAINING_SKILL).addr(),
            skill.wrapping_sub(STEP).to_le_bytes()[0],
        );
    }
}

// Typed from 005f7b50
pub fn tescreature_invoke_argument(e: &mut Engine, this: Ptr, clear: u8, notify: u8) {
    const ARGUMENT: u32 = 0x200;
    e.call(
        0x0047_dd50,
        &args![this, ARGUMENT, u32::from(clear == 0), u32::from(notify)],
    );
}

// Typed from 005f7bf0
pub fn tescreature_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x005f_0380, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 005f9010
pub fn tescreature_invoke_actor_base_data_set_flag(e: &mut Engine, this: Ptr, value: u32) {
    const MASK: u32 = 0xff;
    const ARGUMENT: u32 = 0x800;
    let value = value & MASK;
    e.call(0x0047_dd50, &args![this, ARGUMENT, value, 1u32]);
}

// Typed from 005f9100
pub fn tescreature_query_form_flags_test(e: &mut Engine, this: Ptr) -> u32 {
    const FLAGS_OBJECT_OFFSET_30: u32 = 0x30;
    const ARGUMENT: u32 = 0x100;
    const FIELD_128: u32 = 0x128;
    if e.call(
        0x0046_1580,
        &args![this.addr() + FLAGS_OBJECT_OFFSET_30, ARGUMENT],
    )
    .bool()
    {
        0
    } else {
        e.mem.u32(this.addr() + FIELD_128)
    }
}

// Typed from 005f91d0
pub fn tescreature_query_form_flags_test_2(e: &mut Engine, this: Ptr) -> u32 {
    const FLAGS_OBJECT_OFFSET_30: u32 = 0x30;
    const ARGUMENT: u32 = 0x100;
    const FIELD_128: u32 = 0x128;
    if e.call(
        0x0046_1580,
        &args![this.addr() + FLAGS_OBJECT_OFFSET_30, ARGUMENT],
    )
    .bool()
    {
        e.mem.u32(this.addr() + FIELD_128)
    } else {
        0
    }
}

// Typed from 005f9210
pub fn tescreature_update_form_flags_test(e: &mut Engine, this: Ptr) -> u32 {
    const FLAGS_OBJECT_OFFSET_30: u32 = 0x30;
    const ARGUMENT: u32 = 0x100;
    const FIELD_128: u32 = 0x128;
    const FIELD_30: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x58;
    let base = this.addr();
    let has = e
        .call(0x0046_1580, &args![base + FLAGS_OBJECT_OFFSET_30, ARGUMENT])
        .bool();
    if (!has) || (e.mem.u32(base + FIELD_128) == 0) {
        e.call(0x0047_dd50, &args![base + FIELD_30, ARGUMENT, 1u32, 1u32]);
        let block = e.call(0x0040_1000, &args![ARGUMENT_2]).u32();
        let sounds = if block != 0 {
            e.call(0x005f_0360, &args![block]).u32()
        } else {
            0u32
        };
        e.mem.set_u32(base + FIELD_128, sounds);
    }
    e.mem.u32(base + FIELD_128)
}

// Typed from 005fa0a0
pub fn tes_creature_init_worn(e: &mut Engine, _this: Ptr, reference: u32) {
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;
    const TYPE_BASE_PROCESS: u32 = 0x0118_a6b8;
    const TYPE_MIDDLE_HIGH_PROCESS: u32 = 0x0118_c64c;
    const SLOT: u32 = 0x544;
    let mobile = e
        .call(
            0x00ec_43fb,
            &args![
                reference,
                0u32,
                TYPE_TES_OBJECT_REFR,
                TYPE_MOBILE_OBJECT,
                0u32
            ],
        )
        .u32();
    if (mobile == 0)
        || ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, mobile)
        )) == 0)
    {
        return;
    }
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, mobile)
    );
    let high = e
        .call(
            0x00ec_43fb,
            &args![
                process,
                0u32,
                TYPE_BASE_PROCESS,
                TYPE_MIDDLE_HIGH_PROCESS,
                0u32
            ],
        )
        .u32();
    if high != 0 {
        e.vcall(high, SLOT, &args![mobile]);
    }
}

// Typed from 005fa120
pub fn tescreature_test_limit(e: &mut Engine, _this: Ptr, form: u32) -> bool {
    const LIMIT: i32 = 0x1e;
    const LIMIT_2: i32 = 0x27;
    const LIMIT_3: i32 = 0x29;
    const LIMIT_4: u32 = 0x28;
    let kind = e.call(0x0040_1170, &args![form]).i32();
    if (kind == LIMIT) || ((kind > LIMIT_2) && (kind <= LIMIT_3)) {
        return true;
    }
    (e.call(0x0040_1170, &args![form]).u32() == LIMIT_4) && e.call(0x0046_e8c0, &args![form]).bool()
}

// Typed from 005fa2e0
pub fn tescreature_get_p_body_part_data(e: &mut Engine, this: Ptr) -> u32 {
    const P_BODY_PART_DATA: u32 = 0x144;
    const GLOBAL: u32 = 0x011c_afec;
    if e.mem.u32(this.byte_add(P_BODY_PART_DATA).addr()) != 0 {
        e.mem.u32(this.byte_add(P_BODY_PART_DATA).addr())
    } else {
        e.mem.u32(GLOBAL)
    }
}

// Typed from 005fc1d0
pub fn tes_eyes_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const RECORD: u32 = 0x4e4f_4349;
    const FIELD_30: u32 = 0x30;
    const RECORD_2: u32 = 0x4154_4144;
    let at = this.addr();
    e.call(0x0048_55a0, &args![this]);
    e.call(0x0048_7010, &args![at + FIELD_18]);
    e.call(0x0048_e370, &args![at + FIELD_24, RECORD]);
    let flags = u32::from(e.mem.u8(at + FIELD_30));
    e.call(0x0048_58f0, &args![RECORD_2, flags]);
    e.call(0x0048_5680, &args![this]);
}

// Typed from 005fc4d0
pub fn tes_eyes_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_30: u32 = 0x30;
    ((i32::from(e.mem.i8(this.addr() + FIELD_30))) & 1) != 0
}

// Typed from 005fc530
pub fn tes_eyes_get_offset_2(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_30: u32 = 0x30;
    const MASK: i32 = 2;
    ((i32::from(e.mem.i8(this.addr() + FIELD_30))) & MASK) == 0
}

// Typed from 005fc590
pub fn tes_eyes_get_offset_3(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_30: u32 = 0x30;
    const MASK: i32 = 4;
    ((i32::from(e.mem.i8(this.addr() + FIELD_30))) & MASK) == 0
}

// Typed from 005fc970
pub fn clear_offset(e: &mut Engine, this: Ptr, bits: u32, set: u8) {
    const FIELD_34: u32 = 0x34;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let at = this.addr() + FIELD_34;
    let flags = e.mem.u32(at);
    if set != 0 {
        e.mem.set_u32(at, flags | bits);
    } else {
        e.mem.set_u32(at, (!bits) & flags);
    }
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 005fd3d0
pub fn tesfaction_invoke_reaction(e: &mut Engine, this: Ptr, form: u32, value: u32) {
    const FIELD_24: u32 = 0x24;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 4;
    e.call(0x0048_bfc0, &args![this.addr() + FIELD_24, form, value]);
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 005fd400
pub fn tesfaction_invoke_reaction_2(e: &mut Engine, this: Ptr, form: u32, value: u32) {
    const FIELD_24: u32 = 0x24;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 4;
    e.call(0x0048_c0b0, &args![this.addr() + FIELD_24, form, value]);
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 005fd430
pub fn tesfaction_invoke_offset(e: &mut Engine, this: Ptr, form: u32, reaction: u32) {
    const FIELD_24: u32 = 0x24;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 4;
    e.call(0x0048_c220, &args![this.addr() + FIELD_24, form, reaction]);
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 005fd5c0
pub fn tesfaction_invoke_form_save_game(e: &mut Engine, this: Ptr, flags: u32) {
    const FIELD_24: u32 = 0x24;
    const MASK: u32 = 2;
    const FIELD_34: u32 = 0x34;
    const ARGUMENT: u32 = 4;
    e.call(0x0048_4c20, &args![this, flags]);
    e.call(0x0048_c400, &args![this.addr() + FIELD_24, flags]);
    if (flags & MASK) != 0 {
        e.call(0x0048_4ce0, &args![this, this.addr() + FIELD_34, ARGUMENT]);
    }
}

// Typed from 005fd610
pub fn tesfaction_invoke_form_load_game(e: &mut Engine, this: Ptr, flags: u32, second: u32) {
    const FIELD_24: u32 = 0x24;
    const MASK: u32 = 2;
    const FIELD_34: u32 = 0x34;
    const ARGUMENT: u32 = 4;
    e.call(0x0048_4c50, &args![this, flags, second]);
    e.call(0x0048_c640, &args![this.addr() + FIELD_24, flags, second]);
    if (flags & MASK) != 0 {
        e.call(0x0048_4d00, &args![this, this.addr() + FIELD_34, ARGUMENT]);
    }
}

// Typed from 005fdc50
pub fn tes_hair_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const FIELD_3C: u32 = 0x3c;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const FIELD_48: u32 = 0x48;
    const CHUNK_DATA: u32 = 0x4154_4144;
    let at = this.addr();
    e.call(0x0048_55a0, &args![this]);
    e.call(0x0048_7010, &args![at + FIELD_18]);
    e.call(0x0048_91d0, &args![at + FIELD_24, CHUNK_MODL, CHUNK_MODT]);
    e.call(0x0048_e370, &args![at + FIELD_3C, CHUNK_ICON]);
    let flags = u32::from(e.mem.u8(at + FIELD_48));
    e.call(0x0048_58f0, &args![CHUNK_DATA, flags]);
    e.call(0x0048_5680, &args![this]);
}

// Typed from 005fde80
pub fn tes_hair_update_dynamic_cast(e: &mut Engine, this: Ptr, source: u32) {
    const CAST_SOURCE: u32 = 0x0118_3028;
    const HAIR_TYPE: u32 = 0x0118_63a0;
    const FIELD_48: u32 = 0x48;
    let other = e
        .call(
            0x00ec_43fb,
            &args![source, 0u32, CAST_SOURCE, HAIR_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    e.call(0x0048_51b0, &args![this, source]);
    let flags = e.mem.u8(other + FIELD_48);
    e.mem.set_u8(this.addr() + FIELD_48, flags);
}

// Typed from 005fded0
pub fn tes_hair_test_dynamic_cast(e: &mut Engine, this: Ptr, form: u32) -> bool {
    const CAST_SOURCE: u32 = 0x0118_3028;
    const HAIR_TYPE: u32 = 0x0118_63a0;
    const FIELD_48: u32 = 0x48;
    let other = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, CAST_SOURCE, HAIR_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    if e.call(0x0048_5270, &args![this, other]).bool() {
        return true;
    }
    e.mem.i8(other + FIELD_48) != (e.mem.i8(this.addr() + FIELD_48))
}

// Typed from 005fdf40
pub fn tes_hair_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_48: u32 = 0x48;
    ((i32::from(e.mem.i8(this.addr() + FIELD_48))) & 1) != 0
}

// Typed from 005fe0f0
pub fn get_offset_15(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4C: u32 = 0x4c;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let string = this.addr() + FIELD_4C;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, string)
    )) == 0
    {
        return EMPTY_STRING;
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, string)
    )
}

// Typed from 005fe400
pub fn invoke_holder(e: &mut Engine, this: Ptr) {
    const HOLDER: u32 = 0x011c_3f2c;
    const IDLE_MANAGER: u32 = 0x011c_b6a0;
    let holder = e.mem.u32(HOLDER);
    if e.call(0x0045_16b0, &args![holder]).bool() {
        let holder = e.mem.u32(HOLDER);
        if !e.call(0x0042_26e0, &args![holder]).bool() {
            let manager = e.mem.u32(IDLE_MANAGER);
            if e.call(0x0084_3150, &args![manager]).bool()
                && e.call(0x0040_13e0, &args![this]).bool()
            {
                e.call(0x005f_f610, &args![this]);
            }
        }
    }
    let conditions = e.call(0x0043_6aa0, &args![this]).u32();
    e.call(0x0068_0fe0, &args![conditions]);
}

// Typed from 005fe470
pub fn tes_idle_form_update_dynamic_cast(e: &mut Engine, this: Ptr, source: u32) {
    const CAST_SOURCE: u32 = 0x0118_3028;
    const IDLE_FORM_TYPE: u32 = 0x0118_6a18;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    let base = this.addr();
    let other = e
        .call(
            0x00ec_43fb,
            &args![source, 0u32, CAST_SOURCE, IDLE_FORM_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    e.call(0x0048_51b0, &args![this, other]);
    let theirs = e.call(0x0043_6aa0, &args![other]).u32();
    let mine = e.call(0x0043_6aa0, &args![this]).u32();
    e.call(0x0068_0a70, &args![mine, theirs, 0u32]);
    let kept = e.call(0x005f_f200, &args![this]).u8();
    let low = e.mem.u32(other + FIELD_38);
    let high = e.mem.u32(other + FIELD_3C);
    e.mem.set_u32(base + FIELD_38, low);
    e.mem.set_u32(base + FIELD_3C, high);
    if !e.call(0x0040_77c0, &args![this]).bool() {
        e.call(0x005f_f220, &args![this, u32::from(kept)]);
    }
}

// Typed from 005fe770
pub fn update_allocate(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_40: u32 = 0x40;
    const ARGUMENT: u32 = 0x18;
    let base = this.addr();
    if e.mem.u32(base + FIELD_40) != 0 {
        return e.mem.u32(base + FIELD_40);
    }
    let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    let children = if block != 0 {
        e.call(0x0058_b3f0, &args![block]).u32()
    } else {
        0u32
    };
    e.mem.set_u32(base + FIELD_40, children);
    children
}

// Typed from 005ff160
pub fn tes_idle_form_get_idle_anim_group_section(e: &mut Engine, this: Ptr) -> u32 {
    const C_ANIM_DATA: u32 = 0x38;
    const MASK: u8 = 0x3f;
    u32::from(e.mem.u8(this.byte_add(C_ANIM_DATA).addr()) & MASK)
}

// Typed from 005ff190
pub fn tesidleform_initialize_c_anim_data(e: &mut Engine, this: Ptr, section: u32) {
    const C_ANIM_DATA: u32 = 0x38;
    const MASK: u8 = 0xc0;
    let kept = e.mem.u8(this.byte_add(C_ANIM_DATA).addr()) & MASK;
    e.mem.set_u8(this.byte_add(C_ANIM_DATA).addr(), kept);
    let value = e.mem.u8(this.byte_add(C_ANIM_DATA).addr()) | (section.to_le_bytes()[0]);
    e.mem.set_u8(this.byte_add(C_ANIM_DATA).addr(), value);
}

// Typed from 005ff220
pub fn tesidleform_set_c_anim_data(e: &mut Engine, this: Ptr, on: u32) {
    const C_ANIM_DATA: u32 = 0x38;
    const MASK: u32 = 0xff;
    const MASK_2: u8 = 0x40;
    const MASK_3: u8 = 0xbf;
    let value = e.mem.u8(this.byte_add(C_ANIM_DATA).addr());
    let value = if (on & MASK) != 0 {
        value | MASK_2
    } else {
        value & MASK_3
    };
    e.mem.set_u8(this.byte_add(C_ANIM_DATA).addr(), value);
}

// Typed from 005ff4a0
pub fn get_offset_16(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_40: u32 = 0x40;
    let children = e.mem.u32(this.addr() + FIELD_40);
    if children == 0 {
        return 0;
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, children)
    )
}

// Typed from 005ff4d0
pub fn ni_form_array_query_form_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_40: u32 = 0x40;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_IDLE_FORM: u32 = 0x0118_6a18;
    let children = e.mem.u32(this.addr() + FIELD_40);
    if children == 0 {
        return 0;
    }
    let form = e.call(0x004d_6170, &args![children, index]).u32();
    e.call(
        0x00ec_43fb,
        &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_IDLE_FORM, 0u32],
    )
    .u32()
}

// Typed from 005ff520
pub fn ni_form_array_get_index_for_form_2(e: &mut Engine, this: Ptr, form: u32) -> u32 {
    const FIELD_40: u32 = 0x40;
    let children = e.mem.u32(this.addr() + FIELD_40);
    if children == 0 {
        return u32::MAX;
    }
    e.call(0x004d_6100, &args![children, form]).u32()
}

// Typed from 005ff770
pub fn idle_data_query_range(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD_39: u32 = 0x39;
    const FIELD_3A: u32 = 0x3a;
    let low = e.mem.u8(this.addr() + FIELD_39);
    let high = e.mem.u8(this.addr() + FIELD_3A);
    if (low == 0) || (high == 0) {
        return 0;
    }
    if low == u8::MAX {
        return low;
    }
    if high > low {
        let value = e
            .call(0x0094_4460, &args![u32::from(low), u32::from(high)])
            .u32();
        return value.wrapping_sub(1).to_le_bytes()[0];
    }
    high.wrapping_sub(1)
}

// Typed from 00601000
pub fn construct_4(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const IDLE_FORM_ARRAY_VTABLE: u32 = 0x0104_a060;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    let array = this;
    e.mem.set_u32(this.addr(), IDLE_FORM_ARRAY_VTABLE);
    e.mem
        .set_u16(array.byte_add(M_US_MAX_SIZE).addr(), max_size);
    e.mem.set_u16(array.byte_add(M_US_GROW_BY).addr(), grow_by);
    e.mem.set_u16(array.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(array.byte_add(M_US_E_SIZE).addr(), 0);
    let max = e.mem.u16(array.byte_add(M_US_MAX_SIZE).addr());
    if i32::from(max) > 0 {
        let base = e.call(0x0096_afc0, &args![u32::from(max)]).u32();
        e.mem.set_u32(array.byte_add(M_P_BASE).addr(), base);
    } else {
        e.mem.set_u32(array.byte_add(M_P_BASE).addr(), 0);
    }
    this
}

// Typed from 00601100
pub fn construct_5(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const MAP_BASE_VTABLE: u32 = 0x0104_a0b0;
    const MAP_HASH_SIZE: u32 = 4;
    const MAP_COUNT: u32 = 0xc;
    const SHIFT: u32 = 2;
    const MAP_TABLE: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, MAP_BASE_VTABLE);
    e.mem.set_u32(base + MAP_HASH_SIZE, size);
    e.mem.set_u32(base + MAP_COUNT, 0);
    let bytes = e.mem.u32(base + MAP_HASH_SIZE) << SHIFT;
    let table = e.call(0x00aa_1070, &args![bytes]).u32();
    e.mem.set_u32(base + MAP_TABLE, table);
    let bytes = e.mem.u32(base + MAP_HASH_SIZE) << SHIFT;
    let table = e.mem.u32(base + MAP_TABLE);
    e.call(0x0040_3d30, &args![table, 0u32, bytes]);
    this
}

// Typed from 00601800
pub fn race_face_offset_coord_get_p_alternate_face_offset_coord(e: &mut Engine, this: Ptr) -> Ptr {
    const P_ALTERNATE_FACE_OFFSET_COORD: u32 = 0x1b4;
    const FIELD_134: u32 = 0x134;
    let alternate = Ptr::<()>::new(
        e.mem
            .u32(this.byte_add(P_ALTERNATE_FACE_OFFSET_COORD).addr()),
    );
    if alternate.is_null() {
        this.byte_add(FIELD_134)
    } else {
        alternate
    }
}

// Typed from 00601c70
pub fn add_change_set_p_cl(e: &mut Engine, this: Ptr, class: Ptr) {
    const P_CL: u32 = 0x130;
    const SLOT: u32 = 0x48;
    const CHANGE_CLASS: u32 = 0x400;
    e.mem.set_u32(this.byte_add(P_CL).addr(), class.addr());
    e.vcall(this.addr(), SLOT, &args![CHANGE_CLASS]);
}

// Typed from 00603220
pub fn tesnpc_query_strcmp(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    const COMPONENT_FULL_NAME: u32 = 0xd0;
    if first.is_null() || second.is_null() {
        return 0;
    }
    let first_form = e.mem.u32(first.addr());
    let second_form = e.mem.u32(second.addr());
    if (first_form == 0) || (second_form == 0) {
        return 0;
    }
    let second_name = e
        .call(0x0040_8da0, &args![second_form + COMPONENT_FULL_NAME])
        .u32();
    let first_name = e
        .call(0x0040_8da0, &args![first_form + COMPONENT_FULL_NAME])
        .u32();
    e.call(0x0040_8b20, &args![first_name, second_name]).i32()
}

// Typed from 00603ad0
pub fn tesnpc_get_face_coord(e: &mut Engine, this: Ptr, coord: Ptr) {
    const COMPONENT_RACE: u32 = 0x10c;
    e.call(0x0065_21f0, &args![coord]);
    let race = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this.addr() + COMPONENT_RACE)
    );
    if race == 0 {
        let default_coord = e.call(0x0065_21e0, &args![]).u32();
        e.call(0x0065_29a0, &args![default_coord, coord, 0u32, 0u32]);
    } else {
        let own_coord = e.call(0x0060_1800, &args![this]).u32();
        let sex = e.call(0x005f_0cc0, &args![this]).u32();
        let race_coord = e.call(0x005d_9fb0, &args![race, sex]).u32();
        e.call(
            0x0065_2af0,
            &args![race_coord, own_coord, coord, 0u32, 0.0f32],
        );
    }
}

// Typed from 00603f90
pub fn tesnpc_get_form_health(e: &mut Engine, this: Ptr) -> i32 {
    let health = i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, this)
        ))
        .to_ne_bytes(),
    );
    health.max(0)
}

// Typed from 006044c0
pub fn tesnpc_address_of_p_face_npc(e: &mut Engine, this: Ptr) -> Ptr {
    const P_FACE_NPC: u32 = 0x1f0;
    Ptr::<()>::new(e.mem.u32(this.byte_add(P_FACE_NPC).addr()))
}

// Typed from 00605d20
pub fn tesnpc_query_get_bool_setting_value(e: &mut Engine) -> u8 {
    const RECORD: u32 = 0x011d_5a30;
    let value = e.call(0x0040_8d60, &args![RECORD]).u32();
    e.mem.u8(value)
}

// Typed from 00605d50
pub fn tesnpc_query_get_bool_setting_value_2(e: &mut Engine) -> u8 {
    const RECORD: u32 = 0x011c_b99c;
    let value = e.call(0x0040_8d60, &args![RECORD]).u32();
    e.mem.u8(value)
}

// Typed from 006072c0
pub fn ni_pointer_query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    let inner = e.mem.u32(this.addr() + FIELD_8);
    if (inner != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, inner + FIELD_10)
        )) != 0)
    {
        let target = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, inner + FIELD_10)
        );
        e.call(0x0043_fad0, &args![target]).u32()
    } else {
        0
    }
}

// Typed from 00607310
pub fn tesnpc_get_extra_data(e: &mut Engine, node: u32) -> u32 {
    if node != 0 {
        let key = e.call(0x0060_7340, &args![]).u32();
        e.call(0x00a5_bdd0, &args![node, key]).u32()
    } else {
        0
    }
}

// Typed from 00607370
pub fn tesnpc_init_head(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_1C8: u32 = 0x1c8;
    const COMPONENT_RACE: u32 = 0x10c;
    const S_LAST_RACE_FACE_NUM: u32 = 0x1d0;
    let base = this.addr();
    e.call(0x0066_b0d0, &args![base + FIELD_1C4, 0u32]);
    e.call(0x0066_b0d0, &args![base + FIELD_1C8, 0u32]);
    if (((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_1C4)
    )) == 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_1C8)
        )) == 0))
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, base + COMPONENT_RACE)
        )) != 0)
    {
        let race = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, base + COMPONENT_RACE)
        );
        e.call(
            0x0061_3c50,
            &args![race, first, second, this, 1u32, 0u32, 0u32],
        );
        let race = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, base + COMPONENT_RACE)
        );
        let face_number = e.call(0x0060_7350, &args![Ptr::<()>::new(race)]).u16();
        e.mem
            .set_u16(this.byte_add(S_LAST_RACE_FACE_NUM).addr(), face_number);
    }
}

// Typed from 00608d80
pub fn tesnpc_test_limit(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u32 = 4;
    e.call(0x004f_8960, &args![this]).u32() == LIMIT
}

// Typed from 00608e00
pub fn tesnpc_invoke_mask(e: &mut Engine, this: Ptr, changes: u32) {
    const MASK: u32 = 0x200;
    const FIELD_114: u32 = 0x114;
    const ARGUMENT: u32 = 0xe;
    e.call(0x005f_18c0, &args![this, changes]);
    if (changes & MASK) != 0 {
        e.call(0x0048_4ce0, &args![this, this.addr() + FIELD_114, ARGUMENT]);
    }
}

// Typed from 00608e80
pub fn tesnpc_invoke_mask_2(e: &mut Engine, this: Ptr, changes: u32, extra: u32) {
    const MASK: u32 = 0x200;
    const FIELD_114: u32 = 0x114;
    const ARGUMENT: u32 = 0xe;
    e.call(0x005f_1b30, &args![this, changes, extra]);
    if (changes & MASK) != 0 {
        e.call(0x0048_4d00, &args![this, this.addr() + FIELD_114, ARGUMENT]);
    }
}

// Typed from 00609bf0
pub fn tesnpc_test_file_get_form_type(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    const I_FILE_OFFSET: u32 = 0x1e8;
    const GLOBAL: u32 = 0x0118_71f8;
    if file.is_null() || (e.mem.u32(this.byte_add(I_FILE_OFFSET).addr()) == 0) {
        return false;
    }
    if !e.call(0x0047_0c70, &args![file, 0u32, 0u32]).bool() {
        return false;
    }
    let offset = e.mem.u32(this.byte_add(I_FILE_OFFSET).addr());
    if !e.call(0x0047_23a0, &args![file, offset]).bool() {
        return false;
    }
    let record_type = e.call(0x0047_2660, &args![file]).u32();
    if record_type != u32::from(e.mem.u8(GLOBAL)) {
        return false;
    }
    let word = e.call(0x008d_8ac0, &args![file]).u32();
    word == (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    ))
}

// Typed from 0060b370
pub fn tesnpc_construct(e: &mut Engine, this: Ptr, out: Ptr, row: u32) -> Ptr {
    const NCOLS: u32 = 0x1c;
    const STRIDE: u32 = 4;
    let columns = e.mem.u32(this.byte_add(NCOLS).addr());
    let data = e.call(0x0065_78b0, &args![this, 0u32]).u32();
    let row_start = data.wrapping_add(
        row.wrapping_mul(e.mem.u32(this.byte_add(NCOLS).addr()))
            .wrapping_mul(STRIDE),
    );
    e.call(0x004b_0680, &args![out, row_start, columns]);
    out
}

// Typed from 0060b3b0
pub fn tesnpc_invoke_vector_element_address(e: &mut Engine, this: Ptr) {
    const NROWS: u32 = 0x18;
    const NCOLS: u32 = 0x1c;
    const STRIDE: u32 = 4;
    let size = e
        .mem
        .u32(this.byte_add(NROWS).addr())
        .wrapping_mul(e.mem.u32(this.byte_add(NCOLS).addr()))
        .wrapping_mul(STRIDE);
    let data = e.call(0x0065_78b0, &args![this, 0u32]).u32();
    e.call(0x0040_3d30, &args![data, 0u32, size]);
}

// Typed from 0060b860
pub fn tesnpc_get_first(e: &mut Engine, this: Ptr) -> u32 {
    const FIRST: u32 = 0xc;
    const END_OF_STORAGE: u32 = 0x14;
    const SHIFT: i32 = 2;
    if e.mem.u32(this.byte_add(FIRST).addr()) == 0 {
        0
    } else {
        u32::from_ne_bytes(
            (i32::from_ne_bytes(
                e.mem
                    .u32(this.byte_add(END_OF_STORAGE).addr())
                    .wrapping_sub(e.mem.u32(this.byte_add(FIRST).addr()))
                    .to_ne_bytes(),
            ) >> SHIFT)
                .to_ne_bytes(),
        )
    }
}

// Typed from 0060b980
pub fn tesnpc_get(e: &mut Engine, this: Ptr) -> u32 {
    let proxy = e.mem.u32(this.addr());
    if proxy == 0 {
        0
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, proxy)
        )
    }
}

// Typed from 0060bd20
pub fn tesnpc_construct_2(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const VTABLE_NI_T_ARRAY: u32 = 0x0104_aae0;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE_NI_T_ARRAY);
    e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
    e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
    if max_size != 0 {
        let buffer = e.call(0x0096_afc0, &args![u32::from(max_size)]).u32();
        e.mem.set_u32(this.byte_add(M_P_BASE).addr(), buffer);
    } else {
        e.mem.set_u32(this.byte_add(M_P_BASE).addr(), 0);
    }
    this
}

// Typed from 0060bd90
pub fn tesnpc_query_array_grow(e: &mut Engine, this: Ptr, index: u32, value: u32) -> u32 {
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    if index >= u32::from(e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr())) {
        let new_size = u32::from(e.mem.u16(this.byte_add(M_US_GROW_BY).addr())).wrapping_add(index);
        e.call(0x0060_bef0, &args![this, new_size]);
    }
    e.call(0x0060_c120, &args![this, index, value]);
    index
}

// Typed from 0060d8d0
pub fn test_quest_flags_2(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x10;
    let flags = e.call(0x005a_8080, &args![this]).u32();
    (e.mem.u8(flags) & MASK) != 0
}

// Typed from 0060e680
pub fn set_offset(e: &mut Engine, this: Ptr, bits: u32) {
    const FIELD_54: u32 = 0x54;
    let word = e.mem.u32(this.addr() + FIELD_54);
    e.mem.set_u32(this.addr() + FIELD_54, word | bits);
}

// Typed from 006130c0
pub fn tesrace_get_stride(_e: &mut Engine, this: Ptr, index: i32) -> Ptr {
    const STRIDE: u32 = 2;
    const STEP: u32 = 0x50;
    Ptr::<()>::new(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(STEP),
    )
}

// Typed from 006131a0
pub fn tesrace_get_stride_2(_e: &mut Engine, this: Ptr, sex: i32) -> Ptr {
    const STRIDE: u32 = 0x18;
    const STEP: u32 = 0x3c8;
    Ptr::<()>::new(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(sex.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(STEP),
    )
}

// Typed from 006151d0
pub fn query_record(e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x011d_5a50;
    let at = e.call(0x0043_d4d0, &args![RECORD]).u32();
    e.mem.u32(at)
}

// Typed from 00616470
pub fn tes_reputation_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const FIELD_30: u32 = 0x30;
    const CHUNK_MICO: u32 = 0x4f43_494d;
    const FIELD_40: u32 = 0x40;
    const ARGUMENT: u32 = 4;
    let base = this.addr();
    e.call(0x0048_55a0, &args![this]);
    e.call(0x0048_7010, &args![base + FIELD_18]);
    e.call(0x0048_e370, &args![base + FIELD_24, CHUNK_ICON]);
    e.call(0x0047_a240, &args![base + FIELD_30, CHUNK_MICO]);
    if (e.call(0x0040_1500, &args![]).u32().to_le_bytes()[0]) != 0 {
        e.call(0x0050_3210, &args![base + FIELD_40]);
    }
    e.call(0x0048_5e20, &args![this, base + FIELD_40, ARGUMENT]);
    if (e.call(0x0040_1500, &args![]).u32().to_le_bytes()[0]) != 0 {
        e.call(0x0050_3210, &args![base + FIELD_40]);
    }
    e.call(0x0048_5680, &args![this]);
}

// Typed from 006166e0
pub fn tesreputation_query_string_length(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_24: u32 = 0x24;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let icon = this.addr() + FIELD_24;
    if e.call(0x0048_cee0, &args![icon]).u32() != 0 {
        e.call(0x0040_8da0, &args![icon]).u32()
    } else {
        EMPTY_STRING
    }
}

// Typed from 00616c20
pub fn invoke_setting_value(e: &mut Engine, this: Ptr, large: u8) {
    const RECORD: u32 = 0x011c_baf8;
    const RECORD_2: u32 = 0x011c_bb1c;
    let setting = if large != 0 { RECORD } else { RECORD_2 };
    let at = e.call(0x0040_3e20, &args![setting]).u32();
    let amount = engine_core::x87::x87_quiet_bits(e.mem.u32(at));
    e.call(0x0061_5730, &args![this, 0u32, amount]);
}

// Typed from 00616de0
pub fn tes_response_get_response_text(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_18: u32 = 0x18;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let text = this.addr() + FIELD_18;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, text)
    )) == 0
    {
        EMPTY_STRING
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, text)
        )
    }
}

// Typed from 00617270
pub fn tes_race_form_get_form_race(e: &mut Engine, form: u32) -> u32 {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TES_RACE_FORM_TYPE: u32 = 0x0118_6bc0;
    let race_form = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TES_FORM_TYPE, TES_RACE_FORM_TYPE, 0u32],
        )
        .u32();
    if race_form != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, race_form)
        )
    } else {
        0
    }
}

// Typed from 00619410
pub fn testopic_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_25: u32 = 0x25;
    const MASK: i32 = 2;
    ((i32::from(e.mem.i8(this.addr() + FIELD_25))) & MASK) != 0
}

// Typed from 0061aed0
pub fn testopic_get_offset_2(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_25: u32 = 0x25;
    const MASK: i32 = 0x20;
    ((i32::from(e.mem.i8(this.addr() + FIELD_25))) & MASK) != 0
}

// Typed from 0061aef0
pub fn testopic_get_offset_3(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_26: u32 = 0x26;
    ((i32::from(e.mem.i8(this.addr() + FIELD_26))) & 1) != 0
}

// Typed from 0061af10
pub fn testopic_test_byte_3_c_address(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 4;
    let at = e.call(0x005a_8080, &args![this]).u32();
    (e.mem.u8(at) & MASK) != 0
}

// Typed from 0061b9f0
pub fn testopic_get_offset_4(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_24: u32 = 0x24;
    i32::from(e.mem.i8(this.addr() + FIELD_24))
}

// Typed from 0061c120
pub fn construct_6(e: &mut Engine, this: Ptr, maximum: u32, grow_by: u32) -> Ptr {
    const TOPIC_INFO_ARRAY_VTABLE: u32 = 0x0104_d448;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base, TOPIC_INFO_ARRAY_VTABLE);
    e.mem.set_u32(base + FIELD_8, maximum);
    e.mem.set_u32(base + FIELD_14, grow_by);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, 0);
    let maximum = e.mem.u32(base + FIELD_8);
    if maximum == 0 {
        e.mem.set_u32(base + FIELD_4, 0);
    } else {
        let storage = e.call(0x0096_afc0, &args![maximum]).u32();
        e.mem.set_u32(base + FIELD_4, storage);
    }
    this
}

// Typed from 0061cdc0
pub fn testopicinfo_set_step(e: &mut Engine, this: Ptr, set: u8) {
    const STEP: u32 = 0x25;
    const MASK: u8 = 2;
    const MASK_2: u8 = 0xfd;
    let at = this.addr().wrapping_add(STEP);
    let flags = e.mem.u8(at);
    let flags = if set != 0 {
        flags | MASK
    } else {
        flags & MASK_2
    };
    e.mem.set_u8(at, flags);
}

// Typed from 0061dad0
pub fn testopicinfo_load_game(e: &mut Engine, this: Ptr, flags: u32, word: u32) {
    const MASK: u32 = 0x8000_0000;
    const STEP: u32 = 0x22;
    e.call(0x0048_4c50, &args![this, flags, word]);
    if (flags & MASK) != 0 {
        e.mem.set_u8(this.addr().wrapping_add(STEP), 1);
    }
}

// Typed from 0061db00
pub fn testopicinfo_update_form_4534_f0(e: &mut Engine, this: Ptr, flags: u32) {
    const MASK: u32 = 0x8000_0000;
    const STEP: u32 = 0x22;
    e.call(0x0045_34f0, &args![this, flags]);
    if (flags & MASK) != 0 {
        e.mem.set_u8(this.addr().wrapping_add(STEP), 0);
    }
}

// Typed from 0061e720
pub fn testopicinfo_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_26: u32 = 0x26;
    const MASK: u8 = 0x10;
    const MASK_2: u8 = 0x20;
    const VALUE: u32 = 3;
    const VALUE_2: u32 = 2;
    let flags = e.mem.u8(this.addr() + FIELD_26);
    if (flags & MASK) != 0 {
        return 1;
    }
    if (flags & MASK_2) != 0 {
        VALUE
    } else {
        VALUE_2
    }
}

// Typed from 00645320
pub fn combatformulas_clear_weapon_flags(e: &mut Engine, this: Ptr, set: bool) {
    const WEAPON_FLAGS: u32 = 0x100;
    const MASK: u8 = 2;
    const VALUE: u8 = 2;
    let flags = e.mem.u8(this.addr() + WEAPON_FLAGS);
    let flags = if set { flags | MASK } else { flags & (!VALUE) };
    e.mem.set_u8(this.addr() + WEAPON_FLAGS, flags);
}

// Typed from 00647b70
pub fn object_get_3(_e: &mut Engine, first: i32, second: i32) -> i32 {
    if first > second {
        first
    } else {
        second
    }
}

// Typed from 006708b0
pub fn tes_package_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_TES_PACKAGE: u32 = 0x0106_847c;
    const GLOBAL: u32 = 0x011c_3f2c;
    const FIELD_7C: u32 = 0x7c;
    const GLOBAL_2: u32 = 0x011d_df38;
    const LIMIT: u32 = 0x15;
    const LIMIT_2: u32 = 0x17;
    const OBJECT: u32 = 0x011e_0e80;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_40: u32 = 0x40;
    const FIELD_38: u32 = 0x38;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_TES_PACKAGE);
    let first = e.mem.u32(GLOBAL);
    if !e.call(0x0042_26e0, &args![first]).bool() {
        let count = e.mem.u32(base + FIELD_7C);
        e.mem.set_u32(base + FIELD_7C, count.wrapping_add(1));
        let second = e.mem.u32(GLOBAL_2);
        if (e.call(0x0042_ce10, &args![second]).bool()
            || (e.call(0x0041_ca90, &args![base]).u32() == LIMIT))
            || (e.call(0x0041_ca90, &args![base]).u32() == LIMIT_2)
        {
            e.call(0x0097_0810, &args![OBJECT, base]);
        }
        let count = e.mem.u32(base + FIELD_7C);
        e.mem.set_u32(base + FIELD_7C, count.wrapping_sub(1));
    }
    e.call(0x0067_4d70, &args![base, 0u32]);
    e.call(0x0067_0a50, &args![base]);
    e.call(0x0067_da80, &args![base + FIELD_6C]);
    e.call(0x0067_da80, &args![base + FIELD_5C]);
    e.call(0x0067_da80, &args![base + FIELD_4C]);
    e.call(0x0068_08b0, &args![base + FIELD_40]);
    e.call(0x0048_3710, &args![base + FIELD_38]);
    e.call(0x0048_3630, &args![base]);
}

// Typed from 0067adc0
pub fn packagedataambush_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0106_8860;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), RECORD);
    let location = e.mem.u32(this.addr() + FIELD_4);
    if location != 0 {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    e.call(0x0067_ad70, &args![this]);
}

// Typed from 0067afc0
pub fn tes_ambush_package_data_save(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x4d41_4b50;
    const FIELD_4: u32 = 4;
    const RECORD_2: u32 = 0x3244_4c50;
    e.call(0x0048_56d0, &args![RECORD]);
    let location = e.mem.u32(this.addr() + FIELD_4);
    if location != 0 {
        e.call(0x0067_f6c0, &args![location, RECORD_2]);
    }
}

// Typed from 0067b280
pub fn packagedatadialogue_destruct(e: &mut Engine, this: Ptr) {
    const DIALOGUE_PACKAGE_DATA_VTABLE: u32 = 0x0106_88ac;
    const P_TARGET_LOCATION: u32 = 0xc;
    e.mem.set_u32(this.addr(), DIALOGUE_PACKAGE_DATA_VTABLE);
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr()));
    if !location.is_null() {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    e.call(0x0067_ad70, &args![this]);
}

// Typed from 0067b920
pub fn tes_dialogue_package_data_init_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    const P_TARGET_LOCATION: u32 = 0xc;
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr()));
    if !location.is_null() {
        e.call(0x0067_fc50, &args![location, argument]);
    }
}

// Typed from 0067b9b0
pub fn packagedataeat_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0106_8938;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), RECORD);
    let location = e.mem.u32(this.addr() + FIELD_4);
    if location != 0 {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    e.call(0x0067_ad70, &args![this]);
}

// Typed from 0067bbb0
pub fn tes_eat_package_data_save(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x4445_4b50;
    const FIELD_4: u32 = 4;
    const RECORD_2: u32 = 0x3244_4c50;
    e.call(0x0048_56d0, &args![RECORD]);
    let location = e.mem.u32(this.addr() + FIELD_4);
    if location != 0 {
        e.call(0x0067_f6c0, &args![location, RECORD_2]);
    }
}

// Typed from 0067bca0
pub fn tes_package_data_destruct(e: &mut Engine, this: Ptr) {
    const TES_ESCORT_PACKAGE_DATA_VTABLE: u32 = 0x0106_8960;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), TES_ESCORT_PACKAGE_DATA_VTABLE);
    let location = e.mem.u32(this.addr() + FIELD_4);
    if location != 0 {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    e.call(0x0067_ad70, &args![this]);
}

// Typed from 0067bfa0
pub fn tes_use_item_package_data_init_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    const P_SEARCH_LOCATION: u32 = 4;
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_SEARCH_LOCATION).addr()));
    if !location.is_null() {
        e.call(0x0067_fc50, &args![location, argument]);
    }
}

// Typed from 0067c040
pub fn packagedatafollow_construct(e: &mut Engine, this: Ptr, trigger_radius: f32) -> Ptr {
    const FOLLOW_PACKAGE_DATA_VTABLE: u32 = 0x0106_8988;
    const F_TRIGGER_RADIUS: u32 = 8;
    const P_START_LOCATION: u32 = 4;
    e.call(0x0067_ad20, &args![this]);
    e.mem.set_u32(this.addr(), FOLLOW_PACKAGE_DATA_VTABLE);
    e.mem.set_f32(
        this.byte_add(F_TRIGGER_RADIUS).addr(),
        engine_core::x87::x87_quiet(trigger_radius),
    );
    e.mem.set_u32(
        this.byte_add(P_START_LOCATION).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    this
}

// Typed from 0067c080
pub fn packagedatafollow_destruct(e: &mut Engine, this: Ptr) {
    const FOLLOW_PACKAGE_DATA_VTABLE: u32 = 0x0106_8988;
    const P_START_LOCATION: u32 = 4;
    e.mem.set_u32(this.addr(), FOLLOW_PACKAGE_DATA_VTABLE);
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_START_LOCATION).addr()));
    if !location.is_null() {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    e.call(0x0067_ad70, &args![this]);
}

// Typed from 0067c690
pub fn packagedatapatrol_initialize(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(source.addr()));
    e.mem.set_u32(this.addr(), value);
    e.call(0x0067_da40, &args![this.addr() + FIELD_4]);
    this
}

// Typed from 0067c6f0
pub fn packagedatapatrol_update_action_assign(e: &mut Engine, this: Ptr, other: u32) {
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(other));
    e.mem.set_u32(this.addr(), value);
    e.call(
        0x0067_dad0,
        &args![this.addr() + FIELD_4, other.wrapping_add(STEP)],
    );
}

// Typed from 0067c7d0
pub fn packagedatauseitem_destruct(e: &mut Engine, this: Ptr) {
    const USE_ITEM_PACKAGE_DATA_VTABLE: u32 = 0x0106_8a0c;
    const P_SEARCH_LOCATION: u32 = 4;
    e.mem.set_u32(this.addr(), USE_ITEM_PACKAGE_DATA_VTABLE);
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_SEARCH_LOCATION).addr()));
    if !location.is_null() {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    e.call(0x0067_ad70, &args![this]);
}

// Typed from 0067c9d0
pub fn tes_use_item_package_data_save(e: &mut Engine, this: Ptr) {
    const CHUNK_USE_ITEM_DATA: u32 = 0x4449_5550;
    const P_SEARCH_LOCATION: u32 = 4;
    const CHUNK_SEARCH_LOCATION: u32 = 0x3244_4c50;
    e.call(0x0048_56d0, &args![CHUNK_USE_ITEM_DATA]);
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_SEARCH_LOCATION).addr()));
    if !location.is_null() {
        e.call(0x0067_f6c0, &args![location, CHUNK_SEARCH_LOCATION]);
    }
}

// Typed from 0067caa0
pub fn tes_use_weapon_package_data_tes_use_weapon_package_data(e: &mut Engine, this: Ptr) -> Ptr {
    const USE_WEAPON_DATA_VTABLE: u32 = 0x0106_8a64;
    const P_ATTACK_TARGET: u32 = 4;
    const P_TARGET_LOCATION: u32 = 8;
    const P_WEAPON: u32 = 0x20;
    const B_ALWAYS_HIT: u32 = 0xc;
    const B_DO_NO_DAMAGE: u32 = 0xd;
    const B_CROUCH: u32 = 0xe;
    const B_HOLD_FIRE: u32 = 0xf;
    const B_VOLLEY_FIRE: u32 = 0x10;
    const B_REPEAT_FIRE: u32 = 0x11;
    const S_BURST_COUNT: u32 = 0x12;
    const S_VOLLEY_SHOTS_MIN: u32 = 0x14;
    const S_VOLLEY_SHOTS_MAX: u32 = 0x16;
    const VALUE: u16 = 6;
    const F_VOLLEY_WAIT_MIN: u32 = 0x18;
    const DEFAULT_VOLLEY_WAIT_MAX: u32 = 0x0101_62c0;
    const F_VOLLEY_WAIT_MAX: u32 = 0x1c;
    e.call(0x0067_ad20, &args![this]);
    e.mem.set_u32(this.addr(), USE_WEAPON_DATA_VTABLE);
    e.mem.set_u32(this.byte_add(P_ATTACK_TARGET).addr(), 0);
    e.mem.set_u32(this.byte_add(P_TARGET_LOCATION).addr(), 0);
    e.mem.set_u32(this.byte_add(P_WEAPON).addr(), 0);
    e.mem.set_u8(this.byte_add(B_ALWAYS_HIT).addr(), 0);
    e.mem.set_u8(this.byte_add(B_DO_NO_DAMAGE).addr(), 0);
    e.mem.set_u8(this.byte_add(B_CROUCH).addr(), 1);
    e.mem.set_u8(this.byte_add(B_HOLD_FIRE).addr(), 1);
    e.mem.set_u8(this.byte_add(B_VOLLEY_FIRE).addr(), 0);
    e.mem.set_u8(this.byte_add(B_REPEAT_FIRE).addr(), 0);
    e.mem.set_u16(this.byte_add(S_BURST_COUNT).addr(), 1);
    e.mem.set_u16(this.byte_add(S_VOLLEY_SHOTS_MIN).addr(), 1);
    e.mem
        .set_u16(this.byte_add(S_VOLLEY_SHOTS_MAX).addr(), VALUE);
    e.mem
        .set_u32(this.byte_add(F_VOLLEY_WAIT_MIN).addr(), 1.0f32.to_bits());
    let wait_max = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_VOLLEY_WAIT_MAX));
    e.mem
        .set_u32(this.byte_add(F_VOLLEY_WAIT_MAX).addr(), wait_max);
    this
}

// Typed from 0067ccd0
pub fn tes_use_weapon_package_data_destructor(e: &mut Engine, this: Ptr) {
    const USE_WEAPON_DATA_VTABLE: u32 = 0x0106_8a64;
    const P_ATTACK_TARGET: u32 = 4;
    const P_TARGET_LOCATION: u32 = 8;
    e.mem.set_u32(this.addr(), USE_WEAPON_DATA_VTABLE);
    let target = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
    if target != 0 {
        e.call(0x007b_3fa0, &args![target, 1u32]);
    }
    e.mem.set_u32(this.byte_add(P_ATTACK_TARGET).addr(), 0);
    let location = e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr());
    if location != 0 {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    e.mem.set_u32(this.byte_add(P_TARGET_LOCATION).addr(), 0);
    e.call(0x0067_ad70, &args![this]);
}

// Typed from 0067d8b0
pub fn tes_use_weapon_package_data_init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const P_ATTACK_TARGET: u32 = 4;
    const P_TARGET_LOCATION: u32 = 8;
    let target = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
    if target != 0 {
        e.call(0x0068_0830, &args![target, buffer]);
    }
    let location = e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr());
    if location != 0 {
        e.call(0x0067_fc50, &args![location, buffer]);
    }
}

// Typed from 0067d8f0
pub fn actor_package_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const USE_WEAPON_ACTOR_DATA_VTABLE: u32 = 0x0106_8a88;
    const P_ATTACK_TARGET: u32 = 4;
    e.call(0x0067_d920, &args![this]);
    e.mem.set_u32(this.addr(), USE_WEAPON_ACTOR_DATA_VTABLE);
    e.mem.set_u32(this.byte_add(P_ATTACK_TARGET).addr(), 0);
    this
}

// Typed from 0067d940
pub fn packagedatauseweapon_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0067_d970, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0067d9e0
pub fn use_weapon_actor_package_data_handle_deleted_reference(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
) {
    const P_ATTACK_TARGET: u32 = 4;
    let target = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
    let kept = if target == reference { 0u32 } else { target };
    e.mem.set_u32(this.byte_add(P_ATTACK_TARGET).addr(), kept);
}

// Typed from 0067dbf0
pub fn package_event_action_compare(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const P_TOPIC: u32 = 8;
    const P_RESULT_SCRIPT: u32 = 4;
    if e.mem.u32(this.addr())
        != (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, other)
        ))
    {
        return true;
    }
    if e.mem.u32(this.byte_add(P_TOPIC).addr())
        != (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, other)
        ))
    {
        return true;
    }
    if (e.mem.u32(this.byte_add(P_RESULT_SCRIPT).addr()) == 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, other)
        )) == 0)
    {
        return false;
    }
    if (e.mem.u32(this.byte_add(P_RESULT_SCRIPT).addr()) == 0)
        || ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, other)
        )) == 0)
    {
        return true;
    }
    let theirs = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, other)
    );
    let mine = e.mem.u32(this.byte_add(P_RESULT_SCRIPT).addr());
    e.call(0x005a_b240, &args![mine, theirs]).bool()
}

// Typed from 0067dc80
pub fn package_event_action_save(e: &mut Engine, this: Ptr, kind: u32) {
    const CHUNK_INAM: u32 = 0x4d41_4e49;
    const P_TOPIC: u32 = 8;
    const P_RESULT_SCRIPT: u32 = 4;
    const CHUNK_TNAM: u32 = 0x4d41_4e54;
    e.call(0x0048_56d0, &args![kind]);
    let idle = e.mem.u32(this.addr());
    let idle_id = if idle != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, idle)
        )
    } else {
        0u32
    };
    e.call(0x0048_5910, &args![CHUNK_INAM, idle_id]);
    let topic = e.mem.u32(this.byte_add(P_TOPIC).addr());
    let topic_id = if topic != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, topic)
        )
    } else {
        0u32
    };
    let script = e.mem.u32(this.byte_add(P_RESULT_SCRIPT).addr());
    if script != 0 {
        e.call(0x005a_be00, &args![script]);
    }
    e.call(0x0048_5910, &args![CHUNK_TNAM, topic_id]);
}

// Typed from 0067f110
pub fn packagelocation_clear_i_rad(e: &mut Engine, this: Ptr) {
    const I_RAD: u32 = 4;
    const P_OBJECT: u32 = 8;
    e.mem.set_i8(this.addr(), -1);
    e.mem.set_u32(this.byte_add(I_RAD).addr(), 0);
    e.mem
        .set_u32(this.byte_add(P_OBJECT).addr(), (Ptr::<()>::NULL).addr());
}

// Typed from 0067f1c0
pub fn packagelocation_get_i_rad(e: &mut Engine, this: Ptr) -> u32 {
    const I_RAD: u32 = 4;
    let location_type = e.mem.i8(this.addr());
    if (location_type == (-1)) || (location_type == 1) {
        0
    } else {
        e.mem.u32(this.byte_add(I_RAD).addr())
    }
}

// Typed from 0067f1f0
pub fn packagelocation_clear_i_rad_2(e: &mut Engine, this: Ptr, radius: u32) {
    const I_RAD: u32 = 4;
    let location_type = e.mem.i8(this.addr());
    if (location_type != (-1)) && (location_type != 1) {
        e.mem.set_u32(this.byte_add(I_RAD).addr(), radius);
    }
}

// Typed from 0067f3e0
pub fn package_location_get_loc_cell(e: &mut Engine, this: Ptr) -> Ptr {
    const P_CELL: u32 = 8;
    if i32::from(e.mem.i8(this.addr())) == 1 {
        Ptr::<()>::new(e.mem.u32(this.byte_add(P_CELL).addr()))
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 0067f430
pub fn package_location_get_loc_object(e: &mut Engine, this: Ptr) -> Ptr {
    const LOC_TYPE_OBJECT: i32 = 4;
    const P_OBJECT: u32 = 8;
    if i32::from(e.mem.i8(this.addr())) == LOC_TYPE_OBJECT {
        Ptr::<()>::new(e.mem.u32(this.byte_add(P_OBJECT).addr()))
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 0067f480
pub fn package_location_get_loc_object_type(e: &mut Engine, this: Ptr) -> u32 {
    const LOC_TYPE_OBJECT_TYPE: i32 = 5;
    const E_OBJ_TYPE: u32 = 8;
    if i32::from(e.mem.i8(this.addr())) == LOC_TYPE_OBJECT_TYPE {
        e.mem.u32(this.byte_add(E_OBJ_TYPE).addr())
    } else {
        0
    }
}

// Typed from 00854e40
pub fn tessaveloadgame_add_flags(e: &mut Engine, this: Ptr, flags: u32) {
    const P_BUFFER: u32 = 4;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_BUFFER).addr()))).is_null() {
        let current = e.mem.u32(this.addr());
        e.mem.set_u32(this.addr(), current | flags);
    }
}

// Typed from 00854e70
pub fn tessaveloadgame_remove_flags(e: &mut Engine, this: Ptr, flags: u32) {
    const P_BUFFER: u32 = 4;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_BUFFER).addr()))).is_null() {
        let current = e.mem.u32(this.addr());
        e.mem.set_u32(this.addr(), (!flags) & current);
    }
}

// Typed from 00855660
pub fn tessaveloadgame_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    const HASH_SIZE: u32 = 0x25;
    const ARGUMENT_2: u32 = 8;
    const P_EXTRA_STATS: u32 = 4;
    let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
    let stats_map = if block != 0 {
        e.call(0x0086_3420, &args![block, HASH_SIZE]).ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    e.mem.set_u32(this.addr(), stats_map.addr());
    let block = e.call(0x0040_1000, &args![ARGUMENT_2]).u32();
    let extra_stats = if block != 0 {
        e.call(0x0096_a2d0, &args![block]).ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    e.mem
        .set_u32(this.byte_add(P_EXTRA_STATS).addr(), extra_stats.addr());
    this
}

// Typed from 00855b60
pub fn tessaveloadgame_get_i_size(e: &mut Engine, a: Ptr, b: Ptr) -> i32 {
    const I_SIZE: u32 = 0xa;
    let size_a = i32::from(e.mem.u16(a.byte_add(I_SIZE).addr()));
    let size_b = i32::from(e.mem.u16(b.byte_add(I_SIZE).addr()));
    if size_a > size_b {
        -1
    } else {
        i32::from((size_a < size_b))
    }
}

// Typed from 008572f0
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
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.byte_add(FIELD_10))
    );
    this
}

// Typed from 00857bd0
pub fn tessaveloadgame_set_m_p_buffer(e: &mut Engine, this: Ptr, count: u32) {
    const M_P_BUFFER: u32 = 0x14;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    e.mem.set_u32(
        this.byte_add(M_P_BUFFER).addr(),
        (Ptr::<()>::new(buffer.addr().wrapping_add(count))).addr(),
    );
}

// Typed from 0085f810
pub fn tessaveloadgame_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_88: u32 = 0x88;
    const FIELD_28: u32 = 0x28;
    let held = e.mem.u32(this.addr() + FIELD_88);
    if held == 0 {
        0
    } else {
        e.mem.u32(held + FIELD_28)
    }
}

// Typed from 00863c90
pub fn ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_is_keys_equal(
    _e: &mut Engine,
    _this: Ptr,
    first: u8,
    second: u8,
) -> bool {
    first == second
}

// Typed from 0096afc0
pub fn allocate_words(e: &mut Engine, count: u32) -> Ptr {
    const STEP: u32 = 2;
    e.call(0x00aa_1070, &args![count.wrapping_shl(STEP)])
        .ptr::<()>()
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0040_1400,
            bgs_dehydration_stage_invoke_dynamic_cast(Ptr, Ptr)
        ),
        entry!(0x0040_1480, bgs_dehydration_stage_test_dynamic_cast(Ptr, Ptr) -> bool),
        entry!(0x0040_e980, initialize_offset(Ptr, Ptr)),
        entry!(0x0040_ecd0, bs_extra_data_destruct(Ptr, u32) -> Ptr),
        entry!(0x0043_8c10, invoke_add_chunk_byte(Ptr)),
        entry!(0x0043_8f30, get_offset(Ptr) -> u32),
        entry!(0x0044_fac0, object_get(Ptr, u32) -> u32),
        entry!(0x0046_0160, tesdatahandler_initialize_globals_flag()),
        entry!(0x0046_0190, tesdatahandler_initialize_globals_flag_2()),
        entry!(0x0046_01d0, tes_data_handler_load_form(Ptr, Ptr) -> u8),
        entry!(0x0046_0270, tes_data_handler_save_form(Ptr, Ptr, u8) -> u8),
        entry!(0x0046_1580, tesdatahandler_get_offset(Ptr, u32) -> bool),
        entry!(0x0046_16c0, tes_data_handler_get_sound_ov2(Ptr, Ptr) -> Ptr),
        entry!(
            0x0046_1930,
            tesdatahandler_call_member_addon_node_get_index(Ptr, Ptr)
        ),
        entry!(0x0046_2e10, tesdatahandler_clear(Ptr, u8, bool) -> u8),
        entry!(0x0046_9760, tesdatahandler_test_form_by_id(Ptr, u32) -> bool),
        entry!(0x0046_97a0, tesdatahandler_initialize_i_next_id(Ptr)),
        entry!(0x0046_a010, tesdatahandler_clear_offset(Ptr, u8)),
        entry!(
            0x0046_a330,
            tesdatahandler_invoke_warnings_file_name(Ptr, u32)
        ),
        entry!(
            0x0046_e8e0,
            tesdatahandler_invoke_texture_info(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(0x0046_faf0, tes_data_handler_clear_barter_container(Ptr)),
        entry!(
            0x0046_fb20,
            tesdatahandler_invoke_inventory_changes_clear_all(Ptr)
        ),
        entry!(0x0046_fdd0, tesdatahandler_get_offset_2(Ptr, u32) -> bool),
        entry!(0x0046_fe90, tesdatahandler_get(Ptr, u8) -> bool),
        entry!(0x0047_1110, tesfile_set_file_header_info(Ptr, f32)),
        entry!(0x0047_20a0, tesfile_get_offset(Ptr) -> u32),
        entry!(0x0047_2100, tesfile_address_of_m_currentform(Ptr) -> bool),
        entry!(0x0047_24c0, tesfile_query_form_header_size(Ptr) -> u32),
        entry!(0x0047_31c0, tesfile_set_m_flags(Ptr, u32)),
        entry!(0x0047_3210, tesfile_initialize_file_header_info(Ptr, u8)),
        entry!(0x0047_3930, tesfile_query_decompress_current_form(Ptr) -> u32),
        entry!(0x0047_3960, tesfile_clear(Ptr)),
        entry!(0x0047_3ce0, tesfile_set_default_buffer_size(Ptr, u32)),
        entry!(0x0047_4880, tesfile_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0047_5310, destruct(Ptr)),
        entry!(0x0047_6c00, bgsdestructibleobjectform_initialize_globals() -> Ptr),
        entry!(
            0x0047_78a0,
            bgsdestructibleobjectform_invoke_queued_file_assign(Ptr)
        ),
        entry!(
            0x0047_7ce0,
            bgs_destructible_object_form_set_self_damage(Ptr, u32)
        ),
        entry!(
            0x0047_8570,
            bgsdestructibleobjectform_update_operator_new(Ptr)
        ),
        entry!(0x0047_91f0, bgsdestructibleobjectform_construct(Ptr, u32) -> Ptr),
        entry!(0x0047_a240, bgs_message_icon_save(Ptr, u32)),
        entry!(0x0047_aaf0, bgsopencloseform_initialize_offset(Ptr, u8)),
        entry!(0x0047_b4d0, get_step(Ptr, u16) -> bool),
        entry!(0x0047_b560, bgs_pickup_putdown_sounds_save(Ptr)),
        entry!(0x0047_b8a0, bgs_repair_item_list_save(Ptr)),
        entry!(0x0047_bd70, tes_enchantable_form_save(Ptr)),
        entry!(
            0x0047_bdd0,
            bgs_touch_spell_form_invoke_rt_dynamic_cast(Ptr, Ptr)
        ),
        entry!(0x0047_be30, bgs_touch_spell_form_test_rt_dynamic_cast(Ptr, Ptr) -> bool),
        entry!(0x0047_fd90, tes_animation_has_kf_files(Ptr) -> bool),
        entry!(0x0047_fe30, tes_attack_damage_form_copy_component(Ptr, Ptr)),
        entry!(0x0047_fe80, tes_attack_damage_form_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0047_fef0, tesattackdamageform_query_dynamic_cast(Ptr) -> u32),
        entry!(0x0048_0ad0, tesbipedmodelform_get_offset(Ptr, Ptr) -> bool),
        entry!(0x0048_0d50, tesbipedmodelform_clear_offset(Ptr, bool)),
        entry!(0x0048_1760, tescontainer_destruct(Ptr, u32) -> Ptr),
        entry!(0x0048_1f10, tes_container_is_gold(Ptr) -> bool),
        entry!(0x0048_2720, tes_full_name_get_full_name(Ptr) -> Ptr),
        entry!(0x0048_2d50, tes_description_load_description_data(Ptr, Ptr)),
        entry!(0x0048_2d80, tes_description_copy_component(Ptr, Ptr)),
        entry!(0x0048_3100, tes_enchantable_form_copy_component(Ptr, Ptr)),
        entry!(0x0048_3190, tes_enchantable_form_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0048_6fa0, construct_bucket_map(Ptr, u32) -> Ptr),
        entry!(0x0048_7010, tes_full_name_save(Ptr)),
        entry!(0x0048_7240, tes_health_form_copy_component(Ptr, Ptr)),
        entry!(0x0048_7290, tes_health_form_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0048_73d0, tes_health_form_get_form_health(Ptr) -> u32),
        entry!(0x0048_9040, tes_model_initialize_data_component(Ptr)),
        entry!(0x0048_9240, tes_model_save_flags(Ptr, u32)),
        entry!(0x0048_af70, tesmodeltextureswap_get_bool(Ptr) -> bool),
        entry!(0x0048_af90, ni_fixed_string_equals_no_case(Ptr, u32) -> bool),
        entry!(0x0048_b3e0, tesmodeltextureswap_construct(Ptr, u32) -> Ptr),
        entry!(0x0048_b4c0, tesmodeltextureswap_destruct(Ptr)),
        entry!(0x0048_b670, tesproduceform_invoke_memcpy(Ptr, u32)),
        entry!(0x0048_b870, tes_race_form_copy_component(Ptr, Ptr)),
        entry!(0x0048_b8c0, tes_race_form_compare_component(Ptr, u32) -> bool),
        entry!(
            0x0048_cce0,
            tesscriptableform_invoke_rt_dynamic_cast(Ptr, Ptr)
        ),
        entry!(0x0048_cd30, tesscriptableform_test_rt_dynamic_cast(Ptr, u32) -> bool),
        entry!(0x0048_cf00, tes_sound_file_copy_component(Ptr, Ptr)),
        entry!(0x0048_cf50, tes_sound_file_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0048_e370, tes_texture_save(Ptr, u32)),
        entry!(0x0048_e3b0, tes_texture_is_texture_chunk(u32) -> bool),
        entry!(0x0048_e4a0, testexture_copy_component(Ptr, u32)),
        entry!(0x0048_e4f0, testexture_compare_component(Ptr, u32) -> bool),
        entry!(0x0048_e960, tesvalueform_update_rt_dynamic_cast(Ptr, u32)),
        entry!(0x0048_e9e0, tes_value_form_save_game(Ptr, u32)),
        entry!(0x0048_ea10, tes_value_form_load_game(Ptr, u32, u32)),
        entry!(0x0049_37c0, tes_anim_group_is_aim_action(Ptr) -> u32),
        entry!(0x0049_37e0, tes_anim_group_is_attack_action(Ptr) -> bool),
        entry!(0x0049_3830, get_offset_2(Ptr) -> bool),
        entry!(0x0049_c6d0, update_free_node(Ptr) -> u32),
        entry!(0x0049_c740, update_free_node_2(Ptr) -> u32),
        entry!(0x0049_faf0, update_release_elements(Ptr, u32)),
        entry!(0x004a_46b0, get_stride(Ptr, i32) -> u32),
        entry!(0x004a_4960, initialize_offset_2(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x004a_49e0, update_list_free_node(Ptr, u32)),
        entry!(0x004a_4a40, setting_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x004a_8b00, query_pointer_getter(Ptr) -> u32),
        entry!(0x004a_8f20, object_get_2(i32, i32) -> i32),
        entry!(0x004b_0e20, update_singleton(u32) -> u32),
        entry!(0x004b_0f70, invoke_handle_test(Ptr, u32)),
        entry!(0x004b_1030, get_mask(Ptr) -> u32),
        entry!(0x004b_1050, get_mask_2(Ptr) -> u32),
        entry!(0x004b_51a0, bhk_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_51e0, bhk_unary_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_5400, globalfunc_query_body_of_object(Ptr) -> f32),
        entry!(0x004b_59a0, globalfunc_get_step(Ptr) -> i32),
        entry!(0x004b_59d0, globalfunc_get_step_2(Ptr) -> u32),
        entry!(0x004b_5aa0, globalfunc_get(Ptr) -> u32),
        entry!(0x004b_5b00, globalfunc_get_step_3(Ptr, u16) -> u32),
        entry!(0x004b_5fa0, globalfunc_test_extra_data_test(Ptr) -> bool),
        entry!(0x004b_70d0, globalfunc_get_step_4(Ptr) -> u32),
        entry!(0x004b_c3f0, read_global_global_pointer_slot() -> u32),
        entry!(0x004b_c400, query_setting_value_byte() -> u8),
        entry!(0x004b_c420, initialize_value_pair_first(f32, f32)),
        entry!(0x004b_e330, tes_enchantable_form_get_form_enchanting(u32) -> u32),
        entry!(
            0x004b_f0e0,
            inventorychanges_initialize_fcontainerweight(Ptr)
        ),
        entry!(0x004c_1c40, inventorychanges_destruct()),
        entry!(0x004c_e300, tes_scriptable_form_set_form_script(u32, u32)),
        entry!(0x004d_5b60, misc_stat_construct(Ptr, u32, u32, i32) -> Ptr),
        entry!(0x004d_5c20, miscstats_destruct(Ptr)),
        entry!(0x004d_7d50, get_offset_3(Ptr) -> u32),
        entry!(0x004d_8530, query_slot(Ptr) -> u32),
        entry!(0x004d_8610, query_offset(Ptr, u32) -> u32),
        entry!(0x004d_8670, get_offset_4(Ptr) -> u32),
        entry!(0x004d_9000, construct(Ptr, u32) -> Ptr),
        entry!(0x004d_9210, construct_2(Ptr, u16, u16) -> Ptr),
        entry!(0x004d_e550, ini_pref_setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x004d_e580,
            bs_custom_splatter_extra_data_initialize_globals()
        ),
        entry!(0x004e_0870, initialize_globals()),
        entry!(0x004e_1610, initialize_globals_2()),
        entry!(0x004e_2160, query_setting_value() -> u8),
        entry!(0x004e_2190, get_offset_5(Ptr) -> Ptr),
        entry!(0x004e_de90, get_m_pk_prev(Ptr, u32, u32) -> u32),
        entry!(0x004e_df00, update_m_pk_tail(Ptr) -> u32),
        entry!(
            0x004f_92e0,
            bgs_addon_node_sound_handle_extra_initialize_globals()
        ),
        entry!(0x004f_9360, bgs_addon_node_sound_handle_extra_destruct()),
        entry!(0x004f_9b80, update_record(Ptr, u32)),
        entry!(0x004f_9c10, test_record(Ptr, u32) -> bool),
        entry!(0x004f_a610, test_string_length(Ptr, Ptr) -> bool),
        entry!(0x004f_a670, update_free(Ptr, u32)),
        entry!(0x004f_a950, get_offset_6(Ptr) -> bool),
        entry!(0x004f_bf20, bgs_movable_static_save(Ptr)),
        entry!(0x004f_c130, movable_static_data_get(Ptr, Ptr) -> bool),
        entry!(0x004f_c420, bgsplaceablewater_invoke_set_flag_bits(Ptr, u8)),
        entry!(0x004f_c860, tes_form_invoke_flags_address(Ptr, u32)),
        entry!(0x004f_c8c0, tes_form_test_flags_address(Ptr, u32) -> bool),
        entry!(0x004f_c940, query_offset_2(Ptr) -> u32),
        entry!(0x004f_c990, clear(Ptr, u32, u8)),
        entry!(0x004f_d420, test(Ptr, u32) -> bool),
        entry!(0x004f_e560, init_item_invoke_offset(Ptr)),
        entry!(0x004f_e5a0, tes_form_copy_all_components(Ptr, u32)),
        entry!(0x004f_e5e0, tes_form_test_record(Ptr, u32) -> bool),
        entry!(0x004f_fa60, initialize_offset_3(Ptr, Ptr) -> Ptr),
        entry!(0x0050_12c0, bgs_terminal_is_terminal_ref_in_use(u32) -> bool),
        entry!(0x0050_1870, bgs_terminal_is_hacked(u32) -> bool),
        entry!(0x0050_18b0, bgs_terminal_set_hacked(u32, u32)),
        entry!(0x0050_1a10, bgsterminal_invoke_extra_data(u32)),
        entry!(0x0050_1b40, invoke_record(Ptr, u32)),
        entry!(0x0050_1c90, query(Ptr, u32, u8) -> i32),
        entry!(0x0050_3e90, tes_casino_chips_init_item(Ptr)),
        entry!(0x0050_4280, tes_casino_chips_save(Ptr)),
        entry!(0x0050_4e00, get_shift(Ptr, u32) -> u32),
        entry!(0x0050_4e20, get_stride_2(Ptr, u32) -> u32),
        entry!(0x0050_7040, teseffectshader_test_data(Ptr, u32) -> bool),
        entry!(0x0050_7570, teseffectshader_set_offset(Ptr, u32)),
        entry!(0x0050_76e0, teseffectshader_set_offset_2(Ptr, u32)),
        entry!(0x0050_7720, teseffectshader_set_offset_3(Ptr, u32)),
        entry!(0x0050_7d80, get_offset_7(Ptr) -> u32),
        entry!(0x0050_94f0, tes_furniture_is_sleep_marker(u32) -> bool),
        entry!(0x0050_9890, tesfurniture_initialize_offset(Ptr, u8) -> Ptr),
        entry!(0x0050_98e0, tesfurniture_get_offset(Ptr) -> bool),
        entry!(0x0050_9b40, get_offset_8(Ptr) -> bool),
        entry!(0x0050_9bb0, get_offset_9(Ptr) -> bool),
        entry!(0x0050_9c20, get_offset_10(Ptr) -> bool),
        entry!(0x0050_9d30, get_limit(Ptr, u8) -> bool),
        entry!(0x0050_9d60, get_limit_2(Ptr, u8) -> bool),
        entry!(0x0050_9da0, get_limit_3(Ptr, u8) -> bool),
        entry!(0x0050_9f50, invoke_form_flag_8(Ptr)),
        entry!(0x0050_a240, invoke_dynamic_cast(Ptr, u32)),
        entry!(0x0050_a550, get_offset_11(Ptr) -> u32),
        entry!(0x0050_acb0, tes_form_copy_all_components_2(Ptr, u32)),
        entry!(0x0050_acf0, tes_form_test_dynamic_cast(Ptr, u32) -> bool),
        entry!(0x0050_ad40, tes_lev_creature_init_item(Ptr)),
        entry!(0x0050_b890, init_item_invoke_form_skips_init(Ptr)),
        entry!(0x0050_c990, fld1_construct(Ptr)),
        entry!(0x0050_dd20, update_after_change(Ptr, f32)),
        entry!(0x0050_ddb0, teslight_clear_offset(Ptr, u8)),
        entry!(0x0050_e4b0, test_in_order(Ptr, u32, u32, u8, u32, u32) -> bool),
        entry!(0x0050_e640, get_offset_12(Ptr, u8) -> bool),
        entry!(0x0050_e690, destruct_2(Ptr, u32) -> u32),
        entry!(0x0051_04d0, query_memchr(u32, u32, u32) -> u32),
        entry!(0x0051_13d0, get_mask_3(Ptr) -> bool),
        entry!(0x0051_1d10, start_form_invoke_start_form(Ptr)),
        entry!(0x0051_2030, tes_object_arma_init_item(Ptr)),
        entry!(0x0051_2840, tes_object_arma_save(Ptr)),
        entry!(
            0x0051_28e0,
            tes_object_armo_invoke_rt_dynamic_cast(Ptr, u32)
        ),
        entry!(0x0051_2940, tes_object_arma_test_rt_dynamic_cast(Ptr, u32) -> bool),
        entry!(0x0051_4fd0, tesobjectbook_query_to_actor_value(Ptr) -> u32),
        entry!(0x0051_5290, invoke_offset(Ptr, u32)),
        entry!(0x0051_52e0, invoke_offset_2(Ptr, u32, u32)),
        entry!(
            0x0051_7380,
            tes_object_cont_handle_open_finish(Ptr, Ptr, Ptr)
        ),
        entry!(0x0051_73d0, destruct_3(Ptr, u32) -> u32),
        entry!(0x0051_8030, tesobjectdoor_clear_offset(Ptr, u8)),
        entry!(0x0051_8e60, tes_object_door_can_actor_ignore_lock(Ptr, Ptr, Ptr, u8, u8) -> u8),
        entry!(0x0051_8f80, base_process_invoke_find_reference_for_3_d(u32)),
        entry!(0x0051_9270, clear_step(Ptr, u32)),
        entry!(0x0051_94d0, address_of_offset(Ptr) -> bool),
        entry!(0x0051_9b80, tesobjectdoor_construct(Ptr, u32) -> Ptr),
        entry!(0x0051_9fc0, tes_object_imod_init_item(Ptr)),
        entry!(0x0051_c330, tesobjecttree_test_pair_equals(Ptr, u32) -> bool),
        entry!(0x0051_cee0, tesobjecttree_query_object() -> u32),
        entry!(0x0051_f4f0, tesobjectweap_set_critical_data(Ptr, Ptr)),
        entry!(0x0052_3020, tes_value_form_query_form_get_save_size(Ptr, u32) -> u16),
        entry!(0x0052_4c90, tesobjectweap_read_global() -> u32),
        entry!(0x0052_56b0, tesobjectweap_query_weapon_flag_20_test(Ptr) -> u32),
        entry!(0x0052_5ae0, combat_formulas_get_arm_condition(Ptr, Ptr) -> Ptr),
        entry!(0x0052_b260, tesclimate_set_offset(Ptr, u8)),
        entry!(0x0052_b2c0, tesclimate_set_offset_2(Ptr, u8)),
        entry!(0x0052_b630, tes_image_space_save(Ptr)),
        entry!(0x0052_bad0, tesimagespacemodifier_get_offset(Ptr) -> Ptr),
        entry!(0x0052_ce20, tesimagespacemodifier_set(Ptr, f32)),
        entry!(0x0052_cf90, ni_float_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_d130, ni_color_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_d180, tesimagespacemodifier_construct(Ptr) -> Ptr),
        entry!(0x0054_1250, teslandtexture_set_offset(Ptr, bool)),
        entry!(0x0054_1540, tes_land_texture_queue_texture(Ptr, u32, u32)),
        entry!(0x0057_fda0, bs_string_t_get_water_material_id(Ptr) -> u32),
        entry!(0x0058_0680, initialize_offset_4(Ptr, u32)),
        entry!(0x0058_2be0, get_step_2(Ptr, Ptr) -> i32),
        entry!(0x0058_2c20, create_form_of_type_construct(Ptr) -> Ptr),
        entry!(0x0058_3040, destruct_4(Ptr, u32) -> Ptr),
        entry!(0x0058_3180, ni_pointer_clear(Ptr)),
        entry!(0x0058_31d0, ni_pointer_query_ni_allocate(Ptr) -> u32),
        entry!(0x0058_3270, ni_pointer_invoke_scene_graph(Ptr)),
        entry!(0x0058_32f0, get_step_3(Ptr) -> u32),
        entry!(0x0058_9560, invoke_name_length(Ptr)),
        entry!(0x0058_b4a0, get_path_flags(Ptr) -> bool),
        entry!(0x0058_b600, get_form_array(Ptr) -> u32),
        entry!(0x0058_b630, ni_form_array_get_form_at(Ptr, u32) -> Ptr),
        entry!(0x0058_b680, ni_form_array_get_index_for_form(Ptr, u32) -> u32),
        entry!(0x0058_bcc0, construct_3(Ptr, u16, u16) -> Ptr),
        entry!(0x0058_be60, bgs_camera_shot_destruct(Ptr, u32) -> Ptr),
        entry!(0x0058_cba0, hit_me_get_offset(Ptr, u32) -> bool),
        entry!(0x0058_dc90, bgs_impact_data_update_memset(Ptr)),
        entry!(0x0058_e730, bgsimpactdata_invoke_offset(Ptr)),
        entry!(0x0058_e800, destruct_5(Ptr, u32) -> u32),
        entry!(0x0058_eb30, bgsimpactdataset_invoke_dynamic_cast(Ptr, u32)),
        entry!(0x0058_eb90, bgsimpactdataset_test_dynamic_cast(Ptr, u32) -> bool),
        entry!(0x0058_f880, bgsimpactdataset_construct(Ptr, u32) -> Ptr),
        entry!(0x0058_f960, bgsimpactdataset_destruct(Ptr)),
        entry!(0x0059_2cc0, bgstextureset_invoke_set_string(Ptr, i32, Ptr)),
        entry!(0x0059_2cf0, bgs_texture_set_get_as_shader_texture_set(Ptr) -> u32),
        entry!(0x0059_3210, initialize_globals_3()),
        entry!(0x0059_32b0, invoke_argument(Ptr, Ptr)),
        entry!(0x0059_32e0, test_memcmp(Ptr, u32) -> bool),
        entry!(
            0x0059_3450,
            tes_file_invoke_tes_file_get_chunk_data(Ptr, Ptr)
        ),
        entry!(0x0059_a6c0, tes_caravan_card_init_item(Ptr)),
        entry!(0x0059_b160, tes_caravan_money_init_item(Ptr)),
        entry!(0x0059_b270, save_get_step(Ptr, u32) -> Ptr),
        entry!(0x0059_b9f0, tes_caravan_deck_construct(Ptr)),
        entry!(0x005a_6e10, tesloadscreen_get_offset(Ptr, u32, u32) -> u32),
        entry!(0x005e_2c30, tessound_get_offset(Ptr) -> u32),
        entry!(
            0x005e_6250,
            bgsentrypointfunction_invoke_add_byte_chunk(Ptr)
        ),
        entry!(0x005e_6790, bgs_entry_point_function_data_one_value_load(Ptr, Ptr) -> bool),
        entry!(0x005e_6a60, bgs_entry_point_function_data_leveled_list_compare(Ptr, Ptr) -> bool),
        entry!(
            0x005e_6c60,
            bgs_entry_point_function_data_activate_choice_set_label(Ptr, Ptr)
        ),
        entry!(0x005e_6d80, bgs_entry_point_function_data_activate_choice_compare(Ptr, Ptr) -> bool),
        entry!(
            0x005e_7230,
            bgs_entry_point_function_data_activate_choice_init_item(Ptr, Ptr)
        ),
        entry!(0x005e_8d40, bgsnote_address_of_c_type(Ptr) -> i32),
        entry!(0x005e_95e0, bgs_perk_entry_compare(Ptr, Ptr) -> bool),
        entry!(
            0x005e_9ba0,
            bgs_quest_perk_entry_apply_perk_entry(Ptr, u32, u32)
        ),
        entry!(
            0x005e_9ee0,
            bgs_ability_perk_entry_apply_perk_entry(Ptr, Ptr, u32)
        ),
        entry!(
            0x005e_9f20,
            bgs_ability_perk_entry_remove_perk_entry(Ptr, Ptr, u32)
        ),
        entry!(0x005e_b460, bgsperk_query_entry_rank(Ptr, Ptr) -> i32),
        entry!(0x005e_b550, bgsperk_query_entry_priority(Ptr, Ptr) -> i32),
        entry!(0x005e_b680, bgsperk_get_offset(Ptr) -> u32),
        entry!(0x005e_c330, bgsquestobjective_get_c_display_text(Ptr) -> u32),
        entry!(0x005e_c4d0, destruct_6(Ptr, u32) -> Ptr),
        entry!(0x005e_c6e0, test_quest_flags(Ptr) -> bool),
        entry!(0x005e_c700, clear_2(Ptr, u8)),
        entry!(0x005f_5930, get_offset_13(Ptr) -> u32),
        entry!(0x005f_5f60, get_offset_14(Ptr) -> u32),
        entry!(0x005f_6dd0, tesclass_address_of_c_training_skill(Ptr) -> u32),
        entry!(0x005f_6df0, tesclass_update_is_valid_skill(Ptr, u32)),
        entry!(0x005f_7b50, tescreature_invoke_argument(Ptr, u8, u8)),
        entry!(0x005f_7bf0, tescreature_destruct(Ptr, u32) -> Ptr),
        entry!(
            0x005f_9010,
            tescreature_invoke_actor_base_data_set_flag(Ptr, u32)
        ),
        entry!(0x005f_9100, tescreature_query_form_flags_test(Ptr) -> u32),
        entry!(0x005f_91d0, tescreature_query_form_flags_test_2(Ptr) -> u32),
        entry!(0x005f_9210, tescreature_update_form_flags_test(Ptr) -> u32),
        entry!(0x005f_a0a0, tes_creature_init_worn(Ptr, u32)),
        entry!(0x005f_a120, tescreature_test_limit(Ptr, u32) -> bool),
        entry!(0x005f_a2e0, tescreature_get_p_body_part_data(Ptr) -> u32),
        entry!(0x005f_c1d0, tes_eyes_save(Ptr)),
        entry!(0x005f_c4d0, tes_eyes_get_offset(Ptr) -> bool),
        entry!(0x005f_c530, tes_eyes_get_offset_2(Ptr) -> bool),
        entry!(0x005f_c590, tes_eyes_get_offset_3(Ptr) -> bool),
        entry!(0x005f_c970, clear_offset(Ptr, u32, u8)),
        entry!(0x005f_d3d0, tesfaction_invoke_reaction(Ptr, u32, u32)),
        entry!(0x005f_d400, tesfaction_invoke_reaction_2(Ptr, u32, u32)),
        entry!(0x005f_d430, tesfaction_invoke_offset(Ptr, u32, u32)),
        entry!(0x005f_d5c0, tesfaction_invoke_form_save_game(Ptr, u32)),
        entry!(0x005f_d610, tesfaction_invoke_form_load_game(Ptr, u32, u32)),
        entry!(0x005f_dc50, tes_hair_save(Ptr)),
        entry!(0x005f_de80, tes_hair_update_dynamic_cast(Ptr, u32)),
        entry!(0x005f_ded0, tes_hair_test_dynamic_cast(Ptr, u32) -> bool),
        entry!(0x005f_df40, tes_hair_get_offset(Ptr) -> bool),
        entry!(0x005f_e0f0, get_offset_15(Ptr) -> u32),
        entry!(0x005f_e400, invoke_holder(Ptr)),
        entry!(0x005f_e470, tes_idle_form_update_dynamic_cast(Ptr, u32)),
        entry!(0x005f_e770, update_allocate(Ptr) -> u32),
        entry!(0x005f_f160, tes_idle_form_get_idle_anim_group_section(Ptr) -> u32),
        entry!(0x005f_f190, tesidleform_initialize_c_anim_data(Ptr, u32)),
        entry!(0x005f_f220, tesidleform_set_c_anim_data(Ptr, u32)),
        entry!(0x005f_f4a0, get_offset_16(Ptr) -> u32),
        entry!(0x005f_f4d0, ni_form_array_query_form_at(Ptr, u32) -> u32),
        entry!(0x005f_f520, ni_form_array_get_index_for_form_2(Ptr, u32) -> u32),
        entry!(0x005f_f770, idle_data_query_range(Ptr) -> u8),
        entry!(0x0060_1000, construct_4(Ptr, u16, u16) -> Ptr),
        entry!(0x0060_1100, construct_5(Ptr, u32) -> Ptr),
        entry!(0x0060_1800, race_face_offset_coord_get_p_alternate_face_offset_coord(Ptr) -> Ptr),
        entry!(0x0060_1c70, add_change_set_p_cl(Ptr, Ptr)),
        entry!(0x0060_3220, tesnpc_query_strcmp(Ptr, Ptr) -> i32),
        entry!(0x0060_3ad0, tesnpc_get_face_coord(Ptr, Ptr)),
        entry!(0x0060_3f90, tesnpc_get_form_health(Ptr) -> i32),
        entry!(0x0060_44c0, tesnpc_address_of_p_face_npc(Ptr) -> Ptr),
        entry!(0x0060_5d20, tesnpc_query_get_bool_setting_value() -> u8),
        entry!(0x0060_5d50, tesnpc_query_get_bool_setting_value_2() -> u8),
        entry!(0x0060_72c0, ni_pointer_query_offset(Ptr) -> u32),
        entry!(0x0060_7310, tesnpc_get_extra_data(u32) -> u32),
        entry!(0x0060_7370, tesnpc_init_head(Ptr, Ptr, Ptr)),
        entry!(0x0060_8d80, tesnpc_test_limit(Ptr) -> bool),
        entry!(0x0060_8e00, tesnpc_invoke_mask(Ptr, u32)),
        entry!(0x0060_8e80, tesnpc_invoke_mask_2(Ptr, u32, u32)),
        entry!(0x0060_9bf0, tesnpc_test_file_get_form_type(Ptr, Ptr) -> bool),
        entry!(0x0060_b370, tesnpc_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0060_b3b0, tesnpc_invoke_vector_element_address(Ptr)),
        entry!(0x0060_b860, tesnpc_get_first(Ptr) -> u32),
        entry!(0x0060_b980, tesnpc_get(Ptr) -> u32),
        entry!(0x0060_bd20, tesnpc_construct_2(Ptr, u16, u16) -> Ptr),
        entry!(0x0060_bd90, tesnpc_query_array_grow(Ptr, u32, u32) -> u32),
        entry!(0x0060_d8d0, test_quest_flags_2(Ptr) -> bool),
        entry!(0x0060_e680, set_offset(Ptr, u32)),
        entry!(0x0061_30c0, tesrace_get_stride(Ptr, i32) -> Ptr),
        entry!(0x0061_31a0, tesrace_get_stride_2(Ptr, i32) -> Ptr),
        entry!(0x0061_51d0, query_record() -> u32),
        entry!(0x0061_6470, tes_reputation_save(Ptr)),
        entry!(0x0061_66e0, tesreputation_query_string_length(Ptr) -> u32),
        entry!(0x0061_6c20, invoke_setting_value(Ptr, u8)),
        entry!(0x0061_6de0, tes_response_get_response_text(Ptr) -> u32),
        entry!(0x0061_7270, tes_race_form_get_form_race(u32) -> u32),
        entry!(0x0061_9410, testopic_get_offset(Ptr) -> bool),
        entry!(0x0061_aed0, testopic_get_offset_2(Ptr) -> bool),
        entry!(0x0061_aef0, testopic_get_offset_3(Ptr) -> bool),
        entry!(0x0061_af10, testopic_test_byte_3_c_address(Ptr) -> bool),
        entry!(0x0061_b9f0, testopic_get_offset_4(Ptr) -> i32),
        entry!(0x0061_c120, construct_6(Ptr, u32, u32) -> Ptr),
        entry!(0x0061_cdc0, testopicinfo_set_step(Ptr, u8)),
        entry!(0x0061_dad0, testopicinfo_load_game(Ptr, u32, u32)),
        entry!(0x0061_db00, testopicinfo_update_form_4534_f0(Ptr, u32)),
        entry!(0x0061_e720, testopicinfo_get_offset(Ptr) -> u32),
        entry!(0x0064_5320, combatformulas_clear_weapon_flags(Ptr, bool)),
        entry!(0x0064_7b70, object_get_3(i32, i32) -> i32),
        entry!(0x0067_08b0, tes_package_destruct(Ptr)),
        entry!(0x0067_adc0, packagedataambush_destruct(Ptr)),
        entry!(0x0067_afc0, tes_ambush_package_data_save(Ptr)),
        entry!(0x0067_b280, packagedatadialogue_destruct(Ptr)),
        entry!(
            0x0067_b920,
            tes_dialogue_package_data_init_load_game(Ptr, u32)
        ),
        entry!(0x0067_b9b0, packagedataeat_destruct(Ptr)),
        entry!(0x0067_bbb0, tes_eat_package_data_save(Ptr)),
        entry!(0x0067_bca0, tes_package_data_destruct(Ptr)),
        entry!(
            0x0067_bfa0,
            tes_use_item_package_data_init_load_game(Ptr, u32)
        ),
        entry!(0x0067_c040, packagedatafollow_construct(Ptr, f32) -> Ptr),
        entry!(0x0067_c080, packagedatafollow_destruct(Ptr)),
        entry!(0x0067_c690, packagedatapatrol_initialize(Ptr, Ptr) -> Ptr),
        entry!(
            0x0067_c6f0,
            packagedatapatrol_update_action_assign(Ptr, u32)
        ),
        entry!(0x0067_c7d0, packagedatauseitem_destruct(Ptr)),
        entry!(0x0067_c9d0, tes_use_item_package_data_save(Ptr)),
        entry!(0x0067_caa0, tes_use_weapon_package_data_tes_use_weapon_package_data(Ptr) -> Ptr),
        entry!(0x0067_ccd0, tes_use_weapon_package_data_destructor(Ptr)),
        entry!(
            0x0067_d8b0,
            tes_use_weapon_package_data_init_load_game(Ptr, u32)
        ),
        entry!(0x0067_d8f0, actor_package_data_construct(Ptr) -> Ptr),
        entry!(0x0067_d940, packagedatauseweapon_destruct(Ptr, u32) -> Ptr),
        entry!(
            0x0067_d9e0,
            use_weapon_actor_package_data_handle_deleted_reference(Ptr, u32)
        ),
        entry!(0x0067_dbf0, package_event_action_compare(Ptr, u32) -> bool),
        entry!(0x0067_dc80, package_event_action_save(Ptr, u32)),
        entry!(0x0067_f110, packagelocation_clear_i_rad(Ptr)),
        entry!(0x0067_f1c0, packagelocation_get_i_rad(Ptr) -> u32),
        entry!(0x0067_f1f0, packagelocation_clear_i_rad_2(Ptr, u32)),
        entry!(0x0067_f3e0, package_location_get_loc_cell(Ptr) -> Ptr),
        entry!(0x0067_f430, package_location_get_loc_object(Ptr) -> Ptr),
        entry!(0x0067_f480, package_location_get_loc_object_type(Ptr) -> u32),
        entry!(0x0085_4e40, tessaveloadgame_add_flags(Ptr, u32)),
        entry!(0x0085_4e70, tessaveloadgame_remove_flags(Ptr, u32)),
        entry!(0x0085_5660, tessaveloadgame_initialize(Ptr) -> Ptr),
        entry!(0x0085_5b60, tessaveloadgame_get_i_size(Ptr, Ptr) -> i32),
        entry!(0x0085_72f0, tessaveloadgame_construct(Ptr) -> Ptr),
        entry!(0x0085_7bd0, tessaveloadgame_set_m_p_buffer(Ptr, u32)),
        entry!(0x0085_f810, tessaveloadgame_get_offset(Ptr) -> u32),
        entry!(0x0086_3c90, ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_is_keys_equal(Ptr, u8, u8) -> bool),
        entry!(0x0096_afc0, allocate_words(u32) -> Ptr),
    ]
}
