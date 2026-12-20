use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{bolt, SHADER};

const CEIL: u32 = 0x00ec_9e10;
const COLOR_011A9BE0: u32 = 0x011a_9be0;
const QUARTER_010290B0: u32 = 0x0102_90b0;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

const NEW_PASS_00E804D0: u32 = 0x00e8_04d0;

const CREATE_NEW_STAGE: u32 = 0x00e7_edf0;

const SETUP_DEFAULT_STAGE: u32 = 0x00be_0cf0;

const SET_FILTER_MODE: u32 = 0x00e7_def0;

const PASS_SET_STAGE: u32 = 0x00e8_02b0;

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

const SET_RENDER_STATE_00E7F430: u32 = 0x00e7_f430;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

pub(super) fn rig(e: &mut Engine) {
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

pub(super) fn loader_rig(e: &mut Engine) {
    rig(e);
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
        let shader = object(e, 0);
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

fn pass_rig(e: &mut Engine) {
    loader_rig(e);
    e.register(NEW_PASS_00E804D0, |e, a| {
        let pass = e.mem.alloc(0x70);
        e.mem.set_u32(pass + 0x64, 1);
        e.mem.set_u32(a[0], pass);
        Ret::default()
    });
    e.register(CREATE_NEW_STAGE, |e, a| {
        let stage = e.mem.alloc(0x70);
        e.mem.set_u32(stage + 0x60, 1);
        e.mem.set_u32(a[0], stage);
        Ret::default()
    });
    e.register(SETUP_DEFAULT_STAGE, |_, _| Ret::default());
    e.register(SET_FILTER_MODE, |_, _| Ret::default());
    e.register(PASS_SET_STAGE, |e, a| {
        let stages = e.mem.u32(a[0] + 0x14) + 1;
        e.mem.set_u32(a[0] + 0x14, stages);
        let held = e.mem.u32(a[2] + 0x60) + 1;
        e.mem.set_u32(a[2] + 0x60, held);
        Ret::default()
    });
    e.register(NEW_RENDER_STATES_00E7F5D0, |e, _| {
        e.mem.alloc(0x10).into_ret()
    });
    e.register(SET_RENDER_STATE_00E7F430, |_, _| Ret::default());
}

const SEGMENT_COUNT_01201F50: u32 = 0x0120_1f50;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const SHARED_POINTER_01201F58: u32 = 0x0120_1f58;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

const NI_FREE_SIZED_00AA1460: u32 = 0x00aa_1460;

fn destructor_engine(e: &mut Engine) {
    rig(e);
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(BS_SHADER_DESTRUCT, |_, _| Ret::default());
    e.register(NI_FREE_SIZED_00AA1460, |_, _| Ret::default());
    e.map(0x0120_1000, 0x1000);
}

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const SEGMENTS_011AE61C: u32 = 0x011a_e61c;

const STARTED_01201F54: u32 = 0x0120_1f54;

const GET_PROPERTY_00A59D30: u32 = 0x00a5_9d30;

const TRI_SHAPE_DATA_00A7B630: u32 = 0x00a7_b630;

const ADDITIONAL_DATA_00BA63E0: u32 = 0x00ba_63e0;

const SET_DATA_BLOCK_COUNT_00A72CA0: u32 = 0x00a7_2ca0;

const SET_DATA_BLOCK_00A72BB0: u32 = 0x00a7_2bb0;

const SET_DATA_STREAM_00A726A0: u32 = 0x00a7_26a0;

const SET_ADDITIONAL_00A67260: u32 = 0x00a6_7260;

const TRI_SHAPE_00A74480: u32 = 0x00a7_4480;

const PROPERTY_CONSTRUCT_00BC1D40: u32 = 0x00bc_1d40;

const ATTACH_PROPERTY_00439410: u32 = 0x0043_9410;

const MINUS_ONE_01012054: u32 = 0x0101_2054;

const RADIUS_01018BFC: u32 = 0x0101_8bfc;

const CLONE_00A5D680: u32 = 0x00a5_d680;

const PREPARE_OBJECT_00B57E30: u32 = 0x00b5_7e30;

const SLOTS: u32 = 0x0ee0_0000;

fn n070_object(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x170);
    for offset in (0..0x170u32).step_by(4) {
        e.mem.set_u32(vtable + offset, SLOTS + offset);
    }
    let n070_object = e.mem.alloc(size);
    e.mem.set_u32(n070_object, vtable);
    n070_object
}

fn n070_rig(e: &mut Engine) {
    for page in [
        0x0120_1000u32,
        0x011f_9000,
        0x011a_e000,
        0x0101_2000,
        0x0101_8000,
        0x0109_9000,
    ] {
        e.map(page, 0x1000);
    }
    for offset in (0..0x170u32).step_by(4) {
        e.register(SLOTS + offset, |_, _| Ret::default());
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
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
}

fn geometry_rig(e: &mut Engine) {
    n070_rig(e);
    e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    for target in [
        TRI_SHAPE_DATA_00A7B630,
        ADDITIONAL_DATA_00BA63E0,
        PROPERTY_CONSTRUCT_00BC1D40,
    ] {
        e.register(target, |_, a| a[0].into_ret());
    }
    e.register(TRI_SHAPE_00A74480, |e, a| {
        let bound = e.mem.alloc(0x20);
        e.mem.set_u32(bound + 0x14, 0x1414);
        e.mem.set_u32(a[0] + 0xb8, bound);
        a[0].into_ret()
    });
    for target in [
        SET_DATA_BLOCK_COUNT_00A72CA0,
        SET_DATA_BLOCK_00A72BB0,
        SET_DATA_STREAM_00A726A0,
        SET_ADDITIONAL_00A67260,
        ATTACH_PROPERTY_00439410,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.set_global(MINUS_ONE_01012054, -1.0f32);
    e.set_global(RADIUS_01018BFC, 1000.0f32);
    e.set_global(SEGMENT_COUNT_01201F50, 1u32);
    e.set_global(SEGMENTS_011AE61C, 2u32);
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bc_0f80, bolt::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            destructor_engine(e);
            let shared = object(e, 2);
            e.set_global::<u32>(SHARED_POINTER_01201F58, shared);
            let this = e.mem.alloc(0x194);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            let vertex = object(e, 1);
            e.mem.set_u32(this + 0x70, 0x0e55_0000);
            e.mem.set_u32(this + 0x168, pass);
            e.mem.set_u32(this + 0x18c, vertex);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_pass() {
    Diff::new(entry!(0x00bc_1210, bolt::setup_pass(Ptr)))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let this = e.mem.alloc(0x194);
            e.call(NEW_PASS_00E804D0, &args![this + 0x168]);
            let pass = e.mem.u32(this + 0x168);
            let _count = e.mem.u32(pass + 0x64);
            let vertex = object(e, 1);
            let pixel = object(e, 1);
            e.mem.set_u32(this + 0x18c, vertex);
            e.mem.set_u32(this + 0x190, pixel);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_pass() {
    Diff::new(entry!(0x00bc_1570, bolt::load_pass(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let this = e.mem.alloc(0x194);
            let vertex = object(e, 1);
            let pixel = object(e, 1);
            e.mem.set_u32(this + 0x18c, vertex);
            e.mem.set_u32(this + 0x190, pixel);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_1570, bolt::load_pass(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let this = e.mem.alloc(0x194);
            let vertex = object(e, 1);
            let pixel = object(e, 1);
            e.mem.set_u32(this + 0x18c, vertex);
            e.mem.set_u32(this + 0x190, pixel);
            e.call(NEW_PASS_00E804D0, &args![this + 0x168]);
            let pass = e.mem.u32(this + 0x168);
            e.mem.set_u32(pass + 0x18, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00bc_1950, bolt::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            super::tile_maps::map_rig(e);
            for page in [0x0120_1000u32, 0x011f_9000] {
                e.map(page, 0x1000);
            }
            e.set_global::<i32>(SHADER_MODEL_011F91C0, 3);
            let this = e.mem.alloc(0x194);
            e.mem.set_u32(this + 0x18, 0x0e50_0000);
            e.mem.set_u32(this + 0x70, 0x0e56_0000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_1950, bolt::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            super::tile_maps::map_rig(e);
            for page in [0x0120_1000u32, 0x011f_9000] {
                e.map(page, 0x1000);
            }
            e.set_global::<i32>(SHADER_MODEL_011F91C0, 3);
            let this = e.mem.alloc(0x194);
            e.mem.set_u32(this + 0x18, 0x0e50_0000);
            e.mem.set_u32(this + 0x70, 0x0e56_0000);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_1950, bolt::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            super::tile_maps::map_rig(e);
            for page in [0x0120_1000u32, 0x011f_9000] {
                e.map(page, 0x1000);
            }
            e.set_global::<i32>(SHADER_MODEL_011F91C0, 3);
            let this = e.mem.alloc(0x194);
            e.mem.set_u32(this + 0x18, 0x0e50_0000);
            e.mem.set_u32(this + 0x70, 0x0e56_0000);

            e.set_global::<u32>(SEGMENT_COUNT_01201F50, 0);
            e.set_global::<i32>(SHADER_MODEL_011F91C0, 1);
            let this = e.mem.alloc(0x194);
            let held = object(e, 1);
            e.mem.set_u32(this + 0x30, held);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn segment_indices() {
    Diff::new(entry!(0x00bc_0b70, bolt::segment_indices() -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.set_global(SEGMENT_COUNT_01201F50, 1u32);
            e.set_global(SEGMENTS_011AE61C, 4u32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_0b70, bolt::segment_indices() -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.set_global(SEGMENT_COUNT_01201F50, 1u32);
            e.set_global(SEGMENTS_011AE61C, 4u32);

            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_0b70, bolt::segment_indices() -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);

            e.set_global(SEGMENT_COUNT_01201F50, 0u32);
            e.set_global(SHADER_MODEL_011F91C0, 2u32);
            e.set_global(SEGMENTS_011AE61C, 1u32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn stop() {
    Diff::new(entry!(0x00bc_1470, bolt::stop(u32, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let wanted = e.mem.alloc(0x20);
            e.mem.set_u32(wanted + 0x1c, 0xf);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other + 0x1c, 0x11);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first + 4, other);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second + 4, wanted);
            let children = e.mem.alloc(8);
            e.mem.set_u32(children, first);
            e.mem.set_u32(children + 4, second);
            e.register(GET_PROPERTY_00A59D30, |e, a| e.mem.u32(a[0] + 4).into_ret());
            let node = n070_object(e, 0xac);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa8, 2);
            let shared = n070_object(e, 8);
            e.mem.set_u32(shared + 4, 1);
            e.set_global(SHARED_POINTER_01201F58, shared);
            e.set_global(STARTED_01201F54, 1u32);
            args![node, wanted].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_1470, bolt::stop(u32, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let wanted = e.mem.alloc(0x20);
            e.mem.set_u32(wanted + 0x1c, 0xf);
            let other = e.mem.alloc(0x20);
            e.mem.set_u32(other + 0x1c, 0x11);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first + 4, other);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second + 4, wanted);
            let children = e.mem.alloc(8);
            e.mem.set_u32(children, first);
            e.mem.set_u32(children + 4, second);
            e.register(GET_PROPERTY_00A59D30, |e, a| e.mem.u32(a[0] + 4).into_ret());
            let node = n070_object(e, 0xac);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa8, 2);
            let shared = n070_object(e, 8);
            e.mem.set_u32(shared + 4, 1);
            e.set_global(SHARED_POINTER_01201F58, shared);
            e.set_global(STARTED_01201F54, 4u32);
            args![node, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn geometry() {
    Diff::new(entry!(0x00bc_15a0, bolt::geometry() -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_15a0, bolt::geometry() -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            let existing = e.mem.alloc(0xc0);
            e.set_global(SHARED_POINTER_01201F58, existing);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn start() {
    Diff::new(entry!(0x00bc_18d0, bolt::start(u32) -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            let clone = e.mem.alloc(0xc0);
            e.set_global(0x0120_1f00, clone);
            e.register(CLONE_00A5D680, |e, _| e.mem.u32(0x0120_1f00).into_ret());
            e.register(PREPARE_OBJECT_00B57E30, |_, _| Ret::default());
            let property = n070_object(e, 0x20);
            e.mem.set_u32(property + 0x1c, 0xf);
            e.set_global(0x0120_1f04, property);
            e.register(GET_PROPERTY_00A59D30, |e, _| {
                e.mem.u32(0x0120_1f04).into_ret()
            });
            let node = n070_object(e, 0xac);
            args![node].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_18d0, bolt::start(u32) -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            let clone = e.mem.alloc(0xc0);
            e.set_global(0x0120_1f00, clone);
            e.register(CLONE_00A5D680, |e, _| e.mem.u32(0x0120_1f00).into_ret());
            e.register(PREPARE_OBJECT_00B57E30, |_, _| Ret::default());
            let property = n070_object(e, 0x20);
            e.set_global(0x0120_1f04, property);
            e.register(GET_PROPERTY_00A59D30, |e, _| {
                e.mem.u32(0x0120_1f04).into_ret()
            });
            let node = n070_object(e, 0xac);
            e.mem.set_u32(property + 0x1c, 0x11);
            args![node].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_18d0, bolt::start(u32) -> u32))
        .with(check)
        .setup(|e, _| {
            geometry_rig(e);
            let clone = e.mem.alloc(0xc0);
            e.set_global(0x0120_1f00, clone);
            e.register(CLONE_00A5D680, |e, _| e.mem.u32(0x0120_1f00).into_ret());
            e.register(PREPARE_OBJECT_00B57E30, |_, _| Ret::default());
            let property = n070_object(e, 0x20);
            e.set_global(0x0120_1f04, property);
            e.register(GET_PROPERTY_00A59D30, |e, _| {
                e.mem.u32(0x0120_1f04).into_ret()
            });
            let _node = n070_object(e, 0xac);
            e.mem.set_u32(property + 0x1c, 0x11);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    for (count, model) in [(0u32, 1i32), (0, 3), (3, 2), (0x8000_0001, 3)] {
        Diff::new(entry!(0x00bc_0c90,bolt::construct(Ptr,Ptr)->Ptr))
            .with(check)
            .setup(move |e, _| {
                rig(e);
                e.register(MEMSET, |_, a| a[0].into_ret());
                e.register(MEMORY_ALLOCATE, |e, a| {
                    e.mem.alloc(a[1].min(0x1000)).into_ret()
                });
                e.register(CEIL, |_, a| {
                    let x = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                    x.ceil().into_ret()
                });
                for page in [
                    0x011a_9000u32,
                    0x0120_1000,
                    0x011f_9000,
                    0x0109_9000,
                    0x0102_9000,
                ] {
                    e.map(page, 0x1000);
                }
                e.set_global::<f32>(TWO_TO_32_01099378, 4_294_967_296.0);
                e.set_global::<f64>(QUARTER_010290B0, 0.25);
                for index in 0..4u32 {
                    e.set_global::<u32>(COLOR_011A9BE0 + 4 * index, 0x50 + index);
                }
                e.set_global::<u32>(SEGMENT_COUNT_01201F50, count);
                e.set_global::<i32>(SHADER_MODEL_011F91C0, model);
                let this = e.mem.alloc(0x194);
                e.mem.write(this, &[0xcc; 0x194]);
                e.mem.set_u32(this + 0x28, 0);
                let declaration = object(e, 0);
                args![this, declaration].to_vec()
            })
            .run()
            .assert_same();
    }
}
#[test]
fn create() {
    Diff::new(entry!(0x00bc_10e0,bolt::create()->Ptr))
        .with(check)
        .setup(|e, _| {
            super::beam::creator(e, 0x00bc_0c90, &[]);
            vec![]
        })
        .run()
        .assert_same();
}
