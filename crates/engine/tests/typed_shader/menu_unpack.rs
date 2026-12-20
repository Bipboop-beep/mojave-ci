use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{menu_unpack, SHADER};

const RECTANGLE_COUNT_011AE5E2: u32 = 0x011a_e5e2;

const REBUILD_FLAG_011AE5D4: u32 = 0x011a_e5d4;

const RECTANGLES_011AE5DC: u32 = 0x011a_e5dc;

const HOLDER_011F91AC: u32 = 0x011f_91ac;

const RENDERER_011F4748: u32 = 0x011f_4748;

const ASPECT_01021790: u32 = 0x0102_1790;

const WIDTH_0106E960: u32 = 0x0106_e960;

const HEIGHT_0106E7F8: u32 = 0x0106_e7f8;

const TWO_01011590: u32 = 0x0101_1590;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const GET_RENDERED_TEXTURE: u32 = 0x00ba_3770;

const SCREEN_ELEMENTS_DATA_CONSTRUCT: u32 = 0x00a8_81e0;

const SCREEN_ELEMENTS_CONSTRUCT: u32 = 0x00a8_7810;

const DATA_INSERT: u32 = 0x00a8_7ae0;

const DATA_SET_RECTANGLE: u32 = 0x00a8_8020;

const DATA_UPDATE_BOUND: u32 = 0x00a8_7900;

const DATA_SET_TEXTURES: u32 = 0x00a8_8130;

const DATA_SET_CONSISTENCY: u32 = 0x00a6_7050;

const MAKE_FIXED_STRING: u32 = 0x00a5_b690;

const SET_NAME_00A5B950: u32 = 0x00a5_b950;

const UPDATE_PROPERTIES: u32 = 0x00a5_a040;

const UPDATE_00A59C60: u32 = 0x00a5_9c60;

const SET_VS_CONSTANTS: u32 = 0x00c0_3c80;

const SCREEN_ELEMENTS_DRAW: u32 = 0x00a8_7790;

const STUB: AbiFn = |_, _| Ret::default();

const SHADER_VTABLE: u32 = 0x0f00_1000;

const SLOT_50: u32 = 0x0f00_0050;

const SLOT_148: u32 = 0x0f00_0148;

const SOURCE_VTABLE: u32 = 0x0f00_2000;

const SOURCE_C8: u32 = 0x0f00_00c8;

const TARGET_B0: u32 = 0x0f00_00b0;

const RENDERER_VTABLE: u32 = 0x0f00_3000;

const RENDERER_190: u32 = 0x0f00_0190;

struct World {
    this: u32,
    source: u32,
    holder: u32,
    renderer: u32,
    size: u32,
}

fn world(e: &mut Engine) -> World {
    for page in [
        0x0101_1000u32,
        0x0102_1000,
        0x0106_e000,
        0x0109_9000,
        0x0109_b000,
        0x011a_e000,
        0x011f_4000,
        0x011f_9000,
        0x0120_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(ASPECT_01021790, f64::from(4.0f32 / 3.0));
    e.mem.set_f64(WIDTH_0106E960, 1280.0);
    e.mem.set_f64(HEIGHT_0106E7F8, 960.0);
    e.mem.set_f64(TWO_01011590, 2.0);
    e.mem.set_f32(TWO_TO_32_01099378, 4_294_967_296.0);
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(SCREEN_ELEMENTS_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(SCREEN_ELEMENTS_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0x0f00_4000);
        e.mem.set_u32(a[0] + 0xb8, a[1]);
        a[0].into_ret()
    });
    e.put_vtable(0x0f00_4000, &[0, 0x0f00_0004]);
    for quiet in [
        0x0f00_0004,
        DATA_INSERT,
        DATA_SET_RECTANGLE,
        DATA_UPDATE_BOUND,
        DATA_SET_TEXTURES,
        DATA_SET_CONSISTENCY,
        SET_NAME_00A5B950,
        UPDATE_PROPERTIES,
        UPDATE_00A59C60,
        SET_VS_CONSTANTS,
        SCREEN_ELEMENTS_DRAW,
        SLOT_50,
        SLOT_148,
        RENDERER_190,
    ] {
        e.register(quiet, STUB);
    }
    e.register(MAKE_FIXED_STRING, |_, _| 0x0d00_0008u32.into_ret());
    e.map(0x0d00_0000, 0x10);
    let rendered = e.mem.alloc(8);
    e.mem.set_u32(rendered, 0x0f00_4000);
    e.mem.set_u32(rendered + 4, 1);
    e.register_double(GET_RENDERED_TEXTURE, move |_, _| rendered.into_ret());

    let mut slots = vec![0u32; 0x53];
    slots[0x14] = SLOT_50;
    slots[0x52] = SLOT_148;
    e.put_vtable(SHADER_VTABLE, &slots);
    let shader = e.mem.alloc(0x100);
    e.mem.set_u32(shader, SHADER_VTABLE);
    let this = shader + 0x6c;
    let image_texture = e.mem.alloc(4);
    let image_texture_holder = e.mem.alloc(4);
    e.mem.set_u32(image_texture_holder, image_texture);
    e.mem.set_u32(this + 0x2c, image_texture_holder);

    let mut slots = vec![0u32; 0x33];
    slots[0x32] = SOURCE_C8;
    slots[0x2c] = TARGET_B0;
    e.put_vtable(SOURCE_VTABLE, &slots);
    let size = e.mem.alloc(0x10);
    e.mem.set_u32(size + 8, 1600);
    e.mem.set_u32(size + 0xc, 900);
    let target = e.mem.alloc(4);
    e.mem.set_u32(target, SOURCE_VTABLE);
    e.register_double(SOURCE_C8, move |_, _| target.into_ret());
    e.register_double(TARGET_B0, move |_, _| size.into_ret());
    let source = e.mem.alloc(4);
    e.mem.set_u32(source, SOURCE_VTABLE);
    let holder = e.mem.alloc(0x210);
    e.set_global(HOLDER_011F91AC, holder);
    let mut slots = vec![0u32; 0x65];
    slots[0x64] = RENDERER_190;
    e.put_vtable(RENDERER_VTABLE, &slots);
    let renderer = e.mem.alloc(0x210);
    e.mem.set_u32(renderer, RENDERER_VTABLE);
    e.set_global(RENDERER_011F4748, renderer);

    let record = e.mem.alloc(0x18);
    for (i, v) in [100.0f32, 50.0, 200.0, 96.0, 400.0, 480.0]
        .iter()
        .enumerate()
    {
        e.mem.set_f32(record + 4 * i as u32, *v);
    }
    let array = e.mem.alloc(8);
    e.mem.set_u32(array, record);
    e.set_global(RECTANGLES_011AE5DC, array);
    e.set_global(RECTANGLE_COUNT_011AE5E2, 1u16);

    World {
        this,
        source,
        holder,
        renderer,
        size,
    }
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn render() {
    for missing in [None, Some(SOURCE_C8), Some(TARGET_B0)] {
        Diff::new(entry!(
            0x00bb_7530,
            menu_unpack::render(Ptr, u32, u32, u32, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            let w = world(e);
            if let Some(slot) = missing {
                e.register_double(slot, |_, _| 0u32.into_ret());
            }
            e.mem.set_u32(w.size + 8, 0xf123_4567);
            e.mem.set_u32(w.size + 0xc, 0x8123_4567);
            let old = e.mem.alloc(8);
            e.mem.set_u32(old, 0x0f00_4000);
            e.mem.set_u32(old + 4, 1);
            e.mem.set_u32(w.holder + 0x200, old);
            e.mem.set_u32(w.renderer + 0x200, 1);
            e.mem.set_u8(w.renderer + 0x208, 1);
            let second = e.mem.alloc(0x18);
            for (i, value) in [39.25f32, 71.5, 86.75, 53.25, 198.0, 352.5]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(second + 4 * i as u32, value);
            }
            let array = e.global::<u32>(RECTANGLES_011AE5DC);
            e.mem.set_u32(array + 4, second);
            e.set_global(RECTANGLE_COUNT_011AE5E2, 2u16);
            e.set_global(REBUILD_FLAG_011AE5D4, 1u8);
            args![w.this, 0u32, w.source, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
    Diff::new(entry!(
        0x00bb_7530,
        menu_unpack::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let w = world(e);

        e.set_global(REBUILD_FLAG_011AE5D4, 1u8);
        args![w.this, 0u32, w.source, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_7530,
        menu_unpack::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let w = world(e);

        e.mem.set_u32(w.holder + 0x200, 0x7000);
        e.mem.set_u32(w.renderer + 0x200, 2);
        e.mem.set_u8(w.renderer + 0x208, 1);
        args![w.this, 0u32, w.source, 0x99u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_7530,
        menu_unpack::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let w = world(e);

        e.mem.set_u32(w.holder + 0x200, 0x7000);
        e.mem.set_u32(w.renderer + 0x200, 2);
        e.mem.set_u8(w.renderer + 0x208, 1);
        e.set_global(RECTANGLE_COUNT_011AE5E2, 0u16);
        args![w.this, 0u32, w.source, 0x99u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
