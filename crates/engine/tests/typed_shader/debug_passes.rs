use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{debug_passes, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NI_ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const CONSTANT_MAP_CONSTRUCT_00B7E330: u32 = 0x00b7_e330;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, REFERENCE_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const RENDERER_OBJECT_011F4748: u32 = 0x011f_4748;

const TWO_POWER_32_01099378: u32 = 0x0109_9378;

const RECT_LEFT_010181BC: u32 = 0x0101_81bc;

const RECT_OFFSET_0103C7C8: u32 = 0x0103_c7c8;

const COLUMN_STEP_01011588: u32 = 0x0101_1588;

const ROW_STEP_01011598: u32 = 0x0101_1598;

const WIDTH_SCALE_0106B168: u32 = 0x0106_b168;

const HEIGHT_SCALE_010760F0: u32 = 0x0107_60f0;

const SET_RECTANGLE: u32 = 0x00a8_8020;

const UPDATE_BOUND: u32 = 0x00a8_7900;

const SCREEN_ELEMENTS_DRAW: u32 = 0x00a8_7790;

const CALL_00BE0870: u32 = 0x00be_0870;

const SCREEN_ELEMENTS_DATA_CONSTRUCT: u32 = 0x00a8_81e0;

const SCREEN_ELEMENTS_CONSTRUCT: u32 = 0x00a8_7810;

const SCREEN_ELEMENTS_DATA_INSERT: u32 = 0x00a8_7ae0;

const SCREEN_ELEMENTS_DATA_SET_TEXTURES: u32 = 0x00a8_8130;

const UPDATE_PROPERTIES: u32 = 0x00a5_a040;

const UPDATE_00A59C60: u32 = 0x00a5_9c60;

const RECT_LEFT_01012054: u32 = 0x0101_2054;

const RECT_WIDTH_010162C0: u32 = 0x0101_62c0;

const RECT_HEIGHT_0104A494: u32 = 0x0104_a494;

const SLOTS: u32 = 0x0e00_0000;

const VTABLE: u32 = 0x0e80_0000;

fn vtable(e: &mut Engine, n: u32) -> u32 {
    let table = VTABLE + n * 0x1000;
    let targets: Vec<u32> = (0..0x70u32).map(|i| SLOTS + n * 0x1000 + 4 * i).collect();
    e.put_vtable(table, &targets);
    table
}

fn slot(n: u32, offset: u32) -> u32 {
    SLOTS + n * 0x1000 + offset
}

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

fn map_globals(e: &mut Engine) {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_6000,
        0x0101_8000,
        0x0103_c000,
        0x0104_a000,
        0x0106_b000,
        0x0107_6000,
        0x0109_9000,
        0x011a_e000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(TWO_POWER_32_01099378, 4_294_967_296.0f32);
    e.set_global(RECT_LEFT_010181BC, 0.05f32);
    e.set_global(RECT_OFFSET_0103C7C8, 0.05f64);
    e.set_global(COLUMN_STEP_01011588, 0.5f64);
    e.set_global(ROW_STEP_01011598, -0.5f64);
    e.set_global(WIDTH_SCALE_0106B168, 0.5f64);
    e.set_global(HEIGHT_SCALE_010760F0, -0.5f64);
}

fn draw_rig(e: &mut Engine, textures: &[(u32, u32, u32)], mode: u32) -> (u32, u32, Vec<u32>) {
    rig(e);
    map_globals(e);
    let this = e.mem.alloc(0xc0);
    let table3 = vtable(e, 3);
    e.mem.set_u32(this, table3);
    let screen = e.mem.alloc(0xc4);
    let table0 = vtable(e, 0);
    e.mem.set_u32(screen, table0);
    e.mem.set_u32(screen + 4, 1);
    e.mem.set_u32(screen + 0xb8, 0x5555);
    e.mem.set_u32(this + 0xac, screen);
    let table1 = vtable(e, 1);
    let mut made = vec![];
    for (index, width, height) in textures {
        let texture = object(e, 1);
        e.mem.set_u32(texture, table1);
        e.mem.set_u32(texture + 0x40, *width);
        e.mem.set_u32(texture + 0x44, *height);
        e.mem.set_u32(this + 0x6c + 4 * index, texture);
        made.push(texture);
    }
    e.register(slot(1, 0x94), |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register(slot(1, 0x98), |e, a| e.mem.u32(a[0] + 0x44).into_ret());
    e.register(slot(1, 4), |_, _| Ret::default());
    let renderer = e.mem.alloc(0x210);
    let table2 = vtable(e, 2);
    e.mem.set_u32(renderer, table2);
    e.mem.set_u32(renderer + 0x200, mode);
    e.mem.set_u8(renderer + 0x208, 1);
    e.set_global(RENDERER_OBJECT_011F4748, renderer);
    let output = e.mem.alloc(0x10);
    let table4 = vtable(e, 4);
    e.mem.set_u32(output, table4);
    e.register_double(slot(2, 0xc8), move |_, _| output.into_ret());
    e.register(slot(4, 0x8c), |_, _| 800u32.into_ret());
    e.register(slot(4, 0x90), |_, _| 600u32.into_ret());
    noop(
        e,
        &[
            slot(2, 0x190),
            slot(3, 0x50),
            SET_RECTANGLE,
            UPDATE_BOUND,
            SCREEN_ELEMENTS_DRAW,
        ],
    );
    (this, screen, made)
}

const MEMSET: u32 = 0x00ec_61c0;

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

fn n070_rig(e: &mut Engine) {
    e.map(0x0120_2000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    for offset in (0..0x100u32).step_by(4) {
        e.register(n070_SLOTS + offset, |_, _| Ret::default());
    }
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}

fn n070_object(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for offset in (0..0x100u32).step_by(4) {
        e.mem.set_u32(vtable + offset, n070_SLOTS + offset);
    }
    let n070_object = e.mem.alloc(size);
    e.mem.set_u32(n070_object, vtable);
    n070_object
}

fn loader_rig(e: &mut Engine) {
    n070_rig(e);
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(MAKE_PATH, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        Ret::default()
    });
    e.register(FORMAT_00406D00, |e, a| {
        assert_eq!(a[1], 0x104);
        e.mem.set_u32(a[0], a[2]);
        Ret::default()
    });
    fn compile(e: &mut Engine, a: &[u32], pixel: bool) -> Ret {
        let shader = n070_object(e, 0);
        let file = e.mem.u32(a[1]);
        e.mem.set_u32(shader + 8, file);
        let output = e.mem.u32(a[4]);
        e.mem.set_u32(shader + 0xc, output);
        e.mem.set_u32(shader + 0x10, a[3]);
        e.mem.set_u32(shader + 0x14, u32::from(pixel));
        for index in 0..8 {
            let word = e.mem.u32(a[2] + 4 * index);
            e.mem.set_u32(shader + 0x18 + 4 * index, word);
        }
        shader.into_ret()
    }
    e.register(COMPILE_VERTEX_SHADER, |e, a| compile(e, a, false));
    e.register(COMPILE_PIXEL_SHADER, |e, a| compile(e, a, true));
}

const PIXEL_PROFILE_00B4F380: u32 = 0x00b4_f380;

const TEXTURE_INDEX_01202338: u32 = 0x0120_2338;

const RTTI_011F444C: u32 = 0x011f_444c;

const RTTI_011F4AC4: u32 = 0x011f_4ac4;

const n070_SLOTS: u32 = 0x0f10_0000;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bd_1ab0, debug_passes::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[VECTOR_DESTRUCT, BS_SHADER_DESTRUCT]);
            let this = e.mem.alloc(0xc0);
            let held = [object(e, 1), object(e, 1)];
            e.mem.set_u32(this + 0xac, held[0]);
            e.mem.set_u32(this + 0x6c + 4 * 15, held[1]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn select_target() {
    Diff::new(entry!(0x00bd_1cf0, debug_passes::select_target(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _screen, _textures) = draw_rig(e, &[(0, 64, 64), (5, 128, 64)], 1);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_1cf0, debug_passes::select_target(Ptr, Ptr)))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (this, _, _) = draw_rig(e, &[(3, 31, 47), (15, 0x8000_0081, 719)], 3);
            let target = e.mem.alloc(0x40);
            if c.word(0) == 0 {
                return args![this, target].to_vec();
            }
            let maps = e.mem.alloc(0x10);
            let table5 = vtable(e, 5);
            e.mem.set_u32(maps, table5);
            e.mem.set_u32(target + 0x30, maps);
            e.register(slot(5, 0x94), |_, _| 1001u32.into_ret());
            e.register(slot(5, 0x98), |_, _| 0x8000_0181u32.into_ret());
            args![this, target].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn initialize() {
    Diff::new(entry!(0x00bd_24c0, debug_passes::initialize(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            const MAP_SLOTS: u32 = 0x0e30_0000;
            const MAP_VTABLE: u32 = 0x0e31_0000;
            rig(e);
            map_globals(e);
            e.set_global(RECT_LEFT_01012054, -1.0f32);
            e.set_global(RECT_WIDTH_010162C0, 2.0f32);
            e.set_global(RECT_HEIGHT_0104A494, -2.0f32);
            e.register(CALL_00BE0870, |_, _| 1u32.into_ret());
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(SCREEN_ELEMENTS_DATA_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(SCREEN_ELEMENTS_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0xb8, a[1]);
                a[0].into_ret()
            });
            noop(
                e,
                &[
                    SCREEN_ELEMENTS_DATA_INSERT,
                    SET_RECTANGLE,
                    SCREEN_ELEMENTS_DATA_SET_TEXTURES,
                    UPDATE_BOUND,
                    UPDATE_PROPERTIES,
                    UPDATE_00A59C60,
                    MAP_SLOTS + 8,
                ],
            );
            let targets: Vec<u32> = (0..0x20u32).map(|i| MAP_SLOTS + 4 * i).collect();
            e.put_vtable(MAP_VTABLE, &targets);
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            let this = e.mem.alloc(0xc0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_24c0, debug_passes::initialize(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            map_globals(e);
            e.register(CALL_00BE0870, |_, _| Ret::default());
            e.register_double(NI_ALLOCATE_00AA13E0, |e, a| {
                if a[0] == 0x70 {
                    Ret::default()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            e.register(SCREEN_ELEMENTS_CONSTRUCT, |e, a| {
                assert_eq!(a[1], 0);
                let data = e.mem.alloc(0x10);
                e.mem.set_u32(a[0] + 0xb8, data);
                a[0].into_ret()
            });
            noop(
                e,
                &[
                    SCREEN_ELEMENTS_DATA_INSERT,
                    SET_RECTANGLE,
                    SCREEN_ELEMENTS_DATA_SET_TEXTURES,
                    UPDATE_BOUND,
                    UPDATE_PROPERTIES,
                    UPDATE_00A59C60,
                ],
            );
            let this = e.mem.alloc(0xc0);
            let map = object(e, 1);
            e.mem.set_u32(this + 0x30, map);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reload() {
    Diff::new(entry!(0x00bd_1940, debug_passes::reload(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            e.register(PIXEL_PROFILE_00B4F380, |_, _| 0x0f20_0000u32.into_ret());
            let this = e.mem.alloc(0xd0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn bind_texture() {
    Diff::new(entry!(0x00bd_1c50, debug_passes::bind_texture(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32)).with(check).setup(|e,_|{n070_rig(e,);
let this = n070_object(e, 0xc0);
let stage = e.mem.alloc(0x10);
let stages = e.mem.alloc(4);
e.mem.set_u32(stages, stage);
let pass = e.mem.alloc(0x48);
e.mem.set_u32(pass + 0x24, stages);
e.mem.set_u32(this + 0x5c, pass);
e.mem.set_u32(this + 0xbc, 2);
e.mem.set_u32(this + 0x6c + 8, 0x7878);
let old = n070_object(e, 8);
e.mem.set_u32(old + 4, 1);
e.mem.set_u32(pass + 0x44, old);
let new = n070_object(e, 8);
e.set_global(TEXTURE_INDEX_01202338, 1u32);
e.mem.set_u32(this + 0xb8, new);
args![this, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32].to_vec()}).run().assert_same();
}
#[test]
fn set_texture() {
    Diff::new(entry!(0x00bd_22c0, debug_passes::set_texture(Ptr, Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[RTTI_011F444C, RTTI_011F4AC4, 0])])
        .setup(|e, c| {
            n070_rig(e);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x6c, 1);
            if c.word(0) == 0 {
                return args![this, 0u32].to_vec();
            }
            let base_rtti = e.mem.alloc(8);
            e.mem.set_u32(base_rtti + 4, c.word(0));
            e.map(0x011f_4000, 0x1000);
            e.set_global(0x011f_4f00, base_rtti);
            e.register(n070_SLOTS + 8, |e, _| e.mem.u32(0x011f_4f00).into_ret());
            let texture = n070_object(e, 8);
            args![this, texture].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_22c0, debug_passes::set_texture(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x6c, 1);
            let base_rtti = e.mem.alloc(8);
            e.map(0x011f_4000, 0x1000);
            e.set_global(0x011f_4f00, base_rtti);
            e.register(n070_SLOTS + 8, |e, _| e.mem.u32(0x011f_4f00).into_ret());
            let _texture = n070_object(e, 8);
            e.mem.set_u32(base_rtti + 4, 0);
            let other = n070_object(e, 8);
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_22c0, debug_passes::set_texture(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x6c, 1);
            let base_rtti = e.mem.alloc(8);
            e.map(0x011f_4000, 0x1000);
            e.set_global(0x011f_4f00, base_rtti);
            e.register(n070_SLOTS + 8, |e, _| e.mem.u32(0x011f_4f00).into_ret());
            let _texture = n070_object(e, 8);
            let other = n070_object(e, 8);
            e.mem.set_u32(base_rtti + 4, RTTI_011F444C);
            for index in 0..16u32 {
                e.mem.set_u32(this + 0x6c + 4 * index, 9);
            }
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bd_1950,debug_passes::construct(Ptr)->Ptr))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0xc0);
            e.mem.write(this, &[0xcc; 0xc0]);
            vec![this]
        })
        .run()
        .assert_same();
}
#[test]
fn load() {
    Diff::new(entry!(0x00bd_16f0, debug_passes::load(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            e.register(0x00b4_f380, |_, _| 0x0ed0_0000u32.into_ret());
            vec![e.mem.alloc(0xc0)]
        })
        .run()
        .assert_same();
}
#[test]
fn load_passes() {
    Diff::new(entry!(0x00bd_20e0,debug_passes::load_passes(Ptr)->bool))
        .with(check)
        .setup(|e, _| {
            super::beam::pass_rig(e);
            let this = e.mem.alloc(0xc0);
            for offset in [0xb0, 0xb4] {
                let program = object(e, 1);
                e.mem.set_u32(this + offset, program);
            }
            vec![this]
        })
        .run()
        .assert_same();
}
#[test]
fn create() {
    Diff::new(entry!(0x00bd_23f0,debug_passes::create()->Ptr))
        .with(check)
        .setup(|e, _| {
            super::beam::creator(e, 0x00bd_1950, &[0x00bd_16f0, 0x00bd_20e0]);
            vec![]
        })
        .run()
        .assert_same();
}
