//! Engine callbacks for utility, shader, thread and movie vtables.
use super::tile::{allocate, deallocate};
use engine_core::prelude::*;

const MANAGER: u32 = 0x011f_6238;

fn bind_member_pass(e: &mut Engine, this: Ptr, offset: u32) -> Ret {
    let pass = e.mem.u32(this.addr() + offset);
    e.vcall(this.addr(), 0x128, &args![pass])
}

fn run_stages(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ret {
    e.vcall(this.addr(), first, &args![]);
    e.vcall(this.addr(), second, &args![])
}

fn set_movie_pause(e: &mut Engine, this: Ptr, paused: bool) -> u32 {
    let bink = e.mem.u32(this.addr());
    e.call(0x00fd_f3b0, &args![bink, u32::from(paused)]).u32()
}

// Typed from 00a0c7a0
pub fn clear_tile_list(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_83e0, crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(this)); registers this);
}

// Typed from 00a1bbd0
pub fn destroy_text_list(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_8370, crate::bs_audio::bsaudiomanager::fn_00ae8370(e, crate::word_as(this)); registers this);
}

// Typed from 00a1bc20
pub fn clear_text_list(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a1_c2d0,
        super::templates::clear_text_nodes(e, this)
    );
}

// Typed from 00a1c020
pub fn allocate_button_icons(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    allocate(e, count.wrapping_mul(32))
}

// Typed from 00a1c050
pub fn resize_button_icons(e: &mut Engine, _this: Ptr, block: u32, count: u32) -> u32 {
    e.call(0x00aa_4150, &args![MANAGER, block, count.wrapping_shl(5)])
        .u32()
}

// Typed from 00a1cb60
pub fn store_xml(e: &mut Engine, name: Ptr, storage: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_c900,
        crate::dispatch::tile_graph::set_at(
            e,
            Ptr::new(0x011f_34f4),
            crate::word_as(name),
            crate::word_as(storage)
        )
    );
}

// Typed from 00a1f140
pub fn make_menu_node(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_f3b0,
        crate::dispatch::tile_rect::make_node(e, crate::word_as(this))
    )
    .cast()
}

// Typed from 00af2400
pub fn clear_awards(e: &mut Engine, this: u32) {
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_83e0, crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(this)); registers this);
}

// Typed from 00af28d0
pub fn report_dlc(e: &mut Engine, _this: u32, _unused: u32, callback: u32, value: u32) -> u8 {
    e.call(callback, &args![0u32, 0u32, value]);
    1
}

// Typed from 00af2f40
pub fn poll_save(e: &mut Engine, this: u32) -> u32 {
    e.vcall(this, 0x8, &args![]).u32()
}

// Typed from 00af3660
pub fn poll_strings(e: &mut Engine, this: u32) -> u32 {
    e.vcall(this, 0x8, &args![]).u32()
}

// Typed from 00af3920
pub fn poll_cache(e: &mut Engine, this: u32) -> u32 {
    e.vcall(this, 0x8, &args![]).u32()
}

// Typed from 00af39e0
pub fn poll_game_data(e: &mut Engine, this: u32) -> u32 {
    e.vcall(this, 0x8, &args![]).u32()
}

// Typed from 00afc080
pub fn seek_compressed(e: &mut Engine, this: Ptr, offset: u32, _unused_2: u32) {
    e.vcall(this.addr(), 0x44, &args![0u32, offset]);
}

// Typed from 00afcd10
pub fn allocate_hashes(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    allocate(e, count.wrapping_mul(4))
}

// Typed from 00afcd40
pub fn free_hashes(e: &mut Engine, _this: Ptr, buffer: u32) -> u32 {
    e.call(0x00aa_4060, &args![MANAGER, buffer]).u32()
}

// Typed from 00afcd60
pub fn resize_hashes(e: &mut Engine, _this: Ptr, buffer: u32, count: u32) -> u32 {
    e.call(0x00aa_4150, &args![MANAGER, buffer, count << 2])
        .u32()
}

// Typed from 00b00800
pub fn create_game_directory(e: &mut Engine, path: u32) -> u32 {
    let made = e.call(0x00fd_f0b8, &args![path, 0u32]).u32();
    if made != 0 {
        0
    } else {
        4
    }
}

// Typed from 00b02360
pub fn delete_task_object(e: &mut Engine, _this: u32, object: u32) {
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

// Typed from 00b02420
pub fn resume_workers(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut i = 0;
    while i < e.mem.u32(base + 0x1c) {
        let handle = e.mem.u32(base + 0x20 + 4 * i);
        e.call(0x00fd_f158, &args![handle]);
        i += 1;
    }
}

// Typed from 00b603d0
pub fn allocate_map_entry(e: &mut Engine) -> u32 {
    allocate(e, 12)
}

// Typed from 00b63070
pub fn finish_accumulation(e: &mut Engine, this: Ptr) -> Ret {
    run_stages(e, this, 0xa8, 0xac)
}

// Typed from 00ba5ed0
pub fn particle_aspect(e: &mut Engine, _this: Ptr, _unused_0: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_5320,
        crate::shader::effect_passes::set_aspect(e)
    );
}

// Typed from 00bb9540
pub fn load_effect_stages(e: &mut Engine, this: Ptr) -> u32 {
    run_stages(e, this, 0x14c, 0x150).u32()
}

// Typed from 00bc0920
pub fn load_effect_programs(e: &mut Engine, this: Ptr) {
    run_stages(e, this, 0x13c, 0x140);
}

// Typed from 00bc0c50
pub fn release_bolt_indices(e: &mut Engine) {
    let block = e.global::<u32>(0x0120_1f4c);
    if block != 0 {
        deallocate(e, block);
    }
    e.set_global(0x0120_1f4c, 0u32);
}

// Typed from 00bc0c70
pub fn bind_bolt_pass(e: &mut Engine, this: Ptr) -> Ret {
    bind_member_pass(e, this, 0x168)
}

// Typed from 00bc4600
pub fn reset_beam(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x00be_0870,
        super::unplaced_b_g4_a::fn_00be0870(e, this);
        registers this
    )
    .u32()
}

// Typed from 00bc4810
pub fn bind_beam_pass(e: &mut Engine, this: Ptr) {
    bind_member_pass(e, this, 0xb4);
}

// Typed from 00bc5030
pub fn load_beam_stages(e: &mut Engine, this: Ptr) -> u32 {
    run_stages(e, this, 0x140, 0x144).u32()
}

// Typed from 00bc5050
pub fn load_beam_programs(e: &mut Engine, this: Ptr) {
    run_stages(e, this, 0x13c, 0x148);
}

// Typed from 00bd2720
pub fn load_shader_five(e: &mut Engine, this: Ptr) {
    e.vcall(this.addr(), 0x13c, &args![]);
}

// Typed from 00bd2b40
pub fn bind_shader_five(e: &mut Engine, this: Ptr) {
    bind_member_pass(e, this, 0x84);
}

// Typed from 00bd5320
pub fn bind_distant_lod(e: &mut Engine, this: Ptr) {
    bind_member_pass(e, this, 0x6c);
}

// Typed from 00bd9150
pub fn free_shader_block(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr());
    deallocate(e, block);
}

// Typed from 00be0ce0
pub fn bind_base_pass(e: &mut Engine, this: Ptr) -> Ret {
    bind_member_pass(e, this, 0x5c)
}

// Typed from 00be0e30
pub fn free_shader_data(e: &mut Engine, _this: u32, data: u32) -> u32 {
    deallocate(e, data);
    0
}

// Typed from 00c3a180
pub fn clear_scripts(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00c3a1d0
pub fn clear_counted_list(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::scene_node::FAMILY,
        0x00c3_a2e0,
        crate::scene_node::pointer_list::clear_room_list(e, this)
    );
}

// Typed from 00c42f50
pub fn resume_worker(e: &mut Engine, this: Ptr) {
    let thread = e.mem.u32(this.addr() + 0x04);
    e.call(0x00fd_f158, &args![thread]);
}

// Typed from 00c516d0
pub fn destroy_tasklet_data(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0ec0,
        crate::archives::file_cache::destroy_tasklet_data(e, crate::word_as(this))
    );
}

// Typed from 00c53cd0
pub fn register_bone_loader(e: &mut Engine) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4900,
        crate::nimain::stream::register_loader(e, 0x010c_1318, 0x00c5_37f0)
    );
}

// Typed from 00c61450
pub fn load_integers(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_9a90,
        crate::dispatch::unplaced_b_g2::array_extra_data_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00ec16b0
pub fn play_sequence(e: &mut Engine, parameter: u32) -> u32 {
    let settings = e.mem.u32(0x0126_fac4);
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_2760,
        crate::draw::movie::play_sequence(e, crate::word_as(settings), crate::word_as(parameter))
    );
    0
}

// Typed from 00ec1a40
pub fn allocate_movie_map_entry(e: &mut Engine, _this: Ptr) -> u32 {
    allocate(e, 12)
}

// Typed from 00ec1a60
pub fn release_movie_map_entry(e: &mut Engine, _this: Ptr, item: u32) -> u32 {
    e.mem.set_u32(item.wrapping_add(8), 0);
    e.call(0x00aa_4060, &args![MANAGER, item]).u32()
}

// Typed from 00ec1f20
pub fn reset_movie(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_1570,
        crate::draw::movie::reset(e, crate::word_as(this))
    );
    this
}

// Typed from 00ec1f40
pub fn close_movie(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_1020,
        crate::draw::movie::close(e, crate::word_as(this))
    );
}

// Typed from 00ec1fb0
pub fn pause_movie(e: &mut Engine, this: Ptr) -> u32 {
    set_movie_pause(e, this, true)
}

// Typed from 00ec1fd0
pub fn resume_movie(e: &mut Engine, this: Ptr) -> u32 {
    set_movie_pause(e, this, false)
}

// Typed from 00ec20a0
pub fn release_movie_buffer(e: &mut Engine, block: u32) {
    deallocate(e, block);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a0_c7a0, clear_tile_list(Ptr)),
        entry!(0x00a1_bbd0, destroy_text_list(Ptr)),
        entry!(0x00a1_bc20, clear_text_list(Ptr)),
        entry!(0x00a1_c020, allocate_button_icons(Ptr, u32) -> u32),
        entry!(0x00a1_c050, resize_button_icons(Ptr, u32, u32) -> u32),
        entry!(0x00a1_cb60, store_xml(Ptr, Ptr)),
        entry!(0x00a1_f140, make_menu_node(Ptr) -> Ptr),
        entry!(0x00af_2400, clear_awards(u32)),
        entry!(0x00af_28d0, report_dlc(u32, u32, u32, u32) -> u8),
        entry!(0x00af_2f40, poll_save(u32) -> u32),
        entry!(0x00af_3660, poll_strings(u32) -> u32),
        entry!(0x00af_3920, poll_cache(u32) -> u32),
        entry!(0x00af_39e0, poll_game_data(u32) -> u32),
        entry!(0x00af_c080, seek_compressed(Ptr, u32, u32)),
        entry!(0x00af_cd10, allocate_hashes(Ptr, u32) -> u32),
        entry!(0x00af_cd40, free_hashes(Ptr, u32) -> u32),
        entry!(0x00af_cd60, resize_hashes(Ptr, u32, u32) -> u32),
        entry!(0x00b0_0800, create_game_directory(u32) -> u32),
        entry!(0x00b0_2360, delete_task_object(u32, u32)),
        entry!(0x00b0_2420, resume_workers(Ptr)),
        entry!(0x00b6_03d0, allocate_map_entry() -> u32),
        entry!(0x00b6_3070, finish_accumulation(Ptr) -> Ret),
        entry!(0x00ba_5ed0, particle_aspect(Ptr, u32)),
        entry!(0x00bb_9540, load_effect_stages(Ptr) -> u32),
        entry!(0x00bc_0920, load_effect_programs(Ptr)),
        entry!(0x00bc_0c50, release_bolt_indices()),
        entry!(0x00bc_0c70, bind_bolt_pass(Ptr) -> Ret),
        entry!(0x00bc_4600, reset_beam(Ptr) -> u32),
        entry!(0x00bc_4810, bind_beam_pass(Ptr)),
        entry!(0x00bc_5030, load_beam_stages(Ptr) -> u32),
        entry!(0x00bc_5050, load_beam_programs(Ptr)),
        entry!(0x00bd_2720, load_shader_five(Ptr)),
        entry!(0x00bd_2b40, bind_shader_five(Ptr)),
        entry!(0x00bd_5320, bind_distant_lod(Ptr)),
        entry!(0x00bd_9150, free_shader_block(Ptr)),
        entry!(0x00be_0ce0, bind_base_pass(Ptr) -> Ret),
        entry!(0x00be_0e30, free_shader_data(u32, u32) -> u32),
        entry!(0x00c3_a180, clear_scripts(Ptr)),
        entry!(0x00c3_a1d0, clear_counted_list(Ptr)),
        entry!(0x00c4_2f50, resume_worker(Ptr)),
        entry!(0x00c5_16d0, destroy_tasklet_data(Ptr)),
        entry!(0x00c5_3cd0, register_bone_loader()),
        entry!(0x00c6_1450, load_integers(Ptr, Ptr)),
        entry!(0x00ec_16b0, play_sequence(u32) -> u32),
        entry!(0x00ec_1a40, allocate_movie_map_entry(Ptr) -> u32),
        entry!(0x00ec_1a60, release_movie_map_entry(Ptr, u32) -> u32),
        entry!(0x00ec_1f20, reset_movie(Ptr) -> Ptr),
        entry!(0x00ec_1f40, close_movie(Ptr)),
        entry!(0x00ec_1fb0, pause_movie(Ptr) -> u32),
        entry!(0x00ec_1fd0, resume_movie(Ptr) -> u32),
        entry!(0x00ec_20a0, release_movie_buffer(u32)),
    ]
}
