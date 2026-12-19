//! The 1x builders share the 2x fixtures for actual pass arrays and active-light lists.

use super::passes_2x::{append, property, scene, Lighting};
use super::{ret, set, vtable, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{self, passes_1x as single};

#[test]
fn pass_tables() {
    Diff::new(entry!(
        0x00bd_9540,
        single::add_primary(Ptr, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool, bool, bool) -> u32
    ))
    .table(1, 4)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_9840,
        single::add_secondary(Ptr, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool, u32, bool) -> u32
    ))
    .table(1, 4)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_9bc0,
        single::add_final(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool, bool) -> u32
    ))
    .table(0, 3)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00bd_9e60,
        single::add_flag_pass(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool) -> u32
    ))
    .table(0, 1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_9f00,
        single::add_alpha(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool) -> u32
    ))
    .table(0, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_9770,
        single::add_two_lights(Ptr, u32, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool) -> u32
    ))
    .table(2, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_99c0,
        single::add_sun(
            Ptr,
            u32,
            u32,
            Ptr<u16>,
            u8,
            Ptr<u8>,
            bool,
            bool,
            u32,
            u32,
            u32,
            u32,
        ) -> u32
    ))
    .table(1, 6)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_9ac0,
        single::add_environment(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool) -> u32
    ))
    .table(0, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_9d00,
        single::add_texture_effect(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool) -> u32
    ))
    .table(0, 1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_9da0,
        single::add_refraction(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool) -> u32
    ))
    .table(0, 2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_9f90,
        single::add_extra(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool) -> u32
    ))
    .table(0, 1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bd_a0a0,
        single::add_unlit(
            Ptr,
            u32,
            u32,
            Ptr<u16>,
            u8,
            Ptr<u8>,
            bool,
            bool,
            bool,
            bool,
            bool,
            bool,
            bool,
        ) -> u32
    ))
    .table(1, 7)
    .run()
    .assert_same();
}

#[test]
fn special_lists() {
    Diff::new(entry!(0x00bd_a030, single::add_si_block(Ptr,u32,u32,u8,bool) -> u32))
        .family(&shader::SHADER)
        .goes_by_address(&[0x00ba_9ee0])
        .inputs(&[Input::Flag; 3])
        .setup(|e, c| {
            let this = property(e);
            if c.word(0) == 0 {
                set(e, this + 0x4c, 0);
            }
            vec![this, 0x3100, 0x127, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_a060, single::add_constant_alpha(Ptr,u32,u8,u8) -> u32))
        .family(&shader::SHADER)
        .goes_by_address(&[0x00ba_9ee0])
        .inputs(&[Input::Flag; 2])
        .setup(|e, c| vec![property(e), 0x3100, c.word(0), c.word(1)])
        .run()
        .assert_same();
}

#[test]
fn texture_variants_and_error_names() {
    Diff::new(entry!(
        0x00bd_ac00,
        single::add_texture(
            Ptr,
            u32,
            u32,
            Ptr<u16>,
            u8,
            Ptr<u8>,
            bool,
            u32,
            bool,
            bool,
            bool,
            bool,
        ) -> u32
    ))
    .family(&shader::SHADER)
    .goes_by_address(&[0x00ba_9ee0])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(320)
    .setup(|e, c| {
        let geom = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x20) };
        if c.word(0) >= 3 {
            let parent = e.mem.alloc(12);
            set(e, geom + 0x18, parent);
            set(e, parent + 8, 0x2400);
        }
        if matches!(c.word(0), 2 | 4) {
            set(e, geom + 8, 0x3100);
        }
        let count = e.mem.alloc(8);
        set(e, count + 4, 0x101);
        vec![
            property(e),
            geom,
            7,
            count,
            c.word(1),
            count + 4,
            c.word(2),
            0x55,
            c.word(3),
            c.word(4),
            c.word(5),
            c.word(6),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn coloured_emittance() {
    Diff::new(entry!(
        0x00bd_b380,
        single::add_emittance(Ptr, u32, Ptr<u16>, u8, u8, u32) -> u32
    ))
    .lighting()
    .goes_by_address(&[0x00ba_8ec0])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, c| {
        let this = property(e);
        let (geom, _) = scene(e, this, 0);
        if c.word(0) != 0 {
            let material = e.mem.alloc(0x38);
            set(e, geom + 0xa4, material);
            if c.word(0) == 2 {
                e.mem.set_f32(material + 0x30, 0.25);
            }
            if c.word(0) == 3 {
                let colour = e.mem.alloc(12);
                e.mem.set_f32(colour, 0.75);
                set(e, material + 0x34, colour);
            }
        }
        let list = e.mem.u32(this + 0x3c);
        append(e, list, 0x14a, 0);
        if c.word(1) == 0 {
            let items = e.mem.u32(list + 4);
            set(e, items, 0);
        }
        let fail = c.word(2) == 0;
        e.register_double(0x00aa_3e40, move |e, a| {
            ret(if fail { 0 } else { e.mem.alloc(a[1]) })
        });
        e.register(0x00ba_8ec0, |e, a| {
            set(e, a[0], a[1]);
            set(e, a[0] + 4, a[2]);
            ret(a[0])
        });
        vec![this, geom, e.mem.alloc(4), c.word(3), c.word(4), 0x1234]
    })
    .run()
    .assert_same();
}

fn layers(e: &mut Engine, geom: u32, this: u32, n: u32) {
    let node = e.mem.alloc(12);
    set(e, geom + 0x24, node);
    set(e, node + 8, this);
    let vt = vtable(e, &[]);
    set(e, this, vt);
    e.register(VT_FN + 0x8c, |_, _| ret(3));
    e.mem.set_u16(this + 0xc8, 3);
    set(e, 0x011a_d828, n);
    for at in [0xac, 0xb4] {
        let array = e.mem.alloc(16);
        set(e, this + at, array);
        set(e, array, 0x6800);
        set(e, array + 4, 0x9200);
        if at == 0xac {
            set(e, array + 12, 0xa000);
        }
    }
}

#[test]
fn landscape_layers_and_lights() {
    Diff::new(entry!(
        0x00bd_af10,
        single::add_landscape(Ptr, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool)
    ))
    .lighting()
    .inputs(&[
        Input::Of(&[0, 1, 4]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, c| {
        let this = property(e);
        let (geom, sun) = scene(e, this, 2);
        layers(e, geom, this, c.word(0));
        set(e, 0x011f_91c0, c.word(1) + 1);
        e.mem.set_u8(0x011f_91a7, c.word(2) as u8);
        let count = e.mem.alloc(8);
        set(e, count + 4, 1);
        vec![this, geom, sun, count, c.word(3), count + 4, c.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn get_render_passes() {
    Diff::new(entry!(0x00bd_b4a0,single::get_render_passes(Ptr,u32,u32,u32,u32,u32,u32) -> u32))
        .lighting()
        .inputs(&[
            Input::Of(&[
                0, 1, 0x81, 0x202, 0x4000, 0x8000, 0x10000, 0x20080, 0x40000, 0x100000, 0x4000000,
            ]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 15]),
            Input::Flag,
        ])
        .setup(|e, c| {
            e.map(0, 0x1000);
            let this = property(e);
            let (geom, sun) = scene(e, this, c.word(1));
            layers(e, geom, this, 3);
            let camera = e.mem.alloc(0xf0);
            let acc = e.mem.alloc(0x1a4);
            set(e, acc + 0x194, camera);
            set(e, camera + 0xe0, sun);
            set(e, 0x011f_95ec, acc);
            set(e, 0x010a_91d4, 15);
            set(e, this + 0x20, c.word(0));
            let rtti = match c.word(1) {
                0 => 0,
                1 => 0x0120_0788,
                _ => 0x0120_24c8,
            };
            e.register_double(VT_FN + 8, move |_, _| ret(rtti));
            if c.word(0) == 0x202 {
                e.mem.set_f32(this + 0x28, 0.75);
            }
            if c.word(0) == 0x81 {
                set(e, this + 0x24, 0x40);
                let data = e.mem.alloc(0x70);
                set(e, this + 0xdc, data);
                set(e, data + 0x6c, 1);
            }
            e.mem.set_f32(0x011f_9468, 4.0);
            e.mem
                .set_f32(this + 0x34, if c.word(3) == 0 { 4.0 } else { f32::NAN });
            vec![this, geom, c.word(2), e.mem.alloc(4), 0, acc, c.word(3)]
        })
        .run()
        .assert_same();
}
