use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::layout::BSShaderProperty;
use engine_typed::shader::{unlit_slots, SHADER};

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;

const CHECK_CREATE_WATER_FOG_PASS_ARRAY_00BA97B0: u32 = 0x00ba_97b0;

const CALLBACK: u32 = 0x0f00_0100;

const GET_RTTI: u32 = 0x0f00_0108;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::render::RENDER)
}
#[test]
fn visit_textures() {
    Diff::new(entry!(
        0x00b6_f8d0,
        unlit_slots::visit_textures(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.put_vtable(0x0f00_1000, &[0, 0, GET_RTTI]);
        e.register(GET_RTTI, |e, a| e.mem.u32(a[0] + 8).into_ret());
        e.register(CALLBACK, |_, _| Ret::default());
        let own = e.mem.alloc(8);
        e.mem.set_u32(own + 4, SOURCE_TEXTURE_RTTI);
        let texture = e.mem.alloc(0x10);
        e.mem.set_u32(texture, 0x0f00_1000);
        e.mem.set_u32(texture + 8, own);
        let this = e.mem.alloc(0x88);
        e.mem.set_u32(this + 0x60, texture);
        args![this, CALLBACK, 9u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_f8d0,
        unlit_slots::visit_textures(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.put_vtable(0x0f00_1000, &[0, 0, GET_RTTI]);
        e.register(GET_RTTI, |e, a| e.mem.u32(a[0] + 8).into_ret());
        e.register(CALLBACK, |_, _| Ret::default());
        let own = e.mem.alloc(8);
        let texture = e.mem.alloc(0x10);
        e.mem.set_u32(texture, 0x0f00_1000);
        e.mem.set_u32(texture + 8, own);
        let this = e.mem.alloc(0x88);
        e.mem.set_u32(this + 0x60, texture);
        e.mem.set_u32(own + 4, 0);
        args![this, CALLBACK, 9u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_f8d0,
        unlit_slots::visit_textures(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.put_vtable(0x0f00_1000, &[0, 0, GET_RTTI]);
        e.register(GET_RTTI, |e, a| e.mem.u32(a[0] + 8).into_ret());
        e.register(CALLBACK, |_, _| Ret::default());
        let own = e.mem.alloc(8);
        let texture = e.mem.alloc(0x10);
        e.mem.set_u32(texture, 0x0f00_1000);
        e.mem.set_u32(texture + 8, own);
        let this = e.mem.alloc(0x88);
        e.mem.set_u32(own + 4, 0);
        e.mem.set_u32(this + 0x60, 0);
        args![this, CALLBACK, 9u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn fog_passes() {
    Diff::new(entry!(
        0x00b6_f930,
        unlit_slots::fog_passes(Ptr<BSShaderProperty>, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        e.register(CHECK_CREATE_WATER_FOG_PASS_ARRAY_00BA97B0, |_, _| {
            Ret::default()
        });
        e.register(RENDER_PASS_ARRAY_ADD, |_, _| Ret::default());
        let list = e.mem.alloc(0x14);
        let this = e.mem.alloc(0x88);
        e.mem.set_u32(this + 0x50, list);
        let geometry = e.mem.alloc(0xa0);
        let bits = c.word(0);
        if bits == 8 {
            e.mem.set_u32(list + 0x10, 1);
        } else {
            let property = e.mem.alloc(0x20);
            e.mem.set_u32(geometry + 0x9c, property);
            e.mem.set_u16(property + 0x18, ((bits & 2) << 8) as u16);
            e.mem.set_u8(this + 0x24, ((bits & 4) << 3) as u8);
            e.mem.set_u8(this + 0x20, ((bits & 1) << 1) as u8);
        }
        args![this, geometry].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn passes() {
    Diff::new(entry!(
        0x00b6_f5c0,
        unlit_slots::passes(Ptr<BSShaderProperty>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ]),
    ])
    .setup(|e, c| {
        let rtti = if c.word(0) == 1 { 0x0120_2560u32 } else { 0 };
        let slot30 = u32::from(c.word(0) == 2);
        e.register(0x00ba_8ab0, |e, a| {
            e.mem.set_u32(a[0] + 0x28, a[1]);
            Ret::default()
        });
        e.register(0x00ba_95e0, |_, _| Ret::default());
        e.register(RENDER_PASS_ARRAY_ADD, |e, a| {
            e.mem.set_u32(a[0] + 0x10, 1);
            Ret::default()
        });
        e.register(0x004a_2020, |e, a| {
            let word = e.mem.u32(a[0] + 0x20 + (a[1] >> 5) * 4);
            (word & (1 << (a[1] % 32)) != 0).into_ret()
        });
        e.register_double(0x5008, move |_, _| rtti.into_ret());
        e.register_double(0x5030, move |_, _| slot30.into_ret());
        let this = e.mem.alloc(0x120);
        let pass = e.mem.alloc(0x10);
        let list = e.mem.alloc(0x14);
        let elements = e.mem.alloc(4);
        e.mem.set_u32(elements, pass);
        e.mem.set_u32(list + 4, elements);
        e.mem.set_u32(this + 0x3c, list);
        e.mem.set_u32(this + 0x38, 0xffff_ffff);
        e.mem.set_f32(this + 0x28, 1.0);
        e.mem.set_f32(this + 0x2c, 1.0);
        let geometry = e.mem.alloc(0xc0);
        let vtable = e.mem.alloc(0x34);
        e.mem.set_u32(vtable + 8, 0x5008);
        e.mem.set_u32(vtable + 0x30, 0x5030);
        e.mem.set_u32(geometry, vtable);
        let state_object = e.mem.alloc(0x20);
        e.mem.set_u32(geometry + 0x9c, state_object);
        let b8 = e.mem.alloc(0x70);
        e.mem.set_u32(geometry + 0xb8, b8);
        let render_state = e.mem.alloc(0x40);

        let bits = c.word(1);
        e.mem.set_u8(b8 + 0x6c, (bits & 1) as u8);
        e.mem.set_u32(
            this + 0x20,
            [0, 2, 8, 0x40, 0x0400_0000, 0x0800_0000][(bits % 6) as usize],
        );
        e.mem
            .set_u32(this + 0x24, [0, 2, 4, 0x20, 0x80000][(bits % 5) as usize]);
        e.mem.set_u32(this + 0x60, bits & 1);
        e.mem.set_u8(state_object + 0x18, ((bits >> 1) & 1) as u8);
        if bits == 4 {
            e.mem.set_u32(this + 0x1c, 0x11);
            e.mem.set_u32(this + 0x114, 8);
        }
        if bits == 5 {
            e.mem.set_u32(render_state + 0x34, 2);
        }
        if bits == 6 {
            e.mem.set_u32(this + 0x38, 0x103);
        }
        if bits >= 16 {
            e.mem.set_u32(this + 0x20, 0);
            e.mem.set_u32(this + 0x24, 0);
            e.mem.set_u32(this + 0x60, 0);
            e.mem.set_u8(state_object + 0x18, 0);
            match bits {
                16 | 17 => {
                    e.mem.set_u32(this + 0x20, 0x40);
                    e.mem.set_u32(this + 0x24, (bits & 1) << 5);
                }
                18 => {
                    e.mem.set_u32(this + 0x1c, 0x11);
                    e.mem.set_u32(this + 0x114, 8);
                }
                19 => e.mem.set_f32(this + 0x2c, 0.75),
                _ => e.mem.set_f32(this + 0x2c, f32::NAN),
            }
        }
        if bits & 8 != 0 {
            let alpha = e.mem.alloc(0x40);
            e.mem.set_f32(alpha + 0x3c, 0.25);
            e.mem.set_u32(geometry + 0xa4, alpha);
        }
        vec![
            this,
            geometry,
            3,
            0,
            if bits == 7 { 7 } else { 1 },
            render_state,
            0,
        ]
    })
    .run()
    .assert_same();
}
