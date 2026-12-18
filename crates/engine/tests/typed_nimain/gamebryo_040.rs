//! Differential tests for `gamebryo-040` (35 `NiMain` constructors, factories, array setters,
//! SDM table/shutdown helpers, depth-stencil factories, `NiLODData`, `NiShaderDeclaration` and
//! `NiSCMExtraData`).

use super::math_world::{object_world, ROUNDING_BY_THREAD};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{
    alpha_accumulator, ambient_light, depth_stencil_buffer, fog_property, integers_extra_data,
    lod_data, main_sdm, particles, particles_data, scm_extra_data, shader, specular_property,
    NIMAIN,
};

const BY_ADDRESS: &[u32] = &[
    0x0040_fbf0,
    0x00a4_7770,
    0x00a5_aa20,
    0x00a5_d7a0,
    0x00a8_9ab0,
    0x00a8_f190,
    0x00aa_1070,
    0x00aa_10f0,
    0x00aa_13e0,
    0x00b5_7ea0,
    0x00b7_1300,
    0x00ec_658f,
];

const SCRATCH: u32 = 0x0360_0000;
const DEPTH_VTABLE: u32 = 0x010a_2084;
const RENDERER_VTABLE: u32 = 0x0360_1000;
const FAKE_DELETE_THIS: u32 = 0x0360_2000;
const FAKE_DEPTH_SETUP: u32 = 0x0360_2004;
const FAKE_DEPTH_DTOR: u32 = 0x0360_2008;
const FAKE_FIND_FORMAT: u32 = 0x0360_200c;

fn diff_040(diff: Diff) -> Diff {
    diff.family(&NIMAIN)
        .goes_by_address(BY_ADDRESS)
        .control_words(&[MAIN_THREAD])
}

fn setup_040_world(e: &mut Engine, alloc_ok: bool) {
    object_world(e);
    e.map(0x011a_9000, 0x1000);
    e.map(0x011a_c000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    e.map(SCRATCH, 0x1000);
    e.mem.set_u32(SCRATCH, u32::from(alloc_ok));
    e.register(0x00aa_13e0, |e, a| {
        if e.mem.u32(SCRATCH) != 0 {
            e.mem.alloc(a[0].max(4)).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    for addr in [
        0x0040_fbf0u32,
        0x00a4_7600,
        0x00a4_7770,
        0x00a5_aa20,
        0x00a5_d7a0,
        0x00a8_9ab0,
        0x00a8_f190,
        0x00aa_10f0,
        0x00aa_4060,
        0x00b5_7ea0,
        0x00b7_1300,
        0x00ec_658f,
        FAKE_DELETE_THIS,
        FAKE_DEPTH_DTOR,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
}

fn make_ref_object(e: &mut Engine, ref_count: u32) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
    let obj = e.mem.alloc(0x10);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, ref_count);
    obj
}

fn make_pooled_name(e: &mut Engine, ref_count: u32) -> u32 {
    let block = e.mem.alloc(0x18);
    e.mem.set_u32(block, ref_count);
    block + 8
}

#[test]
fn properties_particles_light_and_accumulator_match_translation() {
    Diff::new(entry!(0x00a9_5160, specular_property::create_object() -> Ptr))
        .with(diff_040)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_040_world(e, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_63f0,
        particles_data::construct(Ptr<_>) -> Ptr<_>
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_040_world(e, true);
        let obj = e.mem.alloc(0x70);
        e.mem.write(obj, &[0xcd; 0x70]);
        vec![obj]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff_040(diff)
            .inputs(&[Input::Of(&[0, 0x2222])])
            .setup(|e, c| {
                setup_040_world(e, true);
                let obj = e.mem.alloc(0x70);
                e.mem.set_u32(obj + 0x4c, 0x1111);
                e.mem.set_u32(obj + 0x54, 0x1112);
                e.mem.set_u32(obj + 0x5c, 0x1113);
                e.mem.set_u32(obj + 0x64, 0x1114);
                vec![obj, c.word(0)]
            })
    };
    Diff::new(entry!(0x00a9_6440, particles_data::set_radii(Ptr<_>, u32)))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_6460, particles_data::set_sizes(Ptr<_>, u32)))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a9_6480,
        particles_data::set_rotation_angles(Ptr<_>, u32)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a9_64a0,
        particles_data::set_texture_indices(Ptr<_>, u32)
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_9800,
        integers_extra_data::set_array(Ptr, u32, Ptr)
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_040_world(e, true);
        let obj = e.mem.alloc(0x14);
        e.mem.set_u32(obj + 0x10, 0x4444);
        let values = e.mem.alloc(12);
        e.mem.set_u32(values, 11);
        e.mem.set_u32(values + 4, 22);
        e.mem.set_u32(values + 8, 33);
        match c.word(0) {
            0 => vec![obj, 0, values],
            1 => vec![obj, 3, 0],
            _ => vec![obj, 3, values],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_9870,
        integers_extra_data::copy_members(Ptr, Ptr, Ptr)
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_040_world(e, true);
        let src = e.mem.alloc(0x14);
        let dst = e.mem.alloc(0x14);
        let arr = e.mem.alloc(8);
        e.mem.set_u32(arr, 7);
        e.mem.set_u32(arr + 4, 9);
        match c.word(0) {
            1 => {
                e.mem.set_u32(src + 0x0c, 0);
                e.mem.set_u32(src + 0x10, arr);
            }
            2 => {
                e.mem.set_u32(src + 0x0c, 2);
                e.mem.set_u32(src + 0x10, arr);
            }
            _ => {}
        }
        vec![src, dst, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_9e00,
        fog_property::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(BY_ADDRESS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0x3f80_0000, 0x7f80_0002])])
    .setup(|e, c| {
        setup_040_world(e, true);
        let src = e.mem.alloc(0x2c);
        let dst = e.mem.alloc(0x2c);
        e.mem.set_u16(src + 0x18, 0x1234);
        e.mem.set_u32(src + 0x1c, c.word(0));
        e.mem.set_u32(src + 0x20, 0x3f00_0000);
        e.mem.set_u32(src + 0x24, 0x3f40_0000);
        e.mem.set_u32(src + 0x28, 0x3f80_0000);
        vec![src, dst, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_b120, particles::construct(Ptr) -> Ptr))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![e.mem.alloc(0xc4)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b150, particles::create_object() -> Ptr))
        .with(diff_040)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_040_world(e, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b330, ambient_light::create_object() -> Ptr))
        .with(diff_040)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_040_world(e, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b480, alpha_accumulator::construct(Ptr) -> Ptr))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![e.mem.alloc(0x34)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b4a0, alpha_accumulator::destruct(Ptr)))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![e.mem.alloc(0x34)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b4b0, alpha_accumulator::create_object() -> Ptr))
        .with(diff_040)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_040_world(e, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn main_sdm_tables_and_shutdown_match_translation() {
    Diff::new(entry!(0x00a9_b8b0, main_sdm::init_first_tables()))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b9b0, main_sdm::init_second_tables()))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_ba80, main_sdm::init_tables()))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_ba90,
        main_sdm::sequence_array_set_at(Ptr, u32, Ptr)
    ))
    .with(diff_040)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_040_world(e, true);
        e.mem.set_u32(0x011f_6008, c.word(0));
        let arr = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, data);
        e.mem.set_u16(arr + 0x0a, 2);
        e.mem.set_u16(arr + 0x0c, 1);
        let first = make_ref_object(e, 1);
        let second = make_ref_object(e, 2);
        e.mem.set_u32(data, first);
        let slot = e.mem.alloc(4);
        let index = match c.word(1) {
            0 => {
                // index >= size, non-null
                e.mem.set_u32(slot, second);
                2u32
            }
            1 => {
                // index >= size, null
                e.mem.set_u32(slot, 0);
                2u32
            }
            2 => {
                // index < size, same pointer
                e.mem.set_u32(slot, first);
                0u32
            }
            3 => {
                // index < size, null over non-null (decrements esize & releases)
                e.mem.set_u32(slot, 0);
                0u32
            }
            4 => {
                // index < size, non-null over null (increments esize)
                e.mem.set_u32(slot, second);
                1u32
            }
            _ => {
                // index < size, non-null over non-null
                e.mem.set_u32(slot, second);
                0u32
            }
        };
        vec![arr, index, slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_bb60, main_sdm::shutdown_sequences()))
        .with(diff_040)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_040_world(e, true);
            let data = e.mem.alloc(0x10);
            let obj = make_ref_object(e, 1);
            e.mem.set_u32(data, obj);
            e.mem.set_u32(0x011a_c040 + 4, data);
            e.mem.set_u16(0x011a_c040 + 0x0a, c.word(0) as u16);
            e.mem.set_u16(0x011a_c040 + 0x0c, u16::from(c.word(0) != 0));
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_bbc0,
        main_sdm::metrics_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[0, 1])])
    .goes_by_address(&[0x00a4_7600])
    .setup(|e, c| {
        setup_040_world(e, true);
        let obj = e.mem.alloc(0x10);
        e.mem.set_u32(obj + 4, 0x4444);
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_fda0, main_sdm::shutdown_string_pair_arrays()))
        .with(diff_040)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_040_world(e, true);
            if c.word(0) != 0 {
                let block1 = e.mem.alloc(4 + 3 * 8);
                e.mem.set_u32(block1, 3);
                let h1 = make_pooled_name(e, 2);
                let h2 = make_pooled_name(e, 2);
                e.mem.set_u32(block1 + 4 + 4, h1);
                e.mem.set_u32(block1 + 4 + 8 + 4, 0);
                e.mem.set_u32(block1 + 4 + 16 + 4, h2);
                e.mem.set_u32(0x011f_602c, block1 + 4);
            }
            if c.word(0) == 2 {
                let block2 = e.mem.alloc(4);
                e.mem.set_u32(block2, 0);
                e.mem.set_u32(0x011f_6024, block2 + 4);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn depth_stencil_lod_shader_and_scm_match_translation() {
    Diff::new(entry!(
        0x00a9_fe90,
        depth_stencil_buffer::create_from_format(u32, u32, u32, Ptr, u32) -> Ptr
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_040_world(e, true);
        let mut slots = vec![0u32; 0x26];
        slots[0] = FAKE_DEPTH_DTOR;
        slots[0x25] = FAKE_DEPTH_SETUP;
        e.put_vtable(DEPTH_VTABLE, &slots);
        let accepts = u32::from(c.word(0) == 2);
        e.register_double(FAKE_DEPTH_SETUP, move |_, _| accepts.into_ret());
        let format = e.mem.alloc(8);
        e.mem
            .set_u32(format + 4, if c.word(0) == 0 { 0xe } else { 0xf });
        vec![640, 480, 0x77, format, 0x55]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_ff00,
        depth_stencil_buffer::create_for_buffer(Ptr, Ptr) -> Ptr
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_040_world(e, true);
        let mut rslots = vec![0u32; 0x26];
        rslots[0x25] = FAKE_FIND_FORMAT;
        e.put_vtable(RENDERER_VTABLE, &rslots);
        let mut dslots = vec![0u32; 0x26];
        dslots[0] = FAKE_DEPTH_DTOR;
        dslots[0x25] = FAKE_DEPTH_SETUP;
        e.put_vtable(DEPTH_VTABLE, &dslots);
        let good = e.mem.alloc(8);
        e.mem.set_u32(good + 4, 0xf);
        let bad = e.mem.alloc(8);
        e.register_double(FAKE_FIND_FORMAT, move |_, a| {
            if a[1] == 3 { good } else { bad }.into_ret()
        });
        e.register(FAKE_DEPTH_SETUP, |_, _| 1u32.into_ret());
        let renderer = e.mem.alloc(4);
        e.mem.set_u32(renderer, RENDERER_VTABLE);
        let source = e.mem.alloc(0x14);
        e.mem.set_u32(source + 8, 64);
        e.mem.set_u32(source + 0xc, 32);
        match c.word(0) {
            0 => vec![0, renderer],
            1 => vec![source, 0],
            2 => vec![source, renderer],
            _ => {
                let data = e.mem.alloc(0x14);
                e.mem.set_u32(data + 0xc, 3);
                e.mem.set_u32(data + 0x10, 4);
                e.mem.set_u32(source + 0x10, data);
                vec![source, renderer]
            }
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_ff60,
        depth_stencil_buffer::create_with_renderer_data(u32, u32, Ptr) -> Ptr
    ))
    .with(diff_040)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_040_world(e, true);
        let obj = if c.word(0) != 0 {
            make_ref_object(e, 2)
        } else {
            0
        };
        vec![640, 480, obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00aa_09a0, lod_data::construct(Ptr) -> Ptr))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![e.mem.alloc(8)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00aa_09c0, lod_data::destruct(Ptr)))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![e.mem.alloc(8)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00aa_09d0, lod_data::always_true(Ptr, u32) -> bool))
        .with(diff_040)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| vec![e.mem.alloc(8), c.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_8850,
        shader::declaration_entry_total(Ptr, u32) -> u32
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        setup_040_world(e, true);
        let decl = e.mem.alloc(0x8e8);
        e.mem.set_u16(decl + 0x8e4, 2);
        e.mem.set_u16(decl + 0x8e6, 3);
        if c.word(1) != 0 {
            let entries = e.mem.alloc(0xc);
            let e0 = e.mem.alloc(0x20);
            let e2 = e.mem.alloc(0x20);
            e.mem.set_u16(e0 + 0x18, 0xffff);
            e.mem.set_u16(e2 + 0x18, 5);
            e.mem.set_u32(entries, e0);
            e.mem.set_u32(entries + 8, e2);
            e.mem.set_u32(decl + 0x0c, entries);
            e.mem.set_u32(decl + 0x14, 3);
        }
        vec![decl, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00ee_88b0, shader::declaration_construct(Ptr) -> Ptr))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![e.mem.alloc(8)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ee_88d0, shader::declaration_destruct(Ptr)))
        .with(diff_040)
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            setup_040_world(e, true);
            vec![e.mem.alloc(8)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ee_a4e0, shader::declaration_entry_word(Ptr) -> u16))
        .with(diff_040)
        .inputs(&[Input::Of(&[0, 0x1234_abcd])])
        .setup(|e, c| {
            let entry_obj = e.mem.alloc(0x20);
            e.mem.set_u32(entry_obj + 0x18, c.word(0));
            vec![entry_obj]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_8910,
        scm_extra_data::construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_040_world(e, true);
        let obj = e.mem.alloc(0x30);
        let name = make_pooled_name(e, 2);
        vec![obj, name, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_89f0,
        scm_extra_data::entry_construct(Ptr) -> Ptr
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, _| {
        setup_040_world(e, true);
        let obj = e.mem.alloc(0x14);
        e.mem.write(obj, &[0xaa; 0x14]);
        vec![obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8a10,
        scm_extra_data::entry_assign(Ptr, Ptr) -> Ptr
    ))
    .with(diff_040)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_040_world(e, true);
        let old = make_pooled_name(e, 2);
        let new = make_pooled_name(e, 2);
        let dst = e.mem.alloc(0x14);
        let src = e.mem.alloc(0x14);
        match c.word(0) {
            0 => {
                e.mem.set_u32(dst, old);
                e.mem.set_u32(src, new);
            }
            1 => {
                e.mem.set_u32(dst, old);
                e.mem.set_u32(src, old);
            }
            _ => {
                e.mem.set_u32(dst, old);
                e.mem.set_u32(src, 0);
            }
        }
        for i in 1..5u32 {
            e.mem.set_u32(src + 4 * i, 0x100 + i);
        }
        vec![dst, src]
    })
    .run()
    .assert_same();
}
