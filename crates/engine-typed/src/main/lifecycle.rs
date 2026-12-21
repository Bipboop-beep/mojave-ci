//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 0070c3d0
pub fn player_character_get_b_telekinesis_selected(e: &mut Engine, this: Ptr) -> u8 {
    const B_TELEKINESIS_SELECTED: u32 = 0x75e;
    e.mem.u8(this.addr() + B_TELEKINESIS_SELECTED)
}

// Typed from 00802c50
pub fn ni_t_map_base_destruct(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_BASE_VTABLE: u32 = 0x0107_9190;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), NI_T_MAP_BASE_VTABLE);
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

// Typed from 0082efb0
pub fn falloutaudio_destruct(e: &mut Engine, this: Ptr) {
    const SOUND_HANDLE_MAP_BASE_VTABLE: u32 = 0x0107_ca64;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), SOUND_HANDLE_MAP_BASE_VTABLE);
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

// Typed from 0082f1b0
pub fn invoke_enter_critical_section(e: &mut Engine, this: Ptr) {
    e.call(0x00fd_f05c, &args![this]);
}

// Typed from 0082f1f0
pub fn invoke_leave_critical_section(e: &mut Engine, this: Ptr) {
    e.call(0x00fd_f100, &args![this]);
}

// Typed from 0082f610
pub fn fam_thread_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FAM_THREAD_VTABLE: u32 = 0x0107_cbe8;
    const OFFSET_34: u32 = 0x34;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_40: u32 = 0x40;
    const OFFSET_44: u32 = 0x44;
    const OFFSET_48: u32 = 0x48;
    let at = this.addr();
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6360,
        crate::bs_core::bsthread_xenon::bs_thread_bs_thread(e, crate::word_as(this))
    );
    e.mem.set_u32(at, FAM_THREAD_VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(at + OFFSET_34))
    );
    e.mem.set_u32(at + FIELD_3C, 1);
    let event = e.call(0x00fd_f0cc, &args![0u32, 0u32, 0u32, 0u32]).u32();
    e.mem.set_u32(at + OFFSET_30, event);
    e.mem.set_u32(at + OFFSET_40, 0);
    e.mem.set_u32(at + OFFSET_44, 0);
    let word = crate::forms::unplaced_a_005::read_word_24(e, this);
    e.mem.set_u32(at + OFFSET_48, word);
    this
}

// Typed from 0082f760
pub fn set_event_invoke_memcpy(e: &mut Engine, this: Ptr, source: Ptr) {
    const OFFSET_34: u32 = 0x34;
    const ARGUMENT_3: u32 = 8;
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET_34)),
            crate::word_as(source),
            crate::word_as(ARGUMENT_3)
        )
    );
    let event = e.mem.u32(this.addr().wrapping_add(OFFSET_30));
    e.call(0x00fd_f0d0, &args![event]);
}

// Typed from 00831f40
pub fn query_member_forward(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    const OFFSET_104: u32 = 0x104;
    let member = this.addr().wrapping_add(OFFSET_104);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_c990,
        crate::dispatch::runtime_objects::e_pointer_query_e_pointer(
            e,
            crate::word_as(member),
            crate::word_as(first),
            crate::word_as(second)
        )
    ))
    .u32()
}

// Typed from 00831fb0
pub fn cbsa_reader_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_cdac;
    const FIELD_C: u32 = 0xc;
    const VTABLE_AT_C: u32 = 0x0107_cd6c;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_AT_10: u32 = 0x0107_cd54;
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(FIELD_C), VTABLE_AT_C);
    e.mem
        .set_u32(this.addr().wrapping_add(OFFSET_10), VTABLE_AT_10);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_dc10,
        crate::dispatch::operations::c_async_reader_destruct(e, crate::word_as(this))
    );
}

// Typed from 00837500
pub fn impact_mixer_initialize_globals(e: &mut Engine) {
    const FLAG: u32 = 0x011d_d85c;
    e.mem.set_u8(FLAG, 0);
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_9ab0,
        crate::audio::impactmixer::impact_mixer_init_footsteps(e)
    );
}

// Typed from 0083b5e0
pub fn impactmixer_construct(e: &mut Engine, this: Ptr, argument: u32) -> Ptr {
    const VTABLE: u32 = 0x0107_d9c4;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0083_b640,
        crate::main_unit::methods::impactmixer_construct(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 0083b710
pub fn impactmixer_destruct(e: &mut Engine, this: Ptr) {
    const MAP_BASE_VTABLE: u32 = 0x0107_d9e4;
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

// Typed from 008411f0
pub fn bgs_reconstruct_forms_map_destruct(e: &mut Engine, this: Ptr) {
    const FORMS_MAP_VTABLE: u32 = 0x0107_e930;
    e.mem.set_u32(this.addr(), FORMS_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_4470,
        crate::ai::operations::ni_t_map_base_destruct(e, crate::word_as(this))
    );
}

// Typed from 00843170
pub fn bgsreconstructformsinallfilesmap_clear_field_4(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
}

// Typed from 00844070
pub fn bgsreconstructformsinallfilesmap_construct(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const FORMS_MAP_NITMAP_VTABLE: u32 = 0x0107_ebc8;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_4590,
        crate::ai::ai_059::fn_00844590(e, crate::word_as(this), crate::word_as(bucket_count))
    );
    e.mem.set_u32(this.addr(), FORMS_MAP_NITMAP_VTABLE);
    this
}

// Typed from 008440a0
pub fn bgsreconstructformsinallfilesmap_construct_2(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
) -> Ptr {
    const CELLS_MAP_NITMAP_VTABLE: u32 = 0x0107_ebe8;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_4690,
        crate::ai::ai_059::fn_00844690(e, crate::word_as(this), crate::word_as(bucket_count))
    );
    e.mem.set_u32(this.addr(), CELLS_MAP_NITMAP_VTABLE);
    this
}

// Typed from 00844160
pub fn bgsreconstructformsinallfilesmap_query_array_element(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_50d0,
        crate::pathing::search::entry_8(e, crate::word_as(this), crate::word_as(index))
    )
}

// Typed from 008447e0
pub fn bgsreconstructformsinallfilesmap_destruct(e: &mut Engine, this: Ptr) {
    const CELLS_MAP_NITMAP_VTABLE: u32 = 0x0107_ebe8;
    e.mem.set_u32(this.addr(), CELLS_MAP_NITMAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4840,
        crate::dispatch::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 008448e0
pub fn bgsreconstructformsinallfilesmap_destruct_2(e: &mut Engine, this: Ptr) {
    const SUB_BLOCKS_MAP_NITMAP_VTABLE: u32 = 0x0107_ec08;
    e.mem.set_u32(this.addr(), SUB_BLOCKS_MAP_NITMAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4940,
        crate::dispatch::lifecycle::destruct_2(e, crate::word_as(this))
    );
}

// Typed from 008449e0
pub fn bgsreconstructformsinallfilesmap_destruct_3(e: &mut Engine, this: Ptr) {
    const CELL_BLOCKS_MAP_NITMAP_VTABLE: u32 = 0x0107_ec28;
    e.mem.set_u32(this.addr(), CELL_BLOCKS_MAP_NITMAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4a40,
        crate::dispatch::lifecycle::destruct_3(e, crate::word_as(this))
    );
}

// Typed from 00844a90
pub fn bgsreconstructformsinallfilesmap_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0107_ed08;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_53a0,
        crate::save::run_00845230::fn_008453a0(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00844ac0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0107_ed08;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00844e20
pub fn bgsreconstructformsinallfilesmap_destruct_4(e: &mut Engine, this: Ptr) {
    const FILE_MAP_VTABLE: u32 = 0x0107_ec48;
    e.mem.set_u32(this.addr(), FILE_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0084_4e80,
        crate::dispatch::lifecycle::destruct_4(e, crate::word_as(this))
    );
}

// Typed from 00867180
pub fn bgsmovieplayer_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_2564;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_15e0,
        crate::draw::movie::destroy_player(e, crate::word_as(this))
    );
}

// Typed from 00867290
pub fn bgs_movie_player_get_device(e: &mut Engine, _this: Ptr) -> u32 {
    let renderer = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c020,
        crate::cell_refs::fields::renderer_read_u32_at_288(e, crate::word_as(renderer))
    )
    .addr()
}

// Typed from 008672b0
pub fn bgs_movie_player_lock_renderer(e: &mut Engine, _this: Ptr) -> u32 {
    let renderer = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    );
    e.call(0x004a_0370, &args![renderer]).u32()
}

// Typed from 008672d0
pub fn bgs_movie_player_unlock_renderer(e: &mut Engine, _this: Ptr) -> u32 {
    let renderer = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    );
    e.call(0x004a_03c0, &args![renderer]).u32()
}

// Typed from 0087a060
pub fn seen_data_save_game(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const TES_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 0x20;
    let game = e.mem.u32(TES_SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(this.addr().wrapping_add(OFFSET_4)),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 0087a090
pub fn seen_data_load_game(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const TES_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 0x20;
    let game = e.mem.u32(TES_SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(this.addr().wrapping_add(OFFSET_4)),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 0087a6b0
pub fn bs_packed_task_queue_thread_begin_input(e: &mut Engine, this: Ptr) {
    let queue = Ptr::<()>::new(e.mem.u32(this.addr()));
    e.call(0x0086_c600, &args![queue]);
}

// Typed from 0087a6d0
pub fn invoke_queue_end_input(e: &mut Engine, this: Ptr) {
    let queue = Ptr::<()>::new(e.mem.u32(this.addr()));
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_cdd0,
        crate::main_unit::unit::fn_0086cdd0(e, crate::word_as(queue))
    );
}

// Typed from 0087a6f0
pub fn begin_secondary_queue_input(e: &mut Engine, this: Ptr) {
    const P_SECONDARY_QUEUE: u32 = 4;
    let queue = Ptr::<()>::new(e.mem.u32(this.addr() + P_SECONDARY_QUEUE));
    e.call(0x0086_c600, &args![queue]);
}

// Typed from 0087a710
pub fn end_secondary_queue_input(e: &mut Engine, this: Ptr) {
    const P_SECONDARY_QUEUE: u32 = 4;
    let queue = Ptr::<()>::new(e.mem.u32(this.addr() + P_SECONDARY_QUEUE));
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_cdd0,
        crate::main_unit::unit::fn_0086cdd0(e, crate::word_as(queue))
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_c3d0, player_character_get_b_telekinesis_selected(Ptr) -> u8),
        entry!(0x0080_2c50, ni_t_map_base_destruct(Ptr)),
        entry!(0x0082_efb0, falloutaudio_destruct(Ptr)),
        entry!(0x0082_f1b0, invoke_enter_critical_section(Ptr)),
        entry!(0x0082_f1f0, invoke_leave_critical_section(Ptr)),
        entry!(0x0082_f610, fam_thread_construct(Ptr) -> Ptr),
        entry!(0x0082_f760, set_event_invoke_memcpy(Ptr, Ptr)),
        entry!(0x0083_1f40, query_member_forward(Ptr, u32, u32) -> u32),
        entry!(0x0083_1fb0, cbsa_reader_destruct(Ptr)),
        entry!(0x0083_7500, impact_mixer_initialize_globals()),
        entry!(0x0083_b5e0, impactmixer_construct(Ptr, u32) -> Ptr),
        entry!(0x0083_b710, impactmixer_destruct(Ptr)),
        entry!(0x0084_11f0, bgs_reconstruct_forms_map_destruct(Ptr)),
        entry!(
            0x0084_3170,
            bgsreconstructformsinallfilesmap_clear_field_4(Ptr)
        ),
        entry!(0x0084_4070, bgsreconstructformsinallfilesmap_construct(Ptr, u32) -> Ptr),
        entry!(0x0084_40a0, bgsreconstructformsinallfilesmap_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0084_4160, bgsreconstructformsinallfilesmap_query_array_element(Ptr, u32) -> u32),
        entry!(0x0084_47e0, bgsreconstructformsinallfilesmap_destruct(Ptr)),
        entry!(
            0x0084_48e0,
            bgsreconstructformsinallfilesmap_destruct_2(Ptr)
        ),
        entry!(
            0x0084_49e0,
            bgsreconstructformsinallfilesmap_destruct_3(Ptr)
        ),
        entry!(0x0084_4a90, bgsreconstructformsinallfilesmap_construct_3(Ptr) -> Ptr),
        entry!(0x0084_4ac0, bs_simple_array_destruct(Ptr)),
        entry!(
            0x0084_4e20,
            bgsreconstructformsinallfilesmap_destruct_4(Ptr)
        ),
        entry!(0x0086_7180, bgsmovieplayer_destruct(Ptr)),
        entry!(0x0086_7290, bgs_movie_player_get_device(Ptr) -> u32),
        entry!(0x0086_72b0, bgs_movie_player_lock_renderer(Ptr) -> u32),
        entry!(0x0086_72d0, bgs_movie_player_unlock_renderer(Ptr) -> u32),
        entry!(0x0087_a060, seen_data_save_game(Ptr, u32)),
        entry!(0x0087_a090, seen_data_load_game(Ptr, u32)),
        entry!(0x0087_a6b0, bs_packed_task_queue_thread_begin_input(Ptr)),
        entry!(0x0087_a6d0, invoke_queue_end_input(Ptr)),
        entry!(0x0087_a6f0, begin_secondary_queue_input(Ptr)),
        entry!(0x0087_a710, end_secondary_queue_input(Ptr)),
    ]
}
