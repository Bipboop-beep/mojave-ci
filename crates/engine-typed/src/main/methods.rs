//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 006db9b0
pub fn bs_scrap_array_offset_data_allocate(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
    const FIELD_10: u32 = 0x10;
    const SHIFT: u32 = 3;
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + FIELD_10);
    e.call(0x00aa_54a0, &args![heap, count << SHIFT, alignment])
        .u32()
}

// Typed from 0070c3f0
pub fn player_character_cached1st_person_camera_pos(_e: &mut Engine, this: Ptr) -> Ptr {
    const CACHED1ST_PERSON_CAMERA_POS: u32 = 0xdd4;
    this.byte_add(CACHED1ST_PERSON_CAMERA_POS)
}

// Typed from 0076b660
pub fn ni_t_pointer_list_base_add_head(e: &mut Engine, this: Ptr, element: Ptr) {
    const FIELD_8: u32 = 8;
    let node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0049_fa80,
        crate::dispatch::forward::forward_to_member_allocate_node(e, crate::word_as(this))
    );
    let value = e.mem.u32(element.addr());
    e.mem.set_u32(node + FIELD_8, value);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0049_fa20,
        crate::forms::inventory_updates::initialize_offset(
            e,
            crate::word_as(this),
            crate::word_as(node)
        )
    );
}

// Typed from 007b5330
pub fn ni_t_pointer_list_base_insert_before(
    e: &mut Engine,
    this: Ptr,
    before: u32,
    element: Ptr,
) -> u32 {
    const FIELD_8: u32 = 8;
    let node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0049_fa80,
        crate::dispatch::forward::forward_to_member_allocate_node(e, crate::word_as(this))
    );
    let value = e.mem.u32(element.addr());
    e.mem.set_u32(node + FIELD_8, value);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_de90,
        crate::forms::methods::get_m_pk_prev(
            e,
            crate::word_as(this),
            crate::word_as(before),
            crate::word_as(node)
        )
    )
}

// Typed from 00802b80
pub fn ni_t_map_base_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const NI_T_MAP_BASE_VTABLE: u32 = 0x0107_9190;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, NI_T_MAP_BASE_VTABLE);
    e.mem.set_u32(base + FIELD_4, buckets);
    e.mem.set_u32(base + FIELD_C, 0);
    let size = e.mem.u32(base + FIELD_4) << SHIFT;
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size))
    ))
    .u32();
    e.mem.set_u32(base + FIELD_8, block);
    let size = e.mem.u32(base + FIELD_4) << SHIFT;
    let block = e.mem.u32(base + FIELD_8);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(block),
            crate::word_as(0u32),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 0082d6e0
pub fn falloutaudio_address_of_i_time_constraints(e: &mut Engine, this: Ptr) -> u32 {
    const I_TIME_CONSTRAINTS: u32 = 0x4e;
    const MASK: u32 = 0xff00;
    const SHIFT: u32 = 8;
    (u32::from(e.mem.u16(this.byte_add(I_TIME_CONSTRAINTS).addr())) & MASK) >> SHIFT
}

// Typed from 0082d700
pub fn falloutaudio_address_of_i_time_constraints_2(e: &mut Engine, this: Ptr) -> u32 {
    const I_TIME_CONSTRAINTS: u32 = 0x4e;
    const MASK: u32 = 0xff;
    u32::from(e.mem.u16(this.byte_add(I_TIME_CONSTRAINTS).addr())) & MASK
}

// Typed from 0082d720
pub fn falloutaudio_address_of_i_priority(e: &mut Engine, this: Ptr) -> u32 {
    const I_PRIORITY: u32 = 0x5c;
    const MASK: u32 = 0xff;
    e.mem.u32(this.byte_add(I_PRIORITY).addr()) & MASK
}

// Typed from 0082eaa0
pub fn falloutaudio_address_of_offset(_e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_774: u32 = 0x774;
    this.byte_add(FIELD_774)
}

// Typed from 0082ec10
pub fn fallout_audio_get_no_activation_sound(e: &mut Engine) -> u32 {
    const NO_ACTIVATION_SOUND: u32 = 0x011d_cfa8;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const UI_ACTIVATE_NOTHING: u32 = 0x0107_47e0;
    if e.mem.u32(NO_ACTIVATION_SOUND) == 0 {
        let handler = e.mem.u32(DATA_HANDLER);
        let sound = e
            .call(0x0046_16c0, &args![handler, UI_ACTIVATE_NOTHING])
            .u32();
        e.mem.set_u32(NO_ACTIVATION_SOUND, sound);
    }
    e.mem.u32(NO_ACTIVATION_SOUND)
}

// Typed from 0082ec40
pub fn fallout_audio_save_game(e: &mut Engine, buffer: Ptr) {
    const NO_ACTIVATION_SOUND: u32 = 0x011d_cfa8;
    let sound = e.mem.u32(NO_ACTIVATION_SOUND);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(sound), 0u32)
    );
}

// Typed from 0082ec60
pub fn fallout_audio_load_game(e: &mut Engine, buffer: Ptr) {
    const FORM_TYPE_DESCRIPTOR: u32 = 0x0118_3028;
    const SOUND_TYPE_DESCRIPTOR: u32 = 0x0118_32fc;
    const NO_ACTIVATION_SOUND: u32 = 0x011d_cfa8;
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let sound = e
        .call(
            0x00ec_43fb,
            &args![
                form,
                0u32,
                FORM_TYPE_DESCRIPTOR,
                SOUND_TYPE_DESCRIPTOR,
                0u32
            ],
        )
        .u32();
    e.mem.set_u32(NO_ACTIVATION_SOUND, sound);
}

// Typed from 0082eee0
pub fn falloutaudio_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const SOUND_HANDLE_MAP_BASE_VTABLE: u32 = 0x0107_ca64;
    const M_UI_HASH_SIZE: u32 = 4;
    const M_UI_COUNT: u32 = 0xc;
    const STEP: u32 = 2;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), SOUND_HANDLE_MAP_BASE_VTABLE);
    e.mem
        .set_u32(this.byte_add(M_UI_HASH_SIZE).addr(), hash_size);
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
    let table = e
        .call(0x00aa_1070, &args![hash_size.wrapping_shl(STEP)])
        .u32();
    e.mem.set_u32(this.byte_add(M_PPK_HASH_TABLE).addr(), table);
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let size = e
        .mem
        .u32(this.byte_add(M_UI_HASH_SIZE).addr())
        .wrapping_shl(STEP);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 0082f160
pub fn destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f140,
        crate::main_unit::fields::write_global_u32_2(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0082f260
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_cb4c;
    const STEP: u32 = 0x108;
    const SLOT: u32 = 0;
    const STEP_2: u32 = 0x10c;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let object = e.mem.u32(base.wrapping_add(STEP));
    if object != 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0044_fb00,
        crate::dispatch::forward::forward_delete_critical_section(
            e,
            crate::word_as(base.wrapping_add(STEP_2))
        )
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f140,
        crate::main_unit::fields::write_global_u32_2(e, crate::word_as(this))
    );
}

// Typed from 00831e00
pub fn get_step(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 8;
    u32::from((e.mem.u32(this.addr().wrapping_add(STEP)) & 1) != 0)
}

// Typed from 00838750
pub fn impactmixer_query_flags_test(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_410: u32 = 0x410;
    const RECORD: u32 = 0x0100_0000;
    let set = e
        .call(0x0062_1270, &args![this.addr() + FIELD_410, RECORD])
        .u32();
    u32::from(set != 0)
}

// Typed from 00839dc0
pub fn impactmixer_clear_mixer_flags(e: &mut Engine, set: u8) {
    const MIXER_FLAGS: u32 = 0x011d_d878;
    const MASK: u32 = 2;
    const VALUE: u32 = 2;
    let flags = e.mem.u32(MIXER_FLAGS);
    let flags = if set != 0 {
        flags | MASK
    } else {
        flags & (!VALUE)
    };
    e.mem.set_u32(MIXER_FLAGS, flags);
}

// Typed from 0083b640
pub fn impactmixer_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const MAP_BASE_VTABLE: u32 = 0x0107_d9e4;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, MAP_BASE_VTABLE);
    e.mem.set_u32(base + FIELD_4, size);
    e.mem.set_u32(base + FIELD_C, 0);
    let bytes = e.mem.u32(base + FIELD_4) << SHIFT;
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(base + FIELD_8, buckets);
    let bytes = e.mem.u32(base + FIELD_4) << SHIFT;
    let buckets = e.mem.u32(base + FIELD_8);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(buckets),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

// Typed from 00841320
pub fn bgs_reconstruct_forms_map_set_offset(e: &mut Engine, this: Ptr, bits: u32) {
    const FIELD_10: u32 = 0x10;
    let flags = e.mem.u32(this.addr() + FIELD_10);
    e.mem.set_u32(this.addr() + FIELD_10, flags | bits);
}

// Typed from 00843380
pub fn bgsreconstructformsinallfilesmap_test_array_remove(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> bool {
    const FIELD_10: u32 = 0x10;
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if index < count {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_4c90, crate::dispatch::methods::update_should_shrink(e, crate::word_as(this), crate::word_as(index), 1u8); words this, index, 1u32);
    } else {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_4c90, crate::dispatch::methods::update_should_shrink(e, crate::word_as(this.addr() + FIELD_10), crate::word_as(index.wrapping_sub(count)), 1u8); words this.addr() + FIELD_10, index.wrapping_sub(count), 1u32);
    }
    true
}

// Typed from 00843bb0
pub fn bgsreconstructformsinallfilesmap_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_10: u32 = 0x10;
    let first = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    let second = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + FIELD_10)
    );
    second.wrapping_add(first)
}

// Typed from 00843fe0
pub fn bgs_reconstruct_forms_in_all_files_map_get_file_for_form_id(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    form_id: u32,
) -> u32 {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const SHIFT: u32 = 0x18;
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    if form != 0 {
        return engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(form), crate::word_as(u32::MAX))
        );
    }
    let file = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_4060, crate::forms::plugin_loading::get_file_for_temp_id(e, crate::word_as(form_id)); registers form_id).u32();
    if file != 0 {
        return file;
    }
    let handler = e.mem.u32(DATA_HANDLER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_5010,
        crate::forms::component_queries::tes_data_handler_get_compiled_file(
            e,
            crate::word_as(handler),
            crate::word_as(form_id >> SHIFT)
        )
    )
    .addr()
}

// Typed from 00844c20
pub fn bgsreconstructformsinallfilesmap_update_array_destroy(e: &mut Engine, this: Ptr, size: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    let t = this.addr();
    if size == e.mem.u32(t + FIELD_C) {
        return;
    }
    if size < e.mem.u32(t + FIELD_8) {
        let old = e.mem.u32(t + FIELD_8);
        let first = e
            .mem
            .u32(t + FIELD_4)
            .wrapping_add(size.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(old.wrapping_sub(size))
            )
        );
        e.mem.set_u32(t + FIELD_8, size);
    }
    let count = e.mem.u32(t + FIELD_8);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_2770,
        crate::pathing::pov_search::reserve_moved(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(count)
        )
    );
    e.mem.set_u32(t + FIELD_C, size);
}

// Typed from 00844db0
pub fn bgsreconstructformsinallfilesmap_construct(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const RECORD: u32 = 0x0107_ed1c;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let t = this.addr();
    e.mem.set_u32(t, RECORD);
    e.mem.set_u32(t + FIELD_4, bucket_count);
    e.mem.set_u32(t + FIELD_C, 0);
    let bytes = e.mem.u32(t + FIELD_4) << SHIFT;
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(t + FIELD_8, table);
    let bytes = e.mem.u32(t + FIELD_4) << SHIFT;
    let table = e.mem.u32(t + FIELD_8);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

// Typed from 00845050
pub fn bs_scrap_array_offset_data_reallocate(
    e: &mut Engine,
    this: Ptr,
    old: u32,
    count: u32,
) -> u32 {
    const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
    const FIELD_10: u32 = 0x10;
    const SHIFT: u32 = 3;
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + FIELD_10);
    let block = e
        .call(0x00aa_54a0, &args![heap, count << SHIFT, alignment])
        .u32();
    let used = (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    )) << SHIFT;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(block),
            crate::word_as(old),
            crate::word_as(used)
        )
    );
    let heap = e.mem.u32(this.addr() + FIELD_10);
    e.call(0x00aa_5610, &args![heap, old]);
    block
}

// Typed from 00867220
pub fn bgs_movie_player_unmute_audio(e: &mut Engine, _this: Ptr) {
    const MUTED_BY_MOVIE: u32 = 0x011d_e714;
    if e.mem.u8(MUTED_BY_MOVIE) != 0 {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        if engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_b4d0,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
        ) != 0
        {
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            engine_core::typed_call!(crate::audio::FAMILY, 0x00ad_7230, crate::audio::bsaudio::bs_audio_set_multi_threaded(e, crate::word_as(audio), 0u8); words audio, 0u32);
            e.mem.set_u8(MUTED_BY_MOVIE, 0);
        }
    }
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007e_c380,
        crate::dispatch::forward::vatsmenu_forward_audio_resume_type(e, crate::word_as(audio))
    );
}

// Typed from 008673e0
pub fn bgs_movie_player_is_renderer_inside_frame(e: &mut Engine, _this: Ptr) -> bool {
    let renderer = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_9530,
        crate::cell_refs::fields::teswater_read_u32_at_200(e, crate::word_as(renderer))
    ) == 1
}

// Typed from 00867410
pub fn bgs_movie_player_get_main_thread_id(e: &mut Engine, _this: Ptr) -> u32 {
    const MANAGER: u32 = 0x011d_ea0c;
    let manager = e.mem.u32(MANAGER);
    if manager == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(manager))
    )
}

// Typed from 00867440
pub fn bgs_movie_player_check_continue_playing(e: &mut Engine, this: Ptr, skip: u8) -> bool {
    const SLOT: u32 = 0xc;
    const SKIPPABLE: u32 = 0x20;
    const MANAGER: u32 = 0x011d_ea0c;
    const ARGUMENT: u32 = 5;
    const ARGUMENT_2: u32 = 0x1c;
    if !engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_1840,
        crate::draw::movie::continue_playing(e, this, u32::from(skip))
    ) {
        return false;
    }
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let device = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c020,
        crate::cell_refs::fields::renderer_read_u32_at_288(e, crate::word_as(renderer))
    )
    .addr();
    if (i32::from_ne_bytes(e.vcall(device, SLOT, &args![]).u32().to_ne_bytes())) < 0 {
        return false;
    }
    if (skip == 0) && (e.mem.u8(this.addr().wrapping_add(SKIPPABLE)) == 0) {
        return true;
    }
    let manager = e.mem.u32(MANAGER);
    let controls = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(manager))
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00a2_3010,
        crate::bs_core::xcontrols::controls_poll(e, crate::word_as(controls))
    );
    if (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4660,
        crate::game_update::controls::control_state(
            e,
            crate::word_as(controls),
            crate::word_as(ARGUMENT),
            1u32
        )
    ))
    .u32()
        != 0)
        || (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(controls),
                crate::word_as(ARGUMENT_2),
                1u32
            )
        ))
        .u32()
            != 0)
    {
        if engine_core::typed_call!(
            crate::draw::FAMILY,
            0x00ec_17c0,
            crate::draw::movie::sequence_active(e, this)
        ) {
            engine_core::typed_call!(
                crate::draw::FAMILY,
                0x00ec_29b0,
                crate::draw::movie::stop_sequence(e, crate::word_as(this))
            );
        }
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_3010,
            crate::bs_core::xcontrols::controls_poll(e, crate::word_as(controls))
        );
        return false;
    }
    true
}

// Typed from 008798e0
pub fn query_running_package(e: &mut Engine, this: Ptr) -> u8 {
    const SLOT: u32 = 0x20;
    const SLOT_2: u32 = 0x1c;
    let package = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    if package == 0 {
        return 0;
    }
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005e_0830, crate::forms::run_005e::set_name_then_slot(e, crate::word_as(this), crate::word_as(package), 1u8); registers this, package, 1u32)).bool() {
        return 0;
    }
    let result = e.vcall(this.addr(), SLOT, &args![]).u8();
    e.vcall(this.addr(), SLOT_2, &args![]);
    result
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006d_b9b0, bs_scrap_array_offset_data_allocate(Ptr, u32) -> u32),
        entry!(0x0070_c3f0, player_character_cached1st_person_camera_pos(Ptr) -> Ptr),
        entry!(0x0076_b660, ni_t_pointer_list_base_add_head(Ptr, Ptr)),
        entry!(0x007b_5330, ni_t_pointer_list_base_insert_before(Ptr, u32, Ptr) -> u32),
        entry!(0x0080_2b80, ni_t_map_base_construct(Ptr, u32) -> Ptr),
        entry!(0x0082_d6e0, falloutaudio_address_of_i_time_constraints(Ptr) -> u32),
        entry!(0x0082_d700, falloutaudio_address_of_i_time_constraints_2(Ptr) -> u32),
        entry!(0x0082_d720, falloutaudio_address_of_i_priority(Ptr) -> u32),
        entry!(0x0082_eaa0, falloutaudio_address_of_offset(Ptr) -> Ptr),
        entry!(0x0082_ec10, fallout_audio_get_no_activation_sound() -> u32),
        entry!(0x0082_ec40, fallout_audio_save_game(Ptr)),
        entry!(0x0082_ec60, fallout_audio_load_game(Ptr)),
        entry!(0x0082_eee0, falloutaudio_construct(Ptr, u32) -> Ptr),
        entry!(0x0082_f160, destruct(Ptr, u32) -> Ptr),
        entry!(0x0082_f260, destruct_2(Ptr)),
        entry!(0x0083_1e00, get_step(Ptr) -> u32),
        entry!(0x0083_8750, impactmixer_query_flags_test(Ptr) -> u32),
        entry!(0x0083_9dc0, impactmixer_clear_mixer_flags(u8)),
        entry!(0x0083_b640, impactmixer_construct(Ptr, u32) -> Ptr),
        entry!(0x0084_1320, bgs_reconstruct_forms_map_set_offset(Ptr, u32)),
        entry!(0x0084_3380, bgsreconstructformsinallfilesmap_test_array_remove(Ptr, u32) -> bool),
        entry!(0x0084_3bb0, bgsreconstructformsinallfilesmap_get_offset(Ptr) -> u32),
        entry!(0x0084_3fe0, bgs_reconstruct_forms_in_all_files_map_get_file_for_form_id(Ptr, u32, u32) -> u32),
        entry!(
            0x0084_4c20,
            bgsreconstructformsinallfilesmap_update_array_destroy(Ptr, u32)
        ),
        entry!(0x0084_4db0, bgsreconstructformsinallfilesmap_construct(Ptr, u32) -> Ptr),
        entry!(0x0084_5050, bs_scrap_array_offset_data_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x0086_7220, bgs_movie_player_unmute_audio(Ptr)),
        entry!(0x0086_73e0, bgs_movie_player_is_renderer_inside_frame(Ptr) -> bool),
        entry!(0x0086_7410, bgs_movie_player_get_main_thread_id(Ptr) -> u32),
        entry!(0x0086_7440, bgs_movie_player_check_continue_playing(Ptr, u8) -> bool),
        entry!(0x0087_98e0, query_running_package(Ptr) -> u8),
    ]
}
