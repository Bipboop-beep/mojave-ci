//! Image-space shaders against the translation, including the batch renderer's immediate draw.

use super::{loaders, obj, ret, set, vtable, world, Common, RETS, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{scene, shader::image_space};

fn loaded(e: &mut Engine, count: u32) -> u32 {
    let shader = e.mem.alloc(0xd0);
    if count != 0 {
        for offset in [0xc4, 0xc8] {
            let program = loaders::counted(e, count);
            set(e, shader + offset, program);
        }
    }
    shader
}

pub(super) fn for_release(e: &mut Engine, count: u32) -> u32 {
    loaders::counted_objects(e);
    e.register(0x00ba_3d30, |_, _| Ret::default());
    e.register(0x00be_0f10, |_, _| Ret::default());
    loaded(e, count)
}

#[test]
fn release_programs_and_bases() {
    Diff::new(entry!(0x00c0_3a20, image_space::destroy(Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![for_release(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn replace_programs_or_clear_pixel() {
    Diff::new(entry!(
        0x00c0_3ae0,
        image_space::load(Ptr, u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x301])])
    .setup(|e, c| {
        loaders::stand_ins(e);
        let shader = loaded(e, c.word(0));
        let vertex = e.mem.alloc(0x20);
        let pixel = e.mem.alloc(0x20);
        set(e, vertex, 0x123);
        set(e, pixel, 0x456);
        vec![shader, vertex, pixel, 0x789, 0x201, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn publish_shader_state() {
    Diff::new(entry!(0x00c0_3d70, image_space::publish(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 0xbad0_0005])])
        .setup(|e, c| {
            e.map(0x0126_f000, 0x1000);
            let shader = e.mem.alloc(0xd0);
            set(e, shader + 0x5c, c.word(0));
            vec![shader, 0x55]
        })
        .run()
        .assert_same();
}

#[test]
fn texture_and_target_dimensions() {
    Diff::new(entry!(0x00c0_3c80, image_space::set_vs_constants(Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Of(&[0, 3])])
        .setup(|e, c| {
            let w = world(e);
            let vt = vtable(e, &[]);
            let shader = e.mem.alloc(0xd0);
            let entries = e.mem.alloc(12);
            let texture = obj(e, 0x10, vt);
            let group = obj(e, 0x10, vt);
            let buffer = e.mem.alloc(0x10);
            set(e, buffer + 8, 1920);
            set(e, buffer + 12, 1080);
            set(e, RETS + 0xb0, if c.word(0) == 2 { buffer } else { 0 });
            let target = if c.word(0) == 0 { 0 } else { group };
            e.register_double(VT_FN + 0xc8, move |_, a| {
                assert_eq!(a[0], w.renderer);
                ret(target)
            });
            e.register(VT_FN + 0x98, |_, _| ret(720));
            e.register(VT_FN + 0x94, |_, _| ret(1280));
            e.register(0x00ba_3780, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(0x00b8_a6e0, |e, a| {
                set(e, a[0] + 8 * a[1], a[2]);
                set(e, a[0] + 8 * a[1] + 4, a[3]);
                Ret::default()
            });
            let entry = e.mem.alloc(8);
            set(e, entry + 4, texture);
            set(e, entries, entry);
            let missing = e.mem.alloc(8);
            set(e, entries + 8, missing);
            set(e, shader + 0x98, entries);
            e.mem.set_u16(shader + 0x9e, c.word(2) as u16);
            if c.word(1) != 0 {
                let param = e.mem.alloc(24);
                set(e, shader + 0xcc, param);
            }
            vec![shader]
        })
        .run()
        .assert_same();
}

#[test]
fn draw_and_restore_target() {
    Diff::new(entry!(
        0x00c0_3d80,
        image_space::render(Ptr, u32, u32, u32, u8)
    ))
    .common()
    .goes_by_address(&[0x00ba_8ec0])
    .goes_by_address(&[0x00ba_8cd0])
    .family(&scene::SCENE)
    .translation_calls_plainly(&[0x00b9_8e80, 0x00b9_9110, 0x00b9_9390])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 0x100]),
    ])
    .setup(|e, c| {
        let w = world(e);
        let vt = e.mem.u32(w.shader);
        let shader = obj(e, 0xd0, vt);
        for offset in [0x30, 0x34] {
            let value = e.mem.u32(w.shader + offset);
            set(e, shader + offset, value);
        }
        let texture = obj(e, 0x34, vt);
        set(e, texture + 4, 1);
        set(e, texture + 8, 0x1234);
        let entry = e.mem.alloc(8);
        e.mem.set_u8(entry + 1, c.word(0) as u8);
        set(e, entry + 4, texture);
        let entries = e.mem.alloc(4);
        set(e, entries, entry);
        set(e, shader + 0x98, entries);
        let manager = e.mem.alloc(0x318);
        set(e, 0x011f_91ac, manager);
        if c.word(2) & 1 != 0 {
            set(e, manager, texture);
        }
        set(e, w.renderer + 0x200, c.word(1));
        e.mem.set_u8(w.renderer + 0x208, u8::from(c.word(3) != 0));
        e.mem.set_u8(0x011f_9426, (c.word(2) >> 1) as u8);
        e.map(0x0120_2000, 0x1000);
        let param = if c.word(2) == 0 { 0 } else { e.mem.alloc(0x40) };
        if param != 0 {
            set(e, param + 0x28, c.word(2));
        }
        set(e, RETS + 0xcc, c.word(2) & 1);
        for slot in [0x50, 0x148, 0x190] {
            e.register(VT_FN + slot, |_, _| Ret::default());
        }
        e.register(VT_FN + 0xb4, |e, a| {
            set(e, a[1], 0x3f00_0000);
            Ret::default()
        });
        e.register(VT_FN + 0xc8, |_, _| ret(0));
        let previous = c.word(2) & 1;
        e.register_double(0x00b6_b100, move |_, _| ret(previous));
        for address in [0x00b6_b790, 0x00b6_b890, 0x00b6_b8d0, 0x00ba_8cd0] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(0x00ba_8ec0, |e, a| {
            set(e, a[0], a[1]);
            e.mem.set_u16(a[0] + 4, a[2] as u16);
            e.mem.set_u8(a[0] + 6, a[3] as u8);
            ret(a[0])
        });
        vec![shader + 0x6c, w.geometry, 0x55, param, c.word(3)]
    })
    .run()
    .assert_same();
}

trait Manager {
    fn manager(self, argument: Option<u32>) -> Diff;
}

impl Manager for Diff {
    fn manager(self, argument: Option<u32>) -> Diff {
        self.common()
            .family(&scene::SCENE)
            .inputs(&[Input::Flag, Input::Flag])
            .setup(move |e, c| {
                e.map(0x011a_d000, 0x1000);
                e.mem.set_u8(0x011a_d884, c.word(0) as u8);
                e.map(0x0120_2000, 0x1000);
                set(e, 0x0120_23f0, 0xaabb_ccdd);
                set(e, 0x0120_23f4, 0x1122_3344);
                set(e, 0x0120_23f8, 0xdead_beef);
                loaders::counted_objects(e);
                let manager = e.mem.alloc(0x320);
                let array = e.mem.alloc(0x1d4);
                set(e, manager + 4, 0x1234_5687);
                set(e, manager + 8, array);
                set(e, manager + 0x2c, array);
                set(e, manager + 0x1e8, 0x5555);
                set(e, manager + 0x1ec, 0x6666);
                let vt = vtable(e, &[]);
                if c.word(1) != 0 {
                    for index in [0, 2, 12, 13, 33, 34, 115, 116] {
                        let shader = obj(e, 0xd0, vt);
                        set(e, shader + 0x6c, vt);
                        set(e, shader + 0x70, if index == 2 { 0x100 } else { 0x1ab });
                        set(e, array + index * 4, shader + 0x6c);
                    }
                    e.mem.set_u16(manager + 0xe, 117);
                    e.mem.set_u16(manager + 0x10, 8);
                    for (offset, count) in [(0x1f0, 1), (0x1f4, 2), (0x200, 1)] {
                        let held = loaders::counted(e, count);
                        set(e, manager + offset, held);
                    }
                }
                for slot in [0, 8, 12, 0x120] {
                    e.register(VT_FN + slot, |_, _| Ret::default());
                }
                e.register(VT_FN + 0x18, |e, a| ret(e.mem.u32(a[0] + 4)));
                let present = c.word(0) != 0;
                e.register_double(0x00ba_3780, move |_, _| {
                    ret(if present { 0x100 } else { 0 })
                });
                e.register(0x00ba_3840, |e, a| {
                    assert_eq!(a[1], 0x21);
                    e.mem.set_u8(a[0] + 1, 1);
                    set(e, a[0] + 4, 0x7654);
                    Ret::default()
                });
                let tls = e.tls();
                set(e, tls + 0x2b4, 0x4567);
                if let Some(value) = argument {
                    vec![manager, value]
                } else {
                    vec![manager]
                }
            })
    }
}

#[test]
fn manager_effects() {
    Diff::new(entry!(0x00b8_b190, image_space::depth_texture(Ptr) -> u32))
        .manager(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_b1e0, image_space::set_screen_pair(u32, u32)))
        .manager(Some(0x0120_23f0))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_b200,
        image_space::set_effect_option(Ptr, u32)
    ))
    .manager(Some(0x87ab_cdef))
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_b2e0, image_space::clear_effects(Ptr)))
        .manager(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_b360, image_space::setup_effects(Ptr)))
        .manager(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_b390, image_space::effect_status(Ptr, u32) -> u8))
        .manager(Some(12))
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_b3b0, image_space::reload_effects(Ptr)))
        .manager(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_b3f0, image_space::count_active(Ptr)))
        .manager(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_bda0, image_space::enabled_byte(Ptr) -> u8))
        .manager(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_c690, image_space::release_geometry(Ptr)))
        .manager(None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_cad0,
        image_space::set_primary_override(Ptr, u32)
    ))
    .manager(Some(0x87ab_cdef))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_cb00,
        image_space::set_image_override(Ptr, u32)
    ))
    .manager(Some(0x87ab_cdef))
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_d440, image_space::has_fog_texture(Ptr) -> u32))
        .manager(None)
        .run()
        .assert_same();
}
