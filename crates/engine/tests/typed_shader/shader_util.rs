use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{shader_util, SHADER};

use engine_core::units::platform::MEMORY_MANAGER;
use std::cell::RefCell;
use std::rc::Rc;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MAP_LOCK_ENTER: u32 = 0x0065_2140;

const MAP_LOCK_LEAVE: u32 = 0x0065_2190;

const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;

const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;

const MAP_GET_NEXT: u32 = 0x0055_9120;

const POINTER_GET: u32 = 0x0055_9450;

const WORD_AT_4: u32 = 0x0072_6070;

const MAP_REMOVE_AT: u32 = 0x0040_5430;

const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;

const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;

const SCENE_GLOBAL_011F4748: u32 = 0x011f_4748;

const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;

const CONVERTED_TEXTURE_NAME: u32 = 0x011f_a050;

const BG_CONVERTED_TEXTURE_NAME: u32 = 0x011f_a054;

const SCENE_SET_ACCUMULATOR_004DC540: u32 = 0x004d_c540;

const SHADER_MANAGER_SET_ACCUMULATOR: u32 = 0x00b5_4ac0;

const TLS_ACCUMULATE_WORD: u32 = 0x2bc;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

fn nop(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn vtable(e: &mut Engine, table: u32, base: u32, slots: u32) {
    let targets: Vec<u32> = (0..slots).map(|n| base + 4 * n).collect();
    e.put_vtable(table, &targets);
}

fn accumulate_rig(e: &mut Engine) -> (u32, u32) {
    e.map(SCENE_GLOBAL_011F4748, 4);
    let scene = e.mem.alloc(0x10);
    let held = e.mem.alloc(8);
    e.mem.set_u32(held, 0x6000);
    e.mem.set_u32(scene + 8, held);
    e.set_global(SCENE_GLOBAL_011F4748, scene);
    vtable(e, 0x6000, 0x6100_0000, 0x20);
    let process = e.mem.alloc(0xd0);
    e.mem.set_u32(process, 0x6000);
    e.mem.set_u32(process + 0xc4, 0xacc);
    for a in [
        SCENE_SET_ACCUMULATOR_004DC540,
        SHADER_MANAGER_SET_ACCUMULATOR,
        NI_POINTER_DESTRUCT,
        0x6100_0048,
        0x6100_0044,
        0x6100_0004,
    ] {
        e.register(a, nop);
    }
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]) + 1;
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]) - 1;
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    (scene, process)
}

const PIXELS: u32 = 0x50;

const WIDTHS: u32 = 0x54;

const HEIGHTS: u32 = 0x58;

const OFFSETS: u32 = 0x5c;

const LEVELS: u32 = 0x60;

const PIXEL_FORMAT_TO_D3D_00E7BD20: u32 = 0x00e7_bd20;

const PIXEL_DATA_CONSTRUCT_00A7C190: u32 = 0x00a7_c190;

const D3DX_LOAD_SURFACE_FROM_SURFACE: u32 = 0x00ee_6de6;

const MEMCPY: u32 = 0x00ec_44d0;

const SOURCE_TEXTURE_CREATE: u32 = 0x00a5_ff10;

const SWITCH_011F4448: u32 = 0x011f_4448;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const D3DFMT_DXT1: u32 = 0x3154_5844;

fn pixel_data(e: &mut Engine, sizes: &[(u32, u32)]) -> u32 {
    let this = e.mem.alloc(0x74);
    let n = sizes.len() as u32;
    let widths = e.mem.alloc(4 * n);
    let heights = e.mem.alloc(4 * n);
    let offsets = e.mem.alloc(4 * n);
    let mut total = 0u32;
    for (i, (w, h)) in sizes.iter().enumerate() {
        e.mem.set_u32(widths + 4 * i as u32, *w);
        e.mem.set_u32(heights + 4 * i as u32, *h);
        e.mem.set_u32(offsets + 4 * i as u32, total);
        total += w * h * 4;
    }
    let pixels = e.mem.alloc(total.max(4));
    e.mem.set_u32(this + PIXELS, pixels);
    e.mem.set_u32(this + WIDTHS, widths);
    e.mem.set_u32(this + HEIGHTS, heights);
    e.mem.set_u32(this + OFFSETS, offsets);
    e.mem.set_u32(this + LEVELS, n);
    this
}

fn com(e: &mut Engine, base: u32, count: u32) -> u32 {
    let slots: Vec<u32> = (0..count).map(|k| base + 4 * k).collect();
    let table = e.mem.alloc(4 * count);
    for (i, s) in slots.iter().enumerate() {
        e.mem.set_u32(table + 4 * i as u32, *s);
        e.register(*s, |_, _| Ret::default());
    }
    let object = e.mem.alloc(0x300);
    e.mem.set_u32(object, table);
    object
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_core::typed::leaf::LEAVES)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::facegen::FACEGEN)
        .family_with_doubles(&engine_typed::main_unit::MAIN)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn wireframe() {
    Diff::new(entry!(0x00b6_b910, shader_util::wireframe(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            e.register(0x00ba_91a0, |_, _| Ret::default());
            args![0x8000u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b910, shader_util::wireframe(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            e.register(0x00ba_91a0, |_, _| Ret::default());
            args![0x9000u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_bounds() {
    Diff::new(entry!(0x0065_03b0, shader_util::update_bounds(Ptr)))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0x20);
            let removable = e.mem.alloc(0x10);
            let kept = e.mem.alloc(0x10);
            let flag_one = e.mem.alloc(8);
            let flag_zero = e.mem.alloc(8);
            e.mem.set_u32(flag_one + 4, 1);
            e.mem.set_u32(removable + 8, flag_one);
            e.mem.set_u32(kept + 8, flag_zero);
            e.register(MAP_LOCK_ENTER, nop);
            e.register(MAP_LOCK_LEAVE, nop);
            e.register(MAP_FIRST_POSITION, |_, _| 0x77u32.into_ret());
            e.register(NI_POINTER_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(NI_POINTER_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(NI_POINTER_DESTRUCT, nop);
            let entries = Rc::new(RefCell::new(vec![
                (0x88u32, 11u32, removable),
                (0, 12, kept),
            ]));
            let feed = entries.clone();
            e.register_double(MAP_GET_NEXT, move |e, a| {
                let (next, key, value) = feed.borrow_mut().remove(0);
                e.mem.set_u32(a[1], next);
                e.mem.set_u32(a[2], key);
                e.mem.set_u32(a[3], value);
                Ret::default()
            });
            e.register(POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
            e.register(WORD_AT_4, |e, a| e.mem.u32(a[0] + 4).into_ret());
            e.register(MAP_REMOVE_AT, nop);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn init_sdm() {
    Diff::new(entry!(0x00b6_ba70, shader_util::init_sdm()))
        .with(check)
        .setup(|e, _| {
            e.map(CONVERTED_TEXTURE_NAME, 8);
            let first = Rc::new(RefCell::new(0u32));
            let seen = first.clone();
            e.register_double(MEMORY_ALLOCATE, move |e, a| {
                assert_eq!(a, &[MEMORY_MANAGER, 4]);
                let mut b = seen.borrow_mut();

                let p = if *b == 0 { e.mem.alloc(4) } else { 0 };
                if *b == 0 {
                    *b = p;
                }
                p.into_ret()
            });
            e.register(FIXED_STRING_FROM_TEXT, |_, a| (a[0] + 1).into_ret());
            e.set_global(BG_CONVERTED_TEXTURE_NAME, 0x55u32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn fade_alpha() {
    Diff::new(entry!(0x00b6_bb30, shader_util::fade_alpha(Ptr, f32)))
        .with(check)
        .setup(|e, _| {
            vtable(e, 0x6000, 0x6100_0000, 0x10);
            e.register(0x6100_0018, |e, a| {
                if e.mem.u32(a[0] + 0x40) == 1 { a[0] } else { 0 }.into_ret()
            });
            e.register(0x6100_000c, |e, a| e.mem.u32(a[0] + 0x44).into_ret());
            let bound = e.mem.alloc(0x10);
            e.mem.set_u32(bound + 0xc, 2.0f32.to_bits());
            let make_node = |e: &mut Engine, children: &[u32]| {
                let node = e.mem.alloc(0xb0);
                e.mem.set_u32(node, 0x6000);
                e.mem.set_u32(node + 0x20, bound);
                let array = e.mem.alloc(16);
                for (i, c) in children.iter().enumerate() {
                    e.mem.set_u32(array + 4 * i as u32, *c);
                }
                e.mem.set_u32(node + 0xa0, array);
                e.mem.set_u16(node + 0xa6, children.len() as u16);
                node
            };
            let property = e.mem.alloc(0x30);
            let skipped = e.mem.alloc(0x30);
            e.mem.set_u32(skipped + 0x1c, 0xffff_ffff);
            let geometry = e.mem.alloc(0xb0);
            e.mem.set_u32(geometry, 0x6000);
            e.mem.set_u32(geometry + 0x40, 1);
            e.mem.set_u32(geometry + 0xa8, property);
            let other = e.mem.alloc(0xb0);
            e.mem.set_u32(other, 0x6000);
            e.mem.set_u32(other + 0x40, 1);
            e.mem.set_u32(other + 0xa8, skipped);
            let deep = e.mem.alloc(0x30);
            let deep_geometry = e.mem.alloc(0xb0);
            e.mem.set_u32(deep_geometry, 0x6000);
            e.mem.set_u32(deep_geometry + 0x40, 1);
            e.mem.set_u32(deep_geometry + 0xa8, deep);
            let inner = make_node(e, &[other, deep_geometry]);
            let holder = e.mem.alloc(0xb0);
            e.mem.set_u32(holder, 0x6000);
            e.mem.set_u32(holder + 0x44, inner);
            let root = make_node(e, &[geometry, 0, holder]);
            args![root, 0.25f32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_bb30, shader_util::fade_alpha(Ptr, f32)))
        .with(check)
        .setup(|e, _| {
            vtable(e, 0x6000, 0x6100_0000, 0x10);
            e.register(0x6100_0018, |e, a| {
                if e.mem.u32(a[0] + 0x40) == 1 { a[0] } else { 0 }.into_ret()
            });
            e.register(0x6100_000c, |e, a| e.mem.u32(a[0] + 0x44).into_ret());
            let bound = e.mem.alloc(0x10);
            let make_node = |e: &mut Engine, children: &[u32]| {
                let node = e.mem.alloc(0xb0);
                e.mem.set_u32(node, 0x6000);
                e.mem.set_u32(node + 0x20, bound);
                let array = e.mem.alloc(16);
                for (i, c) in children.iter().enumerate() {
                    e.mem.set_u32(array + 4 * i as u32, *c);
                }
                e.mem.set_u32(node + 0xa0, array);
                e.mem.set_u16(node + 0xa6, children.len() as u16);
                node
            };
            let property = e.mem.alloc(0x30);
            let skipped = e.mem.alloc(0x30);
            e.mem.set_u32(skipped + 0x1c, 0xffff_ffff);
            let geometry = e.mem.alloc(0xb0);
            e.mem.set_u32(geometry, 0x6000);
            e.mem.set_u32(geometry + 0x40, 1);
            e.mem.set_u32(geometry + 0xa8, property);
            let other = e.mem.alloc(0xb0);
            e.mem.set_u32(other, 0x6000);
            e.mem.set_u32(other + 0x40, 1);
            e.mem.set_u32(other + 0xa8, skipped);
            let deep = e.mem.alloc(0x30);
            let deep_geometry = e.mem.alloc(0xb0);
            e.mem.set_u32(deep_geometry, 0x6000);
            e.mem.set_u32(deep_geometry + 0x40, 1);
            e.mem.set_u32(deep_geometry + 0xa8, deep);
            let inner = make_node(e, &[other, deep_geometry]);
            let holder = e.mem.alloc(0xb0);
            e.mem.set_u32(holder, 0x6000);
            e.mem.set_u32(holder + 0x44, inner);
            let root = make_node(e, &[geometry, 0, holder]);
            e.mem.set_u32(property + 0x2c, 0);
            e.mem.set_u32(bound + 0xc, 0x8000_0000);
            args![root, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_bb30, shader_util::fade_alpha(Ptr, f32)))
        .with(check)
        .setup(|e, _| {
            vtable(e, 0x6000, 0x6100_0000, 0x10);
            e.register(0x6100_0018, |e, a| {
                if e.mem.u32(a[0] + 0x40) == 1 { a[0] } else { 0 }.into_ret()
            });
            e.register(0x6100_000c, |e, a| e.mem.u32(a[0] + 0x44).into_ret());
            let bound = e.mem.alloc(0x10);
            let make_node = |e: &mut Engine, children: &[u32]| {
                let node = e.mem.alloc(0xb0);
                e.mem.set_u32(node, 0x6000);
                e.mem.set_u32(node + 0x20, bound);
                let array = e.mem.alloc(16);
                for (i, c) in children.iter().enumerate() {
                    e.mem.set_u32(array + 4 * i as u32, *c);
                }
                e.mem.set_u32(node + 0xa0, array);
                e.mem.set_u16(node + 0xa6, children.len() as u16);
                node
            };
            let property = e.mem.alloc(0x30);
            let skipped = e.mem.alloc(0x30);
            e.mem.set_u32(skipped + 0x1c, 0xffff_ffff);
            let geometry = e.mem.alloc(0xb0);
            e.mem.set_u32(geometry, 0x6000);
            e.mem.set_u32(geometry + 0x40, 1);
            e.mem.set_u32(geometry + 0xa8, property);
            let other = e.mem.alloc(0xb0);
            e.mem.set_u32(other, 0x6000);
            e.mem.set_u32(other + 0x40, 1);
            e.mem.set_u32(other + 0xa8, skipped);
            let deep = e.mem.alloc(0x30);
            let deep_geometry = e.mem.alloc(0xb0);
            e.mem.set_u32(deep_geometry, 0x6000);
            e.mem.set_u32(deep_geometry + 0x40, 1);
            e.mem.set_u32(deep_geometry + 0xa8, deep);
            let inner = make_node(e, &[other, deep_geometry]);
            let holder = e.mem.alloc(0xb0);
            e.mem.set_u32(holder, 0x6000);
            e.mem.set_u32(holder + 0x44, inner);
            let root = make_node(e, &[geometry, 0, holder]);
            e.mem.set_u32(property + 0x2c, 0);
            e.mem.set_u32(bound + 0xc, 0x7fc0_0000);
            args![root, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn accumulate_scene() {
    Diff::new(entry!(
        0x00b6_bee0,
        shader_util::accumulate_scene(u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (_scene, process) = accumulate_rig(e);
        args![1u32, 0u32, process].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_bee0,
        shader_util::accumulate_scene(u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (_scene, process) = accumulate_rig(e);
        args![1u32, 2u32, process].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_bee0,
        shader_util::accumulate_scene(u32, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (_scene, process) = accumulate_rig(e);
        let tls = e.tls();
        e.mem.set_u32(tls + TLS_ACCUMULATE_WORD, 1);
        args![1u32, 2u32, process].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn accumulate_list() {
    Diff::new(entry!(
        0x00b6_bfc0,
        shader_util::accumulate_list(u32, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (_, process) = accumulate_rig(e);

        let n4 = e.mem.alloc(12);
        let n3 = e.mem.alloc(12);
        let n2 = e.mem.alloc(12);
        let n1 = e.mem.alloc(12);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(n1 + 8, 0xa);
        e.mem.set_u32(n2, n3);
        e.mem.set_u32(n2 + 8, 0xb);
        e.mem.set_u32(n3, n4);
        e.mem.set_u32(n3 + 8, 0xc);
        let list = e.mem.alloc(12);
        e.mem.set_u32(list, n1);
        args![7u32, list, process].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_bfc0,
        shader_util::accumulate_list(u32, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (_, process) = accumulate_rig(e);

        let n4 = e.mem.alloc(12);
        let n3 = e.mem.alloc(12);
        let n2 = e.mem.alloc(12);
        let n1 = e.mem.alloc(12);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(n1 + 8, 0xa);
        e.mem.set_u32(n2, n3);
        e.mem.set_u32(n2 + 8, 0xb);
        e.mem.set_u32(n3, n4);
        e.mem.set_u32(n3 + 8, 0xc);
        let list = e.mem.alloc(12);
        e.mem.set_u32(list, 0);
        args![7u32, list, process].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn pixels() {
    Diff::new(entry!(0x00b6_b940, shader_util::pixels(u32)))
        .with(check)
        .setup(|e, _| {
            let sizes = [
                (2, 2),
                (2, 1),
                (1, 2),
                (1, 1),
                (1, 1),
                (1, 1),
                (1, 1),
                (1, 1),
            ];
            let data = pixel_data(e, &sizes);
            args![data].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b940, shader_util::pixels(u32)))
        .with(check)
        .setup(|_, _| vec![0])
        .run()
        .assert_same();
}
#[test]
fn sample_texture() {
    Diff::new(entry!(0x00b6_bbd0, shader_util::sample_texture(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x011f_a000, 0x1000);
            e.map(0x011a_9000, 0x1000);
            let format = e.mem.alloc(0x44);
            e.mem.set_u32(format, 0xf0f0);
            args![0x10u32, format].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_bbd0, shader_util::sample_texture(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x011f_a000, 0x1000);
            e.map(0x011a_9000, 0x1000);
            let format = e.mem.alloc(0x44);
            e.mem.set_u32(format, 0xf0f0);
            let device = com(e, 0x0f10_0000, 0x30);
            let renderer = e.mem.alloc(0x290);
            e.mem.set_u32(renderer + 0x288, device);
            e.mem.set_u32(SCENE_GLOBAL_011F4748, renderer);
            let texture = com(e, 0x0f20_0000, 0x30);
            e.register(0x0f20_0000 + 0x94, |_, _| 2u32.into_ret());
            e.register(0x0f20_0000 + 0x98, |_, _| 1u32.into_ret());
            let renderer_data = com(e, 0x0f30_0000, 0x30);
            e.mem.set_u32(texture + 0x24, renderer_data);
            let d3d_texture = com(e, 0x0f40_0000, 0x30);
            e.register_double(0x0f30_0000 + 0x9c, move |_, _| d3d_texture.into_ret());
            let system = com(e, 0x0f50_0000, 0x30);
            e.register_double(0x0f10_0000 + 0x5c, move |e, a| {
                e.mem.set_u32(a[7], system);
                Ret::default()
            });
            let surface = com(e, 0x0f60_0000, 0x30);
            let source = com(e, 0x0f70_0000, 0x30);
            e.register_double(0x0f40_0000 + 0x48, move |e, a| {
                e.mem.set_u32(a[2], source);
                Ret::default()
            });
            e.register_double(0x0f50_0000 + 0x48, move |e, a| {
                e.mem.set_u32(a[2], surface);
                Ret::default()
            });
            let bits = e.mem.alloc(8);
            e.mem.set_u32(bits, 0x4433_2211);
            e.mem.set_u32(bits + 4, 0x8877_6655);
            e.register_double(0x0f60_0000 + 0x34, move |e, a| {
                e.mem.set_u32(a[1], 8);
                e.mem.set_u32(a[1] + 4, bits);
                Ret::default()
            });
            e.register(D3DX_LOAD_SURFACE_FROM_SURFACE, |_, _| Ret::default());
            e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            let made = pixel_data(e, &[(2, 1)]);
            e.register_double(PIXEL_DATA_CONSTRUCT_00A7C190, move |_, _| made.into_ret());
            e.register(MEMCPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register(SOURCE_TEXTURE_CREATE, |e, _| {
                assert_eq!(e.mem.u8(SWITCH_011F4448), 0);
                0x5050u32.into_ret()
            });
            let name = e.mem.alloc(4);
            e.mem.set_u32(name, 0xaaaa);
            e.mem.set_u32(CONVERTED_TEXTURE_NAME, name);
            e.mem.set_u8(SWITCH_011F4448, 7);
            e.register(PIXEL_FORMAT_TO_D3D_00E7BD20, |_, _| 0x16u32.into_ret());
            args![texture, format].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_bbd0, shader_util::sample_texture(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x011f_a000, 0x1000);
            e.map(0x011a_9000, 0x1000);
            let format = e.mem.alloc(0x44);
            e.mem.set_u32(format, 0xf0f0);
            let device = com(e, 0x0f10_0000, 0x30);
            let renderer = e.mem.alloc(0x290);
            e.mem.set_u32(renderer + 0x288, device);
            e.mem.set_u32(SCENE_GLOBAL_011F4748, renderer);
            let texture = com(e, 0x0f20_0000, 0x30);
            e.register(0x0f20_0000 + 0x94, |_, _| 2u32.into_ret());
            e.register(0x0f20_0000 + 0x98, |_, _| 1u32.into_ret());
            let renderer_data = com(e, 0x0f30_0000, 0x30);
            e.mem.set_u32(texture + 0x24, renderer_data);
            let d3d_texture = com(e, 0x0f40_0000, 0x30);
            e.register_double(0x0f30_0000 + 0x9c, move |_, _| d3d_texture.into_ret());
            let system = com(e, 0x0f50_0000, 0x30);
            e.register_double(0x0f10_0000 + 0x5c, move |e, a| {
                e.mem.set_u32(a[7], system);
                Ret::default()
            });
            let surface = com(e, 0x0f60_0000, 0x30);
            let source = com(e, 0x0f70_0000, 0x30);
            e.register_double(0x0f40_0000 + 0x48, move |e, a| {
                e.mem.set_u32(a[2], source);
                Ret::default()
            });
            e.register_double(0x0f50_0000 + 0x48, move |e, a| {
                e.mem.set_u32(a[2], surface);
                Ret::default()
            });
            let bits = e.mem.alloc(8);
            e.mem.set_u32(bits, 0x4433_2211);
            e.mem.set_u32(bits + 4, 0x8877_6655);
            e.register_double(0x0f60_0000 + 0x34, move |e, a| {
                e.mem.set_u32(a[1], 8);
                e.mem.set_u32(a[1] + 4, bits);
                Ret::default()
            });
            e.register(D3DX_LOAD_SURFACE_FROM_SURFACE, |_, _| Ret::default());
            e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            let made = pixel_data(e, &[(2, 1)]);
            e.register_double(PIXEL_DATA_CONSTRUCT_00A7C190, move |_, _| made.into_ret());
            e.register(MEMCPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register(SOURCE_TEXTURE_CREATE, |e, _| {
                assert_eq!(e.mem.u8(SWITCH_011F4448), 0);
                0x5050u32.into_ret()
            });
            let name = e.mem.alloc(4);
            e.mem.set_u32(name, 0xaaaa);
            e.mem.set_u32(CONVERTED_TEXTURE_NAME, name);
            e.mem.set_u8(SWITCH_011F4448, 7);
            e.register(PIXEL_FORMAT_TO_D3D_00E7BD20, |e, a| {
                assert_eq!(e.mem.u32(a[0]), 0xf0f0);
                0x20u32.into_ret()
            });
            args![texture, format].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_bbd0, shader_util::sample_texture(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_4000, 0x1000);
            e.map(0x011f_a000, 0x1000);
            e.map(0x011a_9000, 0x1000);
            let format = e.mem.alloc(0x44);
            e.mem.set_u32(format, 0xf0f0);
            let device = com(e, 0x0f10_0000, 0x30);
            let renderer = e.mem.alloc(0x290);
            e.mem.set_u32(renderer + 0x288, device);
            e.mem.set_u32(SCENE_GLOBAL_011F4748, renderer);
            let texture = com(e, 0x0f20_0000, 0x30);
            e.register(0x0f20_0000 + 0x94, |_, _| 2u32.into_ret());
            e.register(0x0f20_0000 + 0x98, |_, _| 1u32.into_ret());
            let renderer_data = com(e, 0x0f30_0000, 0x30);
            e.mem.set_u32(texture + 0x24, renderer_data);
            let d3d_texture = com(e, 0x0f40_0000, 0x30);
            e.register_double(0x0f30_0000 + 0x9c, move |_, _| d3d_texture.into_ret());
            let system = com(e, 0x0f50_0000, 0x30);
            e.register_double(0x0f10_0000 + 0x5c, move |e, a| {
                e.mem.set_u32(a[7], system);
                Ret::default()
            });
            let surface = com(e, 0x0f60_0000, 0x30);
            let source = com(e, 0x0f70_0000, 0x30);
            e.register_double(0x0f40_0000 + 0x48, move |e, a| {
                e.mem.set_u32(a[2], source);
                Ret::default()
            });
            e.register_double(0x0f50_0000 + 0x48, move |e, a| {
                e.mem.set_u32(a[2], surface);
                Ret::default()
            });
            let bits = e.mem.alloc(8);
            e.mem.set_u32(bits, 0x4433_2211);
            e.mem.set_u32(bits + 4, 0x8877_6655);
            e.register_double(0x0f60_0000 + 0x34, move |e, a| {
                e.mem.set_u32(a[1], 8);
                e.mem.set_u32(a[1] + 4, bits);
                Ret::default()
            });
            e.register(D3DX_LOAD_SURFACE_FROM_SURFACE, |_, _| Ret::default());
            e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            let made = pixel_data(e, &[(2, 1)]);
            e.register_double(PIXEL_DATA_CONSTRUCT_00A7C190, move |_, _| made.into_ret());
            e.register(MEMCPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register(SOURCE_TEXTURE_CREATE, |e, _| {
                assert_eq!(e.mem.u8(SWITCH_011F4448), 0);
                0x5050u32.into_ret()
            });
            let name = e.mem.alloc(4);
            e.mem.set_u32(name, 0xaaaa);
            e.mem.set_u32(CONVERTED_TEXTURE_NAME, name);
            e.mem.set_u8(SWITCH_011F4448, 7);

            e.register(PIXEL_FORMAT_TO_D3D_00E7BD20, |_, _| D3DFMT_DXT1.into_ret());
            args![texture, format].to_vec()
        })
        .run()
        .assert_same();
}
