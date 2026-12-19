//! The image-space effects (`engine_typed::shader::effects`) against the translations: the
//! constructors and destructors, the deleting destructors, `Setup`, the pass selection, the fog
//! constants, the effect-0 forward, `UpdateParams` and the pass walk.
//!
//! What stands in: the base constructors and destructors, the array setter, the parameter's
//! constructor and set-ups, the input and effect setters, the memory manager's calls, the fog
//! getter and the texture getter; the object's virtual slots are test functions past `.text` that
//! answer 0. The fog constants and the reciprocal sizes run under each thread's control word.

use super::{ret, set, vtable, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::{draw, scene, shader};

/// The stand-in slots' table and the objects' addresses.
const PARAM: u32 = 0x0700_2000;
const TEXTURE: u32 = 0x0700_4000;

fn slots(e: &mut Engine, list: &[u32]) {
    for slot in list {
        e.register(super::VT_FN + slot, |_, _| Ret::default());
    }
}

/// The world of every effect test: the pages the globals live on, the slots the objects reach and
/// the callees stood in.
fn world(e: &mut Engine) {
    for page in [
        0x011f_6000,
        0x011f_9000,
        0x011f_a000,
        0x0126_f000,
        0x0108_c000,
        0x0109_9000,
        0x011a_9000,
        0x0600_0000,
        0x0700_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0700_0000, 0x5000);
    slots(e, &[0, 0x18, 0x94, 0x98, 0x128]);
    for addr in [
        0x00ba_4080,
        0x00ba_a000,
        0x00a5_c240,
        0x00ba_3d30,
        0x00aa_4060,
        0x00aa_1460,
        0x00ba_3f90,
        0x00a9_0180,
        0x00b8_a9e0,
        0x00b8_ab10,
        0x00b8_a790,
        0x00b8_a8d0,
        0x00ba_3780,
        0x00b5_5520,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(4))));
    e.register(0x00ba_3aa0, |_, _| Ret::default());
    e.register(0x00ba_3780, |_, _| ret(TEXTURE));
    e.mem.set_u32(0x0109_9378, 4_294_967_296.0f32.to_bits());
    e.mem.set_u32(0x0108_cb00, 0x3f80_0000);
}

/// The effect object with a vtable of stand-ins and its three inline arrays (at +0x18, +0x38
/// and +0x48) given element blocks of 0x20 words each.
fn effect(e: &mut Engine, size: u32) -> u32 {
    let vt = vtable(e, &[]);
    let o = e.mem.alloc(size);
    set(e, o, vt);
    for at in [0x8u32, 0x18, 0x28, 0x38, 0x48] {
        let block = e.mem.alloc(0x80);
        set(e, o + at + 4, block);
        e.mem.set_u16(o + at + 0xa, 0);
        e.mem.set_u16(o + at + 0xc, 0);
    }
    o
}

fn refraction(e: &mut Engine, held: bool, parameter: bool) -> u32 {
    super::loaders::counted_objects(e);
    e.map(0x0700_0000, 0x5000);
    e.map(0x011f_9000, 0x2000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x011b_f000, 0x1000);
    slots(e, &[0]);
    for addr in [
        0x00ba_4080,
        0x00ba_3d30,
        0x00aa_4060,
        0x00ba_3f90,
        0x00a9_0180,
        0x00b8_ab10,
        0x00b8_a790,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
    set(e, 0x011f_91a8, 0x0600_0100);
    set(e, 0x011f_4748, 0x7733);
    set(e, 0x011b_f400, 7);
    e.register(0x00ba_3780, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x00b6_e110, |e, _| {
        assert_eq!(e.mem.u32(0x011b_f400), 0);
        ret(TEXTURE)
    });
    e.register(0x00b6_da10, |_, _| Ret::default());
    e.register(0x00ba_38b0, |e, a| {
        set(e, a[0] + 4, 0);
        Ret::default()
    });
    let o = effect(e, 0x68);
    if held {
        e.mem.set_u8(o + 0x59, 1);
        set(e, o + 0x5c, TEXTURE);
    }
    if parameter {
        let vt = vtable(e, &[]);
        set(e, PARAM, vt);
        let params = e.mem.u32(o + 0x1c);
        set(e, params, PARAM);
        e.mem.set_u16(o + 0x22, 1);
        e.mem.set_u16(o + 0x24, 1);
    }
    o
}

#[test]
fn refraction_life() {
    Diff::new(entry!(0x00bd_93d0, shader::effects::refraction_new(Ptr) -> Ptr))
        .common()
        .setup(|e, _| {
            let o = refraction(e, true, false);
            for offset in (0x58..0x68).step_by(4) {
                set(e, o + offset, 0xabab_abab);
            }
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00bd_9160,
        shader::effects::refraction_destroy(Ptr)
    ))
    .common()
    .family(&scene::SCENE)
    .inputs(&[Input::Flag; 2])
    .setup(|e, c| vec![refraction(e, c.word(0) != 0, c.word(1) != 0)])
    .run()
    .assert_same();
    Diff::new(entry!(0x00bd_9400, shader::effects::refraction_delete(Ptr, u32) -> Ptr))
        .common()
        .family(&scene::SCENE)
        .inputs(&[Input::Of(&[2, 3])])
        .setup(|e, c| vec![refraction(e, true, true), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn refraction_normals() {
    Diff::new(entry!(0x00bd_9230, shader::effects::has_normals(Ptr) -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![refraction(e, c.word(0) != 0, false)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_9380, shader::effects::normals_texture(Ptr, bool) -> u32))
        .common()
        .family(&scene::SCENE)
        .inputs(&[Input::Flag, Input::Of(&[0x100, 1])])
        .setup(|e, c| vec![refraction(e, c.word(0) != 0, false), c.word(1)])
        .run()
        .assert_same();
}

fn constants(e: &mut Engine, address: u32) {
    set(e, address, 0x7f80_0042);
    set(e, address + 4, 0x8000_0000);
    set(e, address + 8, 0xbf00_0000);
    set(e, address + 12, 1);
}

#[test]
fn menu_background() {
    Diff::new(entry!(
        0x00c0_4730,
        shader::effects::menu_setup(Ptr, u32, u32)
    ))
    .common()
    .family(&scene::SCENE)
    .goes_by_address(&[0x00a9_0180])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let o = refraction(e, false, false);
        e.mem.set_u8(0x011f_941e, c.word(0) as u8);
        let count = c.word(1);
        let texture = if count == 0 {
            0
        } else {
            super::loaders::counted(e, count)
        };
        e.register_double(0x00b5_5840, move |e, a| {
            set(e, a[2], texture);
            ret(0)
        });
        e.register(0x00ba_37f0, |e, a| {
            if a[0] != 0 {
                set(e, a[0] + 4, a[1]);
            }
            ret(0)
        });
        e.register(0x00b8_a9e0, |_, a| ret(a[0]));
        if c.word(2) == 0 {
            // The texture and the two-input array both occupy 16 bytes. Keep the array alive.
            let mut texture = true;
            e.register_double(0x00aa_3e40, move |e, a| {
                if a[1] == 0x88 || (a[1] == 0x10 && std::mem::take(&mut texture)) {
                    ret(0)
                } else {
                    ret(e.mem.alloc(a[1]))
                }
            });
        }
        let manager = e.mem.alloc(0x10);
        let table = e.mem.alloc(0xc8);
        set(e, manager + 8, table);
        set(e, table + 0xc4, 0x0600_0900);
        vec![o, manager, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn refraction_parameters() {
    Diff::new(entry!(
        0x00bd_9420,
        shader::effects::refraction_setup(Ptr, u32, u32)
    ))
    .common()
    .family(&scene::SCENE)
    .goes_by_address(&[0x00a9_0180])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let o = refraction(e, false, false);
        constants(e, 0x011f_a0c0);
        e.register(0x00b8_a9e0, |_, a| ret(a[0]));
        if c.word(0) == 0 {
            e.register(0x00aa_3e40, |e, a| {
                if a[1] == 0x88 {
                    ret(0)
                } else {
                    ret(e.mem.alloc(a[1]))
                }
            });
        }
        let manager = e.mem.alloc(0x10);
        let table = e.mem.alloc(0xa8);
        set(e, manager + 8, table);
        set(e, table + 0xa4, 0x0600_0800);
        vec![o, manager, 9]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00bd_9240, shader::effects::refraction_update(Ptr, u32) -> bool))
        .common()
        .setup(|e, _| {
            let o = refraction(e, false, true);
            let manager = e.mem.alloc(0x308);
            set(e, 0x011f_91ac, manager);
            constants(e, manager + 0x2f8);
            vec![o, 0x70]
        })
        .run()
        .assert_same();
}

#[test]
fn refraction_render() {
    Diff::new(entry!(
        0x00bd_92b0,
        shader::effects::refraction_render(Ptr, u32, u32, u32, u32)
    ))
    .common()
    .family(&scene::SCENE)
    .family(&draw::DRAW)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .expect_stops(|c| c.word(2) == 0)
    .setup(|e, c| {
        let o = refraction(e, true, true);
        let shader = effect(e, 0x60);
        let effects = e.mem.u32(o + 0xc);
        if c.word(2) != 0 {
            set(e, effects, shader);
        }
        let textures = e.mem.u32(o + 0x2c);
        set(e, textures, 0x0700_1000);
        set(e, textures + 4, 0x0700_1100);
        e.mem.set_u8(o + 5, u8::from(c.word(0) != 0));
        let result = c.word(1);
        e.register_double(super::VT_FN + 0x1c, move |_, _| ret(result));
        slots(e, &[4]);
        vec![o, 11, 22, 33, 44]
    })
    .run()
    .assert_same();
}

#[test]
fn effects_life() {
    // The base constructor's answer: 0 or the object.
    Diff::new(entry!(
        0x00ba_a160,
        shader::effects::effect_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        vec![effect(e, 0x60)]
    })
    .family_with_doubles(&engine_typed::shader::SHADER)
    .run()
    .assert_same();
    // The destructor: the pass list none or one, the render-pass list none or one.
    Diff::new(entry!(
        0x00ba_a0e0,
        shader::effects::property_destroy(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let o = effect(e, 0x60);
        if case.word(0) != 0 {
            set(e, o + 0x20, 0x1234);
            set(e, o + 0x24, 0x5678);
        }
        vec![o]
    })
    .goes_by_address(&[0x00a5_c240])
    .family_with_doubles(&engine_typed::shader::SHADER)
    .run()
    .assert_same();
    // The effect's destructor: the parameter list none, an empty element, an element with a
    // parameter (whose slot 0 is a stand-in).
    Diff::new(entry!(0x00ba_a180, shader::effects::effect_destroy(Ptr<_>)))
        .common()
        .goes_by_address(&[0x00ba_3aa0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let o = effect(e, 0x60);
            let list = e.mem.alloc(4);
            set(e, o + 0x1c, list);
            match case.word(0) {
                0 => {}
                _ => {
                    set(e, list, PARAM);
                    let vt = vtable(e, &[]);
                    set(e, PARAM, vt);
                }
            }
            vec![o]
        })
        .family_with_doubles(&engine_typed::shader::SHADER)
        .run()
        .assert_same();
    // The deleting destructors: the flag word's bit 0 clear or set.
    {
        const FLAGS: [u32; 4] = [0, 1, 0xffff_fffe, 0xffff_ffff];
        Diff::new(entry!(
            0x00ba_a220,
            shader::effects::effect_delete(Ptr<_>, u32) -> Ptr<_>
        ))
        .common()
        .inputs(&[Input::Of(&FLAGS)])
        .setup(|e, case| {
            world(e);
            let o = effect(e, 0x60);
            let list = e.mem.alloc(4);
            set(e, o + 0x1c, list);
            vec![o, case.word(0)]
        })
        .family_with_doubles(&engine_typed::shader::SHADER)
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00ba_a140,
            shader::effects::property_delete(Ptr<_>, u32) -> Ptr<_>
        ))
        .common()
        .goes_by_address(&[0x00aa_1460])
        .inputs(&[Input::Of(&FLAGS)])
        .setup(|e, case| {
            world(e);
            let o = effect(e, 0x60);
            vec![o, case.word(0)]
        })
        .goes_by_address(&[0x00a5_c240])
        .family_with_doubles(&engine_typed::shader::SHADER)
        .run()
        .assert_same();
    }
}

#[test]
fn effects_setup() {
    // The parameter allocation succeeds or fails; the manager's effect word is read.
    Diff::new(entry!(
        0x00ba_a240,
        shader::effects::effect_setup(Ptr<_>, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00ba_3aa0, 0x00a9_0180])
    // A failed allocation is written through as it is by the input set-up: both stop there.
    .expect_stops(|case| case.word(0) == 0)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        if case.word(0) == 0 {
            e.register(0x00aa_3e40, |_, _| ret(0));
        }
        let o = effect(e, 0x60);
        let manager = e.mem.alloc(0x10);
        let effects = e.mem.alloc(0xc4);
        set(e, effects + 0xc0, 0x0e6b_0000);
        set(e, manager + 8, effects);
        vec![o, manager, 0]
    })
    .family_with_doubles(&engine_typed::shader::SHADER)
    .run()
    .assert_same();
}

#[test]
fn effects_forward_to_effect_0() {
    // The array at +0xc; its effect 0's slot +0x18 is a stand-in answering 0.
    Diff::new((0x00ba_a210, shader::effects::forward_to_effect_0 as AbiFn))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let o = e.mem.alloc(0x30);
            let list = e.mem.alloc(4);
            let target = effect(e, 8);
            set(e, list, target);
            set(e, o + 0xc, list);
            vec![o]
        })
        .family_with_doubles(&engine_typed::shader::SHADER)
        .run()
        .assert_same();
}

#[test]
fn effects_update_params() {
    // The texture's two slot answers: small, zero, and a negative word (read unsigned).
    let inputs = [
        Input::Of(&[4, 0x8000_0000, 0, 0xffff_ffff]),
        Input::Of(&[2, 0, 1, 0x100]),
    ];
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x00ba_a330,
            shader::effects::update_params(Ptr<_>, u32) -> bool
        ))
        .common()
        .control_words(&[control])
        .allow_nan_payloads()
        .inputs(&inputs)
        .setup(|e, case| {
            world(e);
            let answer_94 = case.word(0);
            let answer_98 = case.word(1);
            e.register_double(super::VT_FN + 0x94, move |_, _| ret(answer_94));
            e.register_double(super::VT_FN + 0x98, move |_, _| ret(answer_98));
            let texture = effect(e, 8);
            e.register_double(0x00ba_3780, move |_, _| ret(texture));
            let holder = e.mem.alloc(4);
            let textures = e.mem.alloc(8);
            set(e, textures + 4, holder);
            let params = e.mem.alloc(4);
            set(e, params, PARAM);
            let o = e.mem.alloc(0x30);
            set(e, o + 0x1c, params);
            set(e, o + 0x2c, textures);
            vec![o, 0]
        })
        .family_with_doubles(&engine_typed::shader::SHADER)
        .run()
        .assert_same();
    }
}

#[test]
fn effects_pass_each() {
    Diff::new(entry!(0x00ba_a3c0, shader::effects::pass_each(Ptr<_>)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let o = effect(e, 0x11c);
            for index in 0..0x2cu32 {
                set(e, o + 0x6c + 4 * index, 0x100 + index);
            }
            vec![o]
        })
        .family_with_doubles(&engine_typed::shader::SHADER)
        .run()
        .assert_same();
}

/// The effect and the words of a set-inputs call: the index, `arity` textures, `arity`
/// filters.
fn set_inputs_world(e: &mut Engine, case: &Case, arity: u32) -> Vec<u32> {
    world(e);
    let effect = e.mem.alloc(0x58);
    let mut words = vec![effect, case.word(0)];
    for i in 0..arity {
        words.push(case.word(1) + i);
    }
    for i in 0..arity {
        words.push(0x100 - i);
    }
    words
}

#[test]
fn effects_set_inputs() {
    // The index; the words with the allocation's block.
    let inputs = [Input::Of(&[0, 1, 2]), Input::Of(&[0x1111, 0x2222])];
    Diff::new(entry!(
        0x00ba_3b10,
        shader::effects::set_one_input(Ptr<_>, u32, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00ba_3aa0])
    .inputs(&inputs)
    .setup(|e, case| set_inputs_world(e, case, 1))
    .family_with_doubles(&engine_typed::shader::SHADER)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_3b50,
        shader::effects::set_two_inputs(Ptr<_>, u32, u32, u32, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00ba_3aa0])
    .inputs(&inputs)
    .setup(|e, case| set_inputs_world(e, case, 2))
    .family_with_doubles(&engine_typed::shader::SHADER)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_3ba0,
        shader::effects::set_three_inputs(Ptr<_>, u32, u32, u32, u32, u32, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00ba_3aa0])
    .inputs(&inputs)
    .setup(|e, case| set_inputs_world(e, case, 3))
    .family_with_doubles(&engine_typed::shader::SHADER)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_3c00,
        shader::effects::set_four_inputs(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00ba_3aa0])
    .inputs(&inputs)
    .setup(|e, case| set_inputs_world(e, case, 4))
    .family_with_doubles(&engine_typed::shader::SHADER)
    .run()
    .assert_same();
    // Three arrays, each with index and the three stack words.
    Diff::new(entry!(
        0x00ba_3c70,
        shader::effects::set_effect_words(Ptr<_>, u32, u32, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00ba_3aa0])
    .inputs(&[Input::Of(&[0, 1, 4]), Input::Of(&[0x111, 0x222, 0x333])])
    .setup(|e, case| {
        world(e);
        let effect = e.mem.alloc(0x58);
        vec![
            effect,
            case.word(0),
            case.word(1),
            case.word(1) + 1,
            case.word(1) + 2,
        ]
    })
    .family_with_doubles(&engine_typed::shader::SHADER)
    .run()
    .assert_same();
}
