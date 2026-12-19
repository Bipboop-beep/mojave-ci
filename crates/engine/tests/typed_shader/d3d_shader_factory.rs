//! Differential tests for `d3d_shader_factory` (`gamebryo-052`, 47 functions).

use super::d3d_shaders_core::{make_counted, setup_base, OBJ_SLOT_BASE, OBJ_VT};
use super::program_factory::{self, FactoryDiff};
use crate::configure::Configure;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_shader_factory, SHADER};

fn setup_factory_world(e: &mut Engine) {
    super::dx9_renderer::install_sync(e);
    e.register(0x00fd_f1d0, |_, _| 1u32.into_ret());
    e.map(0x0118_8000, 0x1000);
    setup_base(e);
    for page in [0x0109_4000u32, 0x010f_0000, 0x011f_6000] {
        e.map(page, 0x1000);
    }
    for slot in [0x00fd_f054u32, 0x00fd_f058, 0x00fd_f05c, 0x00fd_f100] {
        e.register(slot, |_, _| Ret::default());
    }
}

#[test]
fn sprintf_versions_and_program_directories() {
    Diff::new((0x00a3_05b0, d3d_shader_factory::ni_sprintf_entry as AbiFn))
        .family(&SHADER)
        .goes_by_address(&[0x00ec_6bb5])
        .inputs(&[Input::Of(&[0, 8])])
        .setup(|e, c| {
            setup_factory_world(e);
            e.register(0x00ec_6bb5, |e, a| {
                e.mem.set_cstr(a[0], b"ab");
                2u32.into_ret()
            });
            let buf = e.mem.alloc(0x10);
            e.mem.write(buf, &[0x55; 0x10]);
            vec![buf, c.word(0), 0x99, 3, 4]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_1eb0,
        d3d_shader_factory::get_minor_pixel_shader_version(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0, 0xffff_0203])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1ec0,
        d3d_shader_factory::create_pixel_shader_version(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0, 2, 1])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1ee0,
        d3d_shader_factory::get_major_pixel_shader_version(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0, 0xffff_0301])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1ef0,
        d3d_shader_factory::create_vertex_shader_version(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0, 3, 0])
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_1f10, d3d_shader_factory::get_instance() -> u32))
        .family(&SHADER)
        .setup(|e, _| {
            setup_factory_world(e);
            e.mem.set_u32(0x0126_fa0c, 0x1234_5678);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_1fc0,
        d3d_shader_factory::get_renderer_string(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0])
    .run()
    .assert_same();

    let configure = |position: bool| {
        move |diff: Diff| {
            diff.factory_families()
                .inputs(&[Input::Of(&[0, 1, 2])])
                .setup(move |e, c| {
                    let factory = directory_factory(e, c.word(0));
                    let arg = if position {
                        let pos = e.mem.alloc(4);
                        e.mem.set_u32(pos, e.mem.u32(factory + 8));
                        pos
                    } else {
                        program_factory::alloc_cstr(e, b"shaders")
                    };
                    vec![0, arg]
                })
        }
    };
    Diff::new(entry!(
        0x00e9_1f20,
        d3d_shader_factory::get_first_program_directory(Ptr, u32) -> u32
    ))
    .with(configure(true))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_1f40,
        d3d_shader_factory::get_next_program_directory(Ptr, u32) -> u32
    ))
    .with(configure(true))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_1f60,
        d3d_shader_factory::add_program_directory(Ptr, u32) -> u32
    ))
    .with(configure(false))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_1f80,
        d3d_shader_factory::remove_program_directory(Ptr, u32) -> u32
    ))
    .with(configure(false))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1fa0,
        d3d_shader_factory::remove_all_program_directories(Ptr) -> u32
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        directory_factory(e, c.word(0));
        vec![0]
    })
    .run()
    .assert_same();
}

fn directory_factory(e: &mut Engine, mode: u32) -> u32 {
    program_factory::setup_world(e);
    let factory = e.mem.alloc(0x1c);
    if mode != 0 {
        e.mem.set_u32(program_factory::FACTORY_INSTANCE, factory);
    }
    if mode == 2 {
        let name = program_factory::alloc_cstr(e, b"shaders");
        let other = program_factory::alloc_cstr(e, b"other");
        program_factory::make_pointer_list(e, factory + 8, &[name, other]);
    }
    factory
}

#[test]
fn factory_lifecycle_maps_and_destructors() {
    Diff::new(entry!(0x00e9_2cf0, d3d_shader_factory::construct(Ptr) -> Ptr))
        .family(&SHADER)
        .goes_by_address(&[0x00aa_0390, 0x00aa_1070, 0x00ec_61c0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_factory_world(e);
            e.register(0x00aa_0390, |_, a| a[0].into_ret());
            let ok = c.word(0) != 0;
            e.register_double(0x00aa_3e40, move |e, a| {
                if ok {
                    e.mem.alloc(a[1]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
            e.register(0x00ec_61c0, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0x100);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_2e60, d3d_shader_factory::sdm_init()))
        .family(&SHADER)
        .goes_by_address(&[
            0x00aa_13e0,
            0x00aa_0390,
            0x00aa_1070,
            0x00ec_61c0,
            0x00a2_9680,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_factory_world(e);
            e.register(0x00aa_0390, |_, a| a[0].into_ret());
            e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
            e.register(0x00ec_61c0, |_, a| a[0].into_ret());
            e.register(0x00a2_9680, |_, _| Ret::default());
            let mode = c.word(0);
            e.register_double(0x00aa_13e0, move |e, a| {
                if mode == 1 {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            if mode == 2 {
                e.mem.set_u32(0x0126_fa0c, 0x9999);
                e.mem.set_u32(0x011f_6044, 0x9999);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_2080, d3d_shader_factory::sdm_shutdown()))
        .family(&SHADER)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_factory_world(e);
            if c.word(0) != 0 {
                let fac = e.mem.alloc(8);
                e.mem.set_u32(fac, OBJ_VT);
                e.mem.set_u32(0x0126_fa0c, fac);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_2dc0, d3d_shader_factory::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[0x00b6_01a0, 0x00aa_05a0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_factory_world(e);
            e.register(0x00b6_01a0, |_, _| Ret::default());
            e.register(0x00aa_05a0, |_, _| Ret::default());
            let this = e.mem.alloc(0x100);
            if c.word(0) != 0 {
                let m1 = e.mem.alloc(0x14);
                let m2 = e.mem.alloc(0x14);
                e.mem.set_u32(m1, OBJ_VT);
                e.mem.set_u32(m2, OBJ_VT);
                e.mem.set_u32(this + 0x28, m1);
                e.mem.set_u32(this + 0x30, m2);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_2e30,
        d3d_shader_factory::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00b6_01a0, 0x00aa_05a0, 0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_factory_world(e);
        for addr in [0x00b6_01a0, 0x00aa_05a0, 0x00aa_1460] {
            e.register(addr, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x100);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2590,
        d3d_shader_factory::keys_equal(Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|_, c| vec![0, 1, c.word(0)])
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[0x00aa_10f0, 0x00b6_01a0])
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                setup_factory_world(e);
                e.register(0x00aa_10f0, |_, _| Ret::default());
                e.register(0x00b6_01a0, |_, _| Ret::default());
                let item = e.mem.alloc(0xc);
                e.mem.set_u32(item + 4, 0x7777);
                let buckets = e.mem.alloc(8);
                e.mem.set_u32(buckets, item);
                let map = e.mem.alloc(0x14);
                e.mem.set_u32(map + 4, 2);
                e.mem.set_u32(map + 8, buckets);
                e.mem.set_u8(map + 0x10, c.word(0).to_le_bytes()[0]);
                vec![map]
            })
    };
    Diff::new(entry!(
        0x00e9_2520,
        d3d_shader_factory::shader_string_map_destruct(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_25a0,
        d3d_shader_factory::library_string_map_destruct(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[0x00aa_10f0, 0x00b6_01a0])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_factory_world(e);
                for addr in [0x00aa_10f0, 0x00b6_01a0, 0x00aa_4060] {
                    e.register(addr, |_, _| Ret::default());
                }
                let map = e.mem.alloc(0x14);
                e.mem.set_u32(map + 8, 0x5555);
                vec![map, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00e9_2610,
        d3d_shader_factory::shader_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_2650,
        d3d_shader_factory::shader_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_2690,
        d3d_shader_factory::shader_string_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_26b0,
        d3d_shader_factory::library_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_26f0,
        d3d_shader_factory::library_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_2cd0,
        d3d_shader_factory::library_string_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
}

#[test]
fn pointer_map_ops_and_shader_queries() {
    Diff::new(entry!(
        0x00a4_d5f0,
        d3d_shader_factory::map_base_set_value(Ptr, Ptr, u32, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);
        let old = make_counted(e, 1);
        let val = match c.word(0) {
            0 => 0,
            1 => old,
            _ => make_counted(e, 2),
        };
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 8, old);
        vec![0, item, 0x9999, val]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2760,
        d3d_shader_factory::pointer_map_get_at_ref(Ptr, u32, Ptr) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(OBJ_SLOT_BASE + 4, |_, _| 0u32.into_ret());
        let found = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 8, move |_, _| found.into_ret());
        let val = make_counted(e, 1);
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, 0x55);
        e.mem.set_u32(item + 8, val);
        let buckets = e.mem.alloc(8);
        e.mem.set_u32(buckets, item);
        let map = e.mem.alloc(0x14);
        e.mem.set_u32(map, OBJ_VT);
        e.mem.set_u32(map + 4, 2);
        e.mem.set_u32(map + 8, buckets);
        let out = e.mem.alloc(4);
        if c.word(1) != 0 {
            let value = make_counted(e, 1);
            e.mem.set_u32(out, value);
        }
        vec![map, 0x55, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_27f0,
        d3d_shader_factory::pointer_map_set_at_ref(Ptr, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x0043_a010])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(OBJ_SLOT_BASE + 4, |_, _| 0u32.into_ret());
        let hit = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 8, move |_, _| hit.into_ret());
        e.register(0x0043_a010, |e, _| e.mem.alloc(0xc).into_ret());
        let item = e.mem.alloc(0xc);
        let value = make_counted(e, 1);
        e.mem.set_u32(item + 8, value);
        let buckets = e.mem.alloc(8);
        e.mem.set_u32(buckets, item);
        let map = e.mem.alloc(0x14);
        e.mem.set_u32(map, OBJ_VT);
        e.mem.set_u32(map + 4, 2);
        e.mem.set_u32(map + 8, buckets);
        e.mem.set_u8(map + 0x10, c.word(1).to_le_bytes()[0]);
        let val = make_counted(e, 2);
        vec![map, 0x77, val]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2910,
        d3d_shader_factory::string_map_set_value_ref(Ptr, u32, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_1070, 0x00ec_65a6])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(0x00ec_65a6, |e, a| {
            let s = e.mem.cstr(a[2]);
            e.mem.set_cstr(a[0], &s);
            0u32.into_ret()
        });
        let map = e.mem.alloc(0x14);
        e.mem.set_u8(map + 0x10, c.word(0).to_le_bytes()[0]);
        let item = e.mem.alloc(0xc);
        let key = e.mem.alloc(8);
        e.mem.set_cstr(key, b"abc");
        let val = make_counted(e, 2);
        vec![map, item, key, val]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1e60,
        d3d_shader_factory::set_renderer(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        let sh = e.mem.alloc(8);
        e.mem.set_u32(sh, OBJ_VT);
        e.register_double(OBJ_SLOT_BASE + 0x38, move |_, _| sh.into_ret());
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this, OBJ_VT);
        e.mem
            .set_u32(this + 0x24, if c.word(0) != 0 { 0x100 } else { 0x200 });
        vec![this, 0x100]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1ea0,
        d3d_shader_factory::purge_all_shader_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);

        let this = e.mem.alloc(0x40);
        let renderer = if c.word(0) == 0 {
            0
        } else {
            e.mem.alloc(0xb80)
        };
        e.mem.set_u32(this + 0x24, renderer);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2730,
        d3d_shader_factory::is_default_implementation(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00b4_f580])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);
        let sh = e.mem.alloc(8);
        e.mem.set_u32(sh, OBJ_VT);
        let mode = c.word(0);
        e.register_double(0x00b4_f580, move |_, _| {
            (if mode == 2 { sh } else { 0 }).into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0xe4, |_, _| 1u32.into_ret());
        vec![0, if mode == 0 { 0 } else { sh }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_21d0,
        d3d_shader_factory::find_shader(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ec_6bb5])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(0x00ec_6bb5, |e, a| {
            e.mem.set_cstr(a[0], b"k1");
            2u32.into_ret()
        });
        let hit = u32::from(c.word(0) == 2);
        e.register_double(0x00a5_3c30, move |e, a| {
            if hit != 0 {
                e.mem.set_u32(a[2], 0x5ade);
            }
            hit.into_ret()
        });
        let this = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x28, 0x3000);
        }
        vec![this, 0x4000, 1]
    })
    .goes_by_address(&[0x00a5_3c30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_29c0,
        d3d_shader_factory::insert_shader(Ptr, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a6_2660, 0x00ec_6bb5, 0x00a6_42a0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(0x00ec_6bb5, |e, a| {
            e.mem.set_cstr(a[0], b"s0");
            2u32.into_ret()
        });
        e.register(0x00a6_42a0, |_, _| Ret::default());
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, 0x5000);
        e.register_double(0x00a6_2660, move |_, _| name_slot.into_ret());
        let this = e.mem.alloc(0x40);
        if c.word(0) == 2 {
            e.mem.set_u32(this + 0x28, 0x3000);
        }
        vec![this, if c.word(0) == 0 { 0 } else { 0x6000 }, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_23f0,
        d3d_shader_factory::remove_shader(Ptr, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ec_6bb5, 0x00e9_1fd0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(0x00ec_6bb5, |e, a| {
            e.mem.set_cstr(a[0], b"s0");
            2u32.into_ret()
        });
        e.register(0x00e9_1fd0, |_, _| 1u32.into_ret());
        let this = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x28, 0x3000);
        }
        vec![this, 0x4000, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2460,
        d3d_shader_factory::remove_all_shaders(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00b6_01a0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(0x00b6_01a0, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x28, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn retrieve_release_restore_and_library_ops() {
    Diff::new(entry!(
        0x00e9_20a0,
        d3d_shader_factory::retrieve_shader(Ptr, u32, u32, u8) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_0020, 0x0043_a010, 0x0040_fbe0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(0x00aa_0020, |_, _| 0u32.into_ret());

        let log = e.mem.alloc(8);
        e.mem.set_u32(log, OBJ_VT);
        e.mem.set_u32(0x011f_6388, log);
        let lib = e.mem.alloc(8);
        e.mem.set_u32(lib, OBJ_VT);
        let sh_a = e.mem.alloc(0x30);
        let sh_b = e.mem.alloc(0x30);
        let renderer = e.mem.alloc(0xb80);
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(0x011c_5f58, node);
        let mode = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0x38, move |_, _| lib.into_ret());
        e.register_double(OBJ_SLOT_BASE + 8, move |_, _| {
            (if mode == 3 { sh_a } else { 0 }).into_ret()
        });
        e.register_double(OBJ_SLOT_BASE + 0xc, move |_, _| {
            (if mode == 2 { sh_b } else { 0 }).into_ret()
        });
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this, OBJ_VT);
        if mode != 0 {
            e.mem.set_u32(this + 0x24, renderer);
        }
        let name = if mode == 1 {
            0
        } else {
            let n = e.mem.alloc(8);
            e.mem.set_cstr(n, b"sh");
            n
        };
        vec![this, name, 1, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2270,
        d3d_shader_factory::release_shader_from_library(Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);
        let mode = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0xc, move |_, _| {
            (if mode == 2 { 0x5adeu32 } else { 0 }).into_ret()
        });
        let lib = e.mem.alloc(8);
        e.mem.set_u32(lib, OBJ_VT);
        e.register_double(OBJ_SLOT_BASE + 0x38, move |_, _| lib.into_ret());
        e.register(OBJ_SLOT_BASE + 0x10, |_, _| 1u32.into_ret());

        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this, OBJ_VT);
        let name = if mode == 0 {
            0
        } else {
            let n = e.mem.alloc(8);
            e.mem.set_cstr(n, b"sh");
            n
        };
        vec![this, name, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2330,
        d3d_shader_factory::release_shader_from_library_by_shader(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a6_2660])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, 0x4444);
        e.register_double(0x00a6_2660, move |_, _| name_slot.into_ret());

        let sh = e.mem.alloc(0x30);
        e.mem.set_u32(sh, OBJ_VT);
        e.mem.set_u32(sh + 0xc, 3);
        let mode = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0xc, move |_, a| {
            if mode == 2 {
                if a[0] == sh {
                    1u32.into_ret()
                } else {
                    sh.into_ret()
                }
            } else {
                0u32.into_ret()
            }
        });
        let lib = e.mem.alloc(8);
        e.mem.set_u32(lib, OBJ_VT);
        e.register_double(OBJ_SLOT_BASE + 0x38, move |_, _| lib.into_ret());
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this, OBJ_VT);
        vec![this, if mode == 0 { 0 } else { sh }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2470,
        d3d_shader_factory::restore_all_shader_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x0043_a010, 0x0040_fbe0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);

        let sh = e.mem.alloc(0x30);
        e.mem.set_u32(sh, OBJ_VT);
        let renderer = e.mem.alloc(0xb80);
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(0x011c_5f58, node);
        e.register_double(0x00b5_7f20, move |e, a| {
            e.mem.set_u32(a[1], 0);
            e.mem.set_u32(a[3], sh);
            Ret::default()
        });
        let item = e.mem.alloc(0xc);
        let buckets = e.mem.alloc(8);
        e.mem.set_u32(buckets, item);
        let map = e.mem.alloc(0x14);
        e.mem.set_u32(map + 4, 2);
        e.mem.set_u32(map + 8, buckets);
        let this = e.mem.alloc(0x40);
        if c.word(0) >= 1 {
            e.mem.set_u32(this + 0x24, renderer);
        }
        if c.word(0) == 2 {
            e.mem.set_u32(this + 0x28, map);
        }
        vec![this]
    })
    .goes_by_address(&[0x00b5_7f20])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2a40,
        d3d_shader_factory::insert_library(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00d4_7a30, 0x0043_a010])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(0x00d4_7a30, |_, _| 0x4444u32.into_ret());
        e.register(0x0043_a010, |e, _| e.mem.alloc(0xc).into_ret());
        let buckets = e.mem.alloc(8);
        let map = e.mem.alloc(0x14);
        e.mem.set_u32(map, OBJ_VT);
        e.mem.set_u32(map + 4, 2);
        e.mem.set_u32(map + 8, buckets);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x30, map);
        let lib = if c.word(0) != 0 {
            make_counted(e, 1)
        } else {
            0
        };
        vec![this, lib]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2a70,
        d3d_shader_factory::find_library(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        let hit = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 8, move |_, _| hit.into_ret());
        let lib = make_counted(e, 2);
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 8, lib);
        let buckets = e.mem.alloc(8);
        e.mem.set_u32(buckets, item);
        let map = e.mem.alloc(0x14);
        e.mem.set_u32(map, OBJ_VT);
        e.mem.set_u32(map + 4, 2);
        e.mem.set_u32(map + 8, buckets);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x30, map);
        vec![this, 0x4444]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2ae0,
        d3d_shader_factory::remove_library(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e9_1fd0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);
        let mode = c.word(0);
        e.register(0x00e9_1fd0, |_, _| 1u32.into_ret());
        e.register_double(OBJ_SLOT_BASE + 8, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        let lib = make_counted(e, if mode == 1 { 1 } else { 2 });
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 8, lib);
        let buckets = e.mem.alloc(8);
        e.mem.set_u32(buckets, item);
        let map = e.mem.alloc(0x14);
        e.mem.set_u32(map, OBJ_VT);
        e.mem.set_u32(map + 4, 2);
        e.mem.set_u32(map + 8, buckets);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x30, map);
        vec![this, 0x4444]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2b50,
        d3d_shader_factory::get_first_library(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_factory_world(e);
        let lib = make_counted(e, 2);
        let this = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            let buckets = e.mem.alloc(8);
            if c.word(0) == 2 {
                let item = e.mem.alloc(0xc);
                e.mem.set_u32(item + 4, 1);
                e.mem.set_u32(item + 8, lib);
                e.mem.set_u32(buckets, item);
            }
            let map = e.mem.alloc(0x14);
            e.mem.set_u32(map, OBJ_VT);
            e.mem.set_u32(map + 4, 2);
            e.mem.set_u32(map + 8, buckets);
            e.mem.set_u32(this + 0x30, map);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2be0,
        d3d_shader_factory::get_next_library(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        let lib = make_counted(e, 2);
        let this = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            let buckets = e.mem.alloc(8);
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item + 4, 1);
            e.mem.set_u32(item + 8, lib);
            e.mem.set_u32(buckets, item);
            let map = e.mem.alloc(0x14);
            e.mem.set_u32(map, OBJ_VT);
            e.mem.set_u32(map + 4, 2);
            e.mem.set_u32(map + 8, buckets);
            e.mem.set_u32(this + 0x2c, item);
            e.mem.set_u32(this + 0x30, map);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_2c40,
        d3d_shader_factory::remove_all_libraries(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00d4_7a30, 0x00e9_1fd0, 0x00b6_01a0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_factory_world(e);
        e.register(0x00d4_7a30, |_, _| 0x4444u32.into_ret());
        e.register(0x00e9_1fd0, |_, _| 1u32.into_ret());
        e.register(0x00b6_01a0, |_, _| Ret::default());
        let lib = make_counted(e, 2);
        let this = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            let buckets = e.mem.alloc(8);
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item + 4, 1);
            e.mem.set_u32(item + 8, lib);
            e.mem.set_u32(buckets, item);
            let map = e.mem.alloc(0x14);
            e.mem.set_u32(map, OBJ_VT);
            e.mem.set_u32(map + 4, 2);
            e.mem.set_u32(map + 8, buckets);
            e.mem.set_u32(this + 0x30, map);
        }
        vec![this]
    })
    .run()
    .assert_same();
}
