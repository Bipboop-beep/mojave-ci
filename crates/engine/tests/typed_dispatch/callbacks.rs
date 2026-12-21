//! The second shader callback must resolve its target again after the first.
use super::configure::Configure;
use super::{forward::ForwardDiff, ret};
use engine_core::{
    prelude::*,
    typed::diff::{Case, Diff, Input},
};
use engine_typed::dispatch::{callbacks, DISPATCH};

fn shader(first: u32, second: Option<u32>) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, c| {
        let object = e.mem.alloc(0x180);
        for i in (4..0x180).step_by(4) {
            e.mem.set_u32(object + i, 0x7263_0000 + i);
        }
        let table = e.mem.alloc(0x160);
        e.mem.set_u32(object, table);
        e.mem.set_u32(table + first, 0x0312_0100);
        let next = e.mem.alloc(0x160);
        if let Some(slot) = second {
            e.mem.set_u32(table + slot, 0x0312_0104);
            e.mem.set_u32(next + slot, 0x0312_0108);
            e.register(0x0312_0104, |_, _| ret(0x7654_4321));
            e.register(0x0312_0108, |_, _| Ret {
                eax: 0x6543,
                edx: 0x2123,
                st0: 3.25,
            });
        }
        let switch = c.word(0) != 0;
        e.register_double(0x0312_0100, move |e, a| {
            if switch {
                e.mem.set_u32(a[0], next);
            }
            Ret {
                eax: 0x8901,
                edx: 0x8221,
                st0: -5.25,
            }
        });
        vec![object]
    }
}

fn indirect_word(target: u32, offset: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, c| {
        let object = e.mem.alloc(16);
        e.mem.set_u32(object + offset, c.word(0));
        e.register(target, |_, _| ret(0x5533_2211));
        vec![object]
    }
}

#[test]
fn menus() {
    Diff::new(entry!(0x00a0_c7a0, callbacks::clear_tile_list(Ptr)))
        .with_forward(1, 0x00ae_83e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_bbd0, callbacks::destroy_text_list(Ptr)))
        .with_forward(1, 0x00ae_8370, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_bc20, callbacks::clear_text_list(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(super::templates::text_nodes)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_c020, callbacks::allocate_button_icons(Ptr, u32) -> u32))
        .with_forward(2, 0x00aa_3e40, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_c050, callbacks::resize_button_icons(Ptr, u32, u32) -> u32))
        .with_forward(3, 0x00aa_4150, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_cb60, callbacks::store_xml(Ptr, Ptr)))
        .with(super::tile_graph::check)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            super::tile_graph::xml_map(e);
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_f140, callbacks::make_menu_node(Ptr) -> Ptr))
        .with(super::tile_rect::check)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let tile = super::tile_rect::make_node_engine(e, c.word(0) != 0, 0, c.word(1) != 0);
            vec![tile.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn utilities() {
    Diff::new(entry!(0x00af_2400, callbacks::clear_awards(u32)))
        .with_forward(1, 0x00ae_83e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_28d0, callbacks::report_dlc(u32, u32, u32, u32) -> u8))
        .family(&DISPATCH)
        .setup(|e, _| {
            e.register(0x0321_0010, |_, _| ret(0));
            vec![0x1111, 0x2222, 0x0321_0010, 0x3333]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2f40, callbacks::poll_save(u32) -> u32))
        .with_virtual(1, 0, 0x8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3660, callbacks::poll_strings(u32) -> u32))
        .with_virtual(1, 0, 0x8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3920, callbacks::poll_cache(u32) -> u32))
        .with_virtual(1, 0, 0x8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_39e0, callbacks::poll_game_data(u32) -> u32))
        .with_virtual(1, 0, 0x8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00af_c080,
        callbacks::seek_compressed(Ptr, u32, u32)
    ))
    .with_virtual(3, 0, 0x44, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00af_cd10, callbacks::allocate_hashes(Ptr, u32) -> u32))
        .with_forward(2, 0x00aa_3e40, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_cd40, callbacks::free_hashes(Ptr, u32) -> u32))
        .with_forward(2, 0x00aa_4060, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_cd60, callbacks::resize_hashes(Ptr, u32, u32) -> u32))
        .with_forward(3, 0x00aa_4150, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_0800, callbacks::create_game_directory(u32) -> u32))
        .with_forward(1, 0x00fd_f0b8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_2360, callbacks::delete_task_object(u32, u32)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let object = e.mem.alloc(4);
            let table = e.mem.alloc(4);
            e.mem.set_u32(object, table);
            e.mem.set_u32(table, 0x0321_0020);
            e.register(0x0321_0020, |_, _| ret(5));
            vec![0x3245, if c.word(0) == 0 { 0 } else { object }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_2420, callbacks::resume_workers(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, c| {
            let manager = e.mem.alloc(0x30);
            e.mem.set_u32(manager + 0x1c, c.word(0));
            for i in 0..3 {
                e.mem.set_u32(manager + 0x20 + 4 * i, 0x5432 + i);
            }
            let stop = c.word(1) != 0;
            e.register_double(0x00fd_f158, move |e, a| {
                if stop && a[0] == 0x5432 {
                    e.mem.set_u32(manager + 0x1c, 1);
                }
                ret(0)
            });
            vec![manager]
        })
        .run()
        .assert_same();
}

#[test]
fn shaders() {
    Diff::new(entry!(0x00b6_03d0, callbacks::allocate_map_entry() -> u32))
        .with_forward(0, 0x00aa_3e40, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_3070, callbacks::finish_accumulation(Ptr) -> Ret))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0xa8, Some(0xac)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_5ed0, callbacks::particle_aspect(Ptr, u32)))
        .with_forward(2, 0x00ba_5320, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_9540, callbacks::load_effect_stages(Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x14c, Some(0x150)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_0920, callbacks::load_effect_programs(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x13c, Some(0x140)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_0c50, callbacks::release_bolt_indices()))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 0x9876])])
        .setup(|e, c| {
            e.map(0x0120_1000, 0x1000);
            e.mem.set_u32(0x0120_1f4c, c.word(0));
            e.register(0x00aa_4060, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_0c70, callbacks::bind_bolt_pass(Ptr) -> Ret))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x128, None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_4600, callbacks::reset_beam(Ptr) -> u32))
        .with_forward(1, 0x00be_0870, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_4810, callbacks::bind_beam_pass(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x128, None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_5030, callbacks::load_beam_stages(Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x140, Some(0x144)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_5050, callbacks::load_beam_programs(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x13c, Some(0x148)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_2720, callbacks::load_shader_five(Ptr)))
        .with_virtual(1, 0, 0x13c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_2b40, callbacks::bind_shader_five(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x128, None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5320, callbacks::bind_distant_lod(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x128, None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_9150, callbacks::free_shader_block(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 0xf345_9817])])
        .setup(indirect_word(0x00aa_4060, 0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00be_0ce0, callbacks::bind_base_pass(Ptr) -> Ret))
        .family(&DISPATCH)
        .inputs(&[Input::Flag])
        .setup(shader(0x128, None))
        .run()
        .assert_same();
    Diff::new(entry!(0x00be_0e30, callbacks::free_shader_data(u32, u32) -> u32))
        .with_forward(2, 0x00aa_4060, false)
        .run()
        .assert_same();
}

#[test]
fn scene() {
    Diff::new(entry!(0x00c3_a180, callbacks::clear_scripts(Ptr)))
        .with_forward(1, 0x004e_d900, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_a1d0, callbacks::clear_counted_list(Ptr)))
        .with_forward(1, 0x00c3_a2e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_2f50, callbacks::resume_worker(Ptr)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 0xf345_9817])])
        .setup(indirect_word(0x00fd_f158, 4))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_16d0, callbacks::destroy_tasklet_data(Ptr)))
        .with_forward(1, 0x00b0_0ec0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_3cd0, callbacks::register_bone_loader()))
        .with_forward(0, 0x00a6_4900, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1450, callbacks::load_integers(Ptr, Ptr)))
        .family(&DISPATCH)
        .goes_by_address(&[0x00a7_b4a0])
        .setup(|e, _| {
            let data = e.mem.alloc(0x14);
            let stream = e.mem.alloc(0x260);
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(data + 0x10, 0x6b6b_6b6b);
            e.mem.set_u32(stream + 0x24c, input);
            e.mem.set_u32(input + 8, 0x0330_0510);
            e.register(0x00a7_b4a0, |_, _| Ret::default());
            e.register(0x0330_0510, |e, a| {
                e.mem.set_u32(a[1], 0);
                Ret {
                    eax: 4,
                    ..Ret::default()
                }
            });
            vec![data, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn movies() {
    Diff::new(entry!(0x00ec_16b0, callbacks::play_sequence(u32) -> u32))
        .goes_by_address(&[0x00ec_2760])
        .family(&DISPATCH)
        .setup(|e, _| {
            e.map(0x0126_f000, 0x1000);
            e.mem.set_u32(0x0126_fac4, 0x5533);
            e.register(0x00ec_2760, |_, _| ret(0x4444));
            vec![0x9922]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_1a40, callbacks::allocate_movie_map_entry(Ptr) -> u32))
        .with_forward(1, 0x00aa_3e40, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_1a60, callbacks::release_movie_map_entry(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let item = e.mem.alloc(12);
            e.mem.set_u32(item + 8, 0x55);
            e.register(0x00aa_4060, |e, a| {
                assert_eq!(e.mem.u32(a[1] + 8), 0);
                ret(0xcd)
            });
            vec![0x1234, item]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_1f20, callbacks::reset_movie(Ptr) -> Ptr))
        .with_forward(1, 0x00ec_1570, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_1f40, callbacks::close_movie(Ptr)))
        .with_forward(1, 0x00ec_1020, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_1fb0, callbacks::pause_movie(Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 0xf345_9817])])
        .setup(indirect_word(0x00fd_f3b0, 0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_1fd0, callbacks::resume_movie(Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 0xf345_9817])])
        .setup(indirect_word(0x00fd_f3b0, 0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_20a0, callbacks::release_movie_buffer(u32)))
        .with_forward(1, 0x00aa_4060, false)
        .run()
        .assert_same();
}
