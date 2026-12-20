const TLS_ALLOCATION_CONTEXT: u32 = 0x2b4;

const SECOND_MAP: u32 = 0x011f_9f1c;

const SECOND_MAP_GUARD: u32 = 0x011f_9f30;

const ALLOCATE_ITEM: u32 = 0x0043_a010;

const BACKGROUND_LOADING: u32 = 0x011a_d86c;

const LOADER_OWNER: u32 = 0x0120_2d98;

const ENTRY_RELEASE: u32 = 0x00b6_6f20;

const POINTER_RELEASE: u32 = 0x0045_cec0;

const POINTER_SET: u32 = 0x0066_b0d0;

const LOADER_CONSTRUCT: u32 = 0x00b6_0640;

const LOADER_ASSIGN: u32 = 0x00b6_0280;

const ARCHIVE_PATH: u32 = 0x00af_4250;

const STREAM_CONSTRUCT: u32 = 0x0043_cfd0;

const STREAM_LOAD: u32 = 0x00c3_a8a0;

const STREAM_DESTRUCT: u32 = 0x0043_d090;

const DYNAMIC_CAST: u32 = 0x0065_3290;

const BILLBOARD_NODE_RTTI: u32 = 0x011f_4aa0;

const TRI_LIST: u32 = 0x00a7_b850;

const STRIP_LISTS: u32 = 0x00a7_5f10;

const VECTOR_CONSTRUCT: u32 = 0x0040_1050;

const SHAPE_DATA_CONSTRUCT: u32 = 0x00a8_16a0;

const STRIPS_DATA_CONSTRUCT: u32 = 0x00a9_2340;

const GET_PROPERTY: u32 = 0x00a5_9d30;

const PROPERTY_CONSTRUCT: u32 = 0x00a5_c200;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{pass_storage, SHADER};

use std::cell::RefCell;
use std::rc::Rc;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const NI_NEW: u32 = 0x00aa_13e0;

const NI_DELETE: u32 = 0x00aa_1460;

const NI_ALLOC: u32 = 0x00aa_1070;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const ATEXIT: u32 = 0x00ec_658f;

const MAP_LOOKUP: u32 = 0x00a5_3c30;

const LOCK_ENTER: u32 = 0x0040_fbf0;

const INSTANCING_LEVEL: u32 = 0x011f_91c0;

const ENTRY_LOOKUP: u32 = 0x00e9_2760;

const POINTER_ASSIGN: u32 = 0x00a5_f860;

const MEMCPY: u32 = 0x00ec_44d0;

const MAP_SET_AT: u32 = 0x00b5_7ea0;

const ELEMENT_CONSTRUCTOR: u32 = 0x00bd_8ae0;

const ELEMENT_REGISTER: u32 = 0x00bd_86a0;

const ELEMENT_ADD_POINT: u32 = 0x00bd_8550;

const ELEMENT_FINISH: u32 = 0x00bd_8750;

const LIST_ADD_TAIL: u32 = 0x00b5_8570;

const POINT_SEED: u32 = 0x0057_ddb0;

const SRAND: u32 = 0x00ec_ada6;

const RAND: u32 = 0x00ec_adb8;

const FTOL: u32 = 0x00ec_62c0;

const RAND_SPAN_010ADFA0: u32 = 0x010a_dfa0;

const HALF_01011588: u32 = 0x0101_1588;

const RAND_MAX_01029790: u32 = 0x0102_9790;

const HUNDRED_01017A40: u32 = 0x0101_7a40;

const ZERO_01012060: u32 = 0x0101_2060;

const SCALE_LIMIT_0106682C: u32 = 0x0106_682c;

fn rig(e: &mut Engine) {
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
    for allocate in [NI_NEW, NI_ALLOC] {
        e.register(allocate, |e, a| e.mem.alloc(a[0]).into_ret());
    }
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    for quiet in [NI_DELETE, MEMORY_DEALLOCATE, MEMSET, ATEXIT, LOCK_ENTER] {
        e.register(quiet, |_, _| Ret::default());
    }
    e.map(0x011f_4000, 0x1000);
    e.map(0x011f_9000, 0x1000);
    e.map(0x011c_5000, 0x1000);
}

fn serve_source(e: &mut Engine, source: u32) {
    e.map(0x011a_d000, 0x1000);
    e.set_global(INSTANCING_LEVEL, 1u32);
    e.mem.set_u32(source + 4, 2);
    e.mem.set_u8(source + 0x32, 0);
    e.register_double(ENTRY_LOOKUP, move |e, a| {
        e.mem.set_u32(a[2], source);
        let count = e.mem.u32(source + 4) + 1;
        e.mem.set_u32(source + 4, count);
        1u32.into_ret()
    });
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::havok::HAVOK)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
}
#[test]
fn allocate_group() {
    Diff::new(entry!(0x00b6_2bd0, pass_storage::allocate_group(u32, u32, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let source = e.mem.alloc(0x40);
            serve_source(e, source);
            e.register(MAP_LOOKUP, |_, _| 0u32.into_ret());
            for quiet in [
                POINTER_ASSIGN,
                MEMCPY,
                MAP_SET_AT,
                ELEMENT_REGISTER,
                LIST_ADD_TAIL,
            ] {
                e.register(quiet, |_, _| Ret::default());
            }
            e.register(ELEMENT_CONSTRUCTOR, |e, a| {
                e.mem.set_u16(a[0] + 0x10, 8);
                e.mem.set_u32(a[0] + 4, 0x4444);
                a[0].into_ret()
            });
            e.register(0x0040_b0dc, |_, _| Ret::default());
            e.put_vtable(0x0090_b000, &[0; 0xe0 / 4]);
            e.mem.set_u32(0x0090_b000 + 0xdc, 0x0040_b0dc);
            let owner = e.mem.alloc(8);
            e.mem.set_u32(owner, 0x0090_b000);
            let descriptor = e.mem.alloc(0x20);
            e.mem.set_u32(descriptor, 0x77);
            e.mem.set_u32(descriptor + 4, 0x99);
            let element = e.mem.alloc(4);
            args![descriptor, 1u32, 2u32, element, owner].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_2bd0, pass_storage::allocate_group(u32, u32, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let source = e.mem.alloc(0x40);
            serve_source(e, source);
            e.register(MAP_LOOKUP, |_, _| 0u32.into_ret());
            for quiet in [
                POINTER_ASSIGN,
                MEMCPY,
                MAP_SET_AT,
                ELEMENT_REGISTER,
                LIST_ADD_TAIL,
            ] {
                e.register(quiet, |_, _| Ret::default());
            }
            e.register(ELEMENT_CONSTRUCTOR, |e, a| {
                e.mem.set_u16(a[0] + 0x10, 8);
                e.mem.set_u32(a[0] + 4, 0x4444);
                a[0].into_ret()
            });
            e.register(0x0040_b0dc, |_, _| Ret::default());
            e.put_vtable(0x0090_b000, &[0; 0xe0 / 4]);
            e.mem.set_u32(0x0090_b000 + 0xdc, 0x0040_b0dc);
            let owner = e.mem.alloc(8);
            e.mem.set_u32(owner, 0x0090_b000);
            let descriptor = e.mem.alloc(0x20);
            e.mem.set_u32(descriptor, 0x77);
            e.mem.set_u32(descriptor + 4, 0x99);
            let element = e.mem.alloc(4);

            e.set_global(INSTANCING_LEVEL, 0u32);
            args![descriptor, 1u32, 2u32, element, owner].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn allocate_pass() {
    Diff::new(entry!(
        0x00b6_2de0,
        pass_storage::allocate_pass(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x010a_d000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        e.map(0x0102_9000, 0x1000);
        e.map(0x0101_7000, 0x1000);
        e.map(0x0101_2000, 0x1000);
        e.map(0x0106_6000, 0x1000);
        e.set_global(RAND_SPAN_010ADFA0, 65534.0f64);
        e.set_global(HALF_01011588, 0.5f64);
        e.set_global(RAND_MAX_01029790, 32767.0f64);
        e.set_global(HUNDRED_01017A40, 100.0f64);
        e.set_global(ZERO_01012060, 0.0f64);
        e.set_global(SCALE_LIMIT_0106682C, 0.99f32);
        let source = e.mem.alloc(0x40);
        serve_source(e, source);
        let record = e.mem.alloc(0x40);
        e.register_double(MAP_LOOKUP, move |e, a| {
            e.mem.set_u32(a[2], record);
            1u32.into_ret()
        });
        e.register(ELEMENT_CONSTRUCTOR, |e, a| {
            e.mem.set_u16(a[0] + 0x10, 2);
            a[0].into_ret()
        });
        e.register(ELEMENT_REGISTER, |_, _| Ret::default());
        e.register(LIST_ADD_TAIL, |_, _| Ret::default());
        e.register(0x0040_c0dc, |_, _| Ret::default());
        e.register(POINT_SEED, |_, _| 7u32.into_ret());
        e.register(SRAND, |_, _| Ret::default());
        e.register_double(RAND, |_, _| 32767u32.into_ret());
        e.register(FTOL, |_, a| {
            engine_core::x87::fistp_chop(f64::take(a, &mut 0)).into_ret()
        });
        e.register(ELEMENT_FINISH, |_, _| Ret::default());
        e.register(MAP_SET_AT, |_, _| Ret::default());
        let points_added = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
        let seen = points_added.clone();
        e.register_double(ELEMENT_ADD_POINT, move |e, a| {
            seen.borrow_mut()
                .push([e.mem.f32(a[1]), e.mem.f32(a[1] + 0xc)]);
            let used = e.mem.u16(a[0] + 0x12);
            e.mem.set_u16(a[0] + 0x12, used + 1);
            Ret::default()
        });
        e.register(0x0040_c0bc, |_, _| Ret::default());
        e.put_vtable(0x0090_c000, &[0; 0xe0 / 4]);
        e.mem.set_u32(0x0090_c000 + 0xbc, 0x0040_c0bc);
        e.mem.set_u32(0x0090_c000 + 0xdc, 0x0040_c0dc);
        let owner = e.mem.alloc(8);
        e.mem.set_u32(owner, 0x0090_c000);
        let descriptor = e.mem.alloc(0x20);
        e.mem.set_u32(descriptor, 0x77);
        e.mem.set_f32(descriptor + 0xc, 0.5);
        e.mem.set_f32(descriptor + 0x10, 0.0);
        let points = e.mem.alloc(3 * 0xc);
        for i in 0..3u32 {
            e.mem.set_f32(points + 0xc * i, i as f32);
        }
        let scales = e.mem.alloc(3 * 4);
        for (i, scale) in [0.5f32, 2.0, -1.0].iter().enumerate() {
            e.mem.set_f32(scales + 4 * i as u32, *scale);
        }
        args![0x31u32, 1u32, 2u32, owner, descriptor, points, scales, 3u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_2de0,
        pass_storage::allocate_pass(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x010a_d000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        e.map(0x0102_9000, 0x1000);
        e.map(0x0101_7000, 0x1000);
        e.map(0x0101_2000, 0x1000);
        e.map(0x0106_6000, 0x1000);
        e.set_global(RAND_SPAN_010ADFA0, 65534.0f64);
        e.set_global(HALF_01011588, 0.5f64);
        e.set_global(RAND_MAX_01029790, 32767.0f64);
        e.set_global(HUNDRED_01017A40, 100.0f64);
        e.set_global(ZERO_01012060, 0.0f64);
        e.set_global(SCALE_LIMIT_0106682C, 0.99f32);
        let source = e.mem.alloc(0x40);
        serve_source(e, source);
        let record = e.mem.alloc(0x40);
        e.register_double(MAP_LOOKUP, move |e, a| {
            e.mem.set_u32(a[2], record);
            1u32.into_ret()
        });
        e.register(ELEMENT_CONSTRUCTOR, |e, a| {
            e.mem.set_u16(a[0] + 0x10, 2);
            a[0].into_ret()
        });
        e.register(ELEMENT_REGISTER, |_, _| Ret::default());
        e.register(LIST_ADD_TAIL, |_, _| Ret::default());
        e.register(0x0040_c0dc, |_, _| Ret::default());
        e.register(POINT_SEED, |_, _| 7u32.into_ret());
        e.register(SRAND, |_, _| Ret::default());
        e.register_double(RAND, |_, _| 32767u32.into_ret());
        e.register(FTOL, |_, a| {
            engine_core::x87::fistp_chop(f64::take(a, &mut 0)).into_ret()
        });
        e.register(ELEMENT_FINISH, |_, _| Ret::default());
        e.register(MAP_SET_AT, |_, _| Ret::default());
        let points_added = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
        let seen = points_added.clone();
        e.register_double(ELEMENT_ADD_POINT, move |e, a| {
            seen.borrow_mut()
                .push([e.mem.f32(a[1]), e.mem.f32(a[1] + 0xc)]);
            let used = e.mem.u16(a[0] + 0x12);
            e.mem.set_u16(a[0] + 0x12, used + 1);
            Ret::default()
        });
        e.register(0x0040_c0bc, |_, _| Ret::default());
        e.put_vtable(0x0090_c000, &[0; 0xe0 / 4]);
        e.mem.set_u32(0x0090_c000 + 0xbc, 0x0040_c0bc);
        e.mem.set_u32(0x0090_c000 + 0xdc, 0x0040_c0dc);
        let owner = e.mem.alloc(8);
        e.mem.set_u32(owner, 0x0090_c000);
        let descriptor = e.mem.alloc(0x20);
        e.mem.set_u32(descriptor, 0x77);
        e.mem.set_f32(descriptor + 0xc, 0.5);
        e.mem.set_f32(descriptor + 0x10, 0.0);
        let points = e.mem.alloc(3 * 0xc);
        for i in 0..3u32 {
            e.mem.set_f32(points + 0xc * i, i as f32);
        }
        let scales = e.mem.alloc(3 * 4);
        for (i, scale) in [0.5f32, 2.0, -1.0].iter().enumerate() {
            e.mem.set_f32(scales + 4 * i as u32, *scale);
        }

        points_added.borrow_mut().clear();
        e.mem.set_f32(scales + 8, f32::NAN);
        args![0x31u32, 1u32, 2u32, owner, descriptor, points, scales, 3u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_2de0,
        pass_storage::allocate_pass(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x010a_d000, 0x1000);
        e.map(0x0101_1000, 0x1000);
        e.map(0x0102_9000, 0x1000);
        e.map(0x0101_7000, 0x1000);
        e.map(0x0101_2000, 0x1000);
        e.map(0x0106_6000, 0x1000);
        e.set_global(RAND_SPAN_010ADFA0, 65534.0f64);
        e.set_global(HALF_01011588, 0.5f64);
        e.set_global(RAND_MAX_01029790, 32767.0f64);
        e.set_global(HUNDRED_01017A40, 100.0f64);
        e.set_global(ZERO_01012060, 0.0f64);
        e.set_global(SCALE_LIMIT_0106682C, 0.99f32);
        let source = e.mem.alloc(0x40);
        serve_source(e, source);
        let record = e.mem.alloc(0x40);
        e.register_double(MAP_LOOKUP, move |e, a| {
            e.mem.set_u32(a[2], record);
            1u32.into_ret()
        });
        e.register(ELEMENT_CONSTRUCTOR, |e, a| {
            e.mem.set_u16(a[0] + 0x10, 2);
            a[0].into_ret()
        });
        e.register(ELEMENT_REGISTER, |_, _| Ret::default());
        e.register(LIST_ADD_TAIL, |_, _| Ret::default());
        e.register(0x0040_c0dc, |_, _| Ret::default());
        e.register(POINT_SEED, |_, _| 7u32.into_ret());
        e.register(SRAND, |_, _| Ret::default());
        e.register_double(RAND, |_, _| 32767u32.into_ret());
        e.register(FTOL, |_, a| {
            engine_core::x87::fistp_chop(f64::take(a, &mut 0)).into_ret()
        });
        e.register(ELEMENT_FINISH, |_, _| Ret::default());
        e.register(MAP_SET_AT, |_, _| Ret::default());
        let points_added = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
        let seen = points_added.clone();
        e.register_double(ELEMENT_ADD_POINT, move |e, a| {
            seen.borrow_mut()
                .push([e.mem.f32(a[1]), e.mem.f32(a[1] + 0xc)]);
            let used = e.mem.u16(a[0] + 0x12);
            e.mem.set_u16(a[0] + 0x12, used + 1);
            Ret::default()
        });
        e.register(0x0040_c0bc, |_, _| Ret::default());
        e.put_vtable(0x0090_c000, &[0; 0xe0 / 4]);
        e.mem.set_u32(0x0090_c000 + 0xbc, 0x0040_c0bc);
        e.mem.set_u32(0x0090_c000 + 0xdc, 0x0040_c0dc);
        let owner = e.mem.alloc(8);
        e.mem.set_u32(owner, 0x0090_c000);
        let descriptor = e.mem.alloc(0x20);
        e.mem.set_u32(descriptor, 0x77);
        e.mem.set_f32(descriptor + 0xc, 0.5);
        e.mem.set_f32(descriptor + 0x10, 0.0);
        let points = e.mem.alloc(3 * 0xc);
        for i in 0..3u32 {
            e.mem.set_f32(points + 0xc * i, i as f32);
        }
        let scales = e.mem.alloc(3 * 4);
        for (i, scale) in [0.5f32, 2.0, -1.0].iter().enumerate() {
            e.mem.set_f32(scales + 4 * i as u32, *scale);
        }

        points_added.borrow_mut().clear();
        e.mem.set_f32(scales + 8, f32::NAN);
        e.set_global(INSTANCING_LEVEL, 0u32);
        args![0x31u32, 1u32, 2u32, owner, descriptor, points, scales, 3u32].to_vec()
    })
    .run()
    .assert_same();
}

struct Model {
    descriptor: u32,
    entry: u32,
    geometry: u32,
    data: u32,
    root: u32,
}
fn model(e: &mut Engine, vertices: u16, strips: bool) -> Model {
    e.map(0x011a_d000, 0x1000);
    e.map(0x0120_2000, 0x1000);
    e.set_global(INSTANCING_LEVEL, 1u32);
    let descriptor = e.mem.alloc(0x20);
    e.mem.set_u32(descriptor, 0x77);
    let entry = e.mem.alloc(0x38);
    e.mem.set_u32(entry, 0x0090_9000);
    e.mem.set_u32(entry + 4, 2);
    e.mem.set_u8(entry + 0x32, 1);
    e.put_vtable(0x0090_9000, &[0x0040_9000, 0x0040_9004]);
    e.register(0x0040_9000, |_, _| Ret::default());
    e.register(0x0040_9004, |_, _| Ret::default());
    e.register_double(ENTRY_LOOKUP, move |e, a| {
        e.mem.set_u32(a[2], entry);
        let count = e.mem.u32(entry + 4) + 1;
        e.mem.set_u32(entry + 4, count);
        1u32.into_ret()
    });

    let root = e.mem.alloc(0xb0);
    let child = e.mem.alloc(8);
    let geometry = e.mem.alloc(0xc0);
    let data = e.mem.alloc(0x50);
    let children = e.mem.alloc(4);
    e.mem.set_u32(children, child);
    e.mem.set_u32(root + 0xa0, children);
    e.mem.set_u16(root + 0xa6, 1);
    e.put_vtable(
        0x0090_a000,
        &[0x0040_a000, 0x0040_a004, 0x0040_a008, 0x0040_a00c],
    );
    e.put_vtable(
        0x0090_a100,
        &[0, 0, 0, 0, 0, 0, 0x0040_a018, 0, 0x0040_a020],
    );
    e.mem.set_u32(root, 0x0090_a000);
    e.mem.set_u32(child, 0x0090_a100);
    e.mem.set_u32(geometry, 0x0090_a100);
    e.register(0x0040_a000, |_, _| Ret::default());
    e.register(0x0040_a004, |_, _| Ret::default());
    e.register(0x0040_a008, |_, _| BILLBOARD_NODE_RTTI.into_ret());
    e.register_double(0x0040_a00c, move |_, _| root.into_ret());
    e.register_double(0x0040_a018, move |_, _| geometry.into_ret());
    e.register_double(0x0040_a020, move |_, _| u32::from(strips).into_ret());
    e.mem.set_u32(geometry + 0xb8, data);
    e.mem.set_u16(data + 8, vertices);
    e.mem.set_f32(data + 0x1c, 4.5);
    for (offset, words) in [(0x20u32, 3u32), (0x24, 3), (0x28, 4), (0x2c, 2)] {
        let block = e.mem.alloc(4 * words * u32::from(vertices));
        for i in 0..words * u32::from(vertices) {
            e.mem.set_u32(block + 4 * i, offset << 8 | i);
        }
        e.mem.set_u32(data + offset, block);
    }
    for quiet in [
        ARCHIVE_PATH,
        STREAM_CONSTRUCT,
        STREAM_DESTRUCT,
        POINTER_RELEASE,
        ENTRY_RELEASE,
        VECTOR_CONSTRUCT,
        PROPERTY_CONSTRUCT,
        GET_PROPERTY,
    ] {
        e.register(quiet, |_, _| Ret::default());
    }
    e.register_double(STREAM_LOAD, move |e, a| {
        let objects = e.mem.alloc(4);
        e.mem.set_u32(objects, root);
        e.mem.set_u32(a[0] + 0x220, objects);
        e.mem.set_u32(a[0] + 0x228, 1);
        Ret::default()
    });
    e.register(POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register(SHAPE_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(STRIPS_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    Model {
        descriptor,
        entry,
        geometry,
        data,
        root,
    }
}

#[test]
fn find() {
    Diff::new(entry!(0x00b6_1980,pass_storage::find(u32)->u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x011a_d000, 0x1000);
            let descriptor = e.mem.alloc(4);
            e.mem.set_u32(descriptor, 0x77);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 5);
            vec![descriptor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1980,pass_storage::find(u32)->u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x011a_d000, 0x1000);
            let descriptor = e.mem.alloc(4);
            e.mem.set_u32(descriptor, 0x77);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 5);

            e.set_global(INSTANCING_LEVEL, 1u32);
            e.mem.set_u32(descriptor, 0);
            vec![descriptor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1980,pass_storage::find(u32)->u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x011a_d000, 0x1000);
            let descriptor = e.mem.alloc(4);
            e.mem.set_u32(descriptor, 0x77);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, 5);

            e.set_global(INSTANCING_LEVEL, 1u32);
            e.mem.set_u32(descriptor, 0);

            let source = e.mem.alloc(0x38);
            serve_source(e, source);
            e.mem.set_u32(descriptor, 0x77);
            vec![descriptor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1980,pass_storage::find(u32)->u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x011a_d000, 0x1000);
            e.map(0x0120_2000, 0x1000);
            e.set_global(INSTANCING_LEVEL, 1u32);
            e.set_global(BACKGROUND_LOADING, 1u8);
            e.mem.set_u32(SECOND_MAP_GUARD, 1);
            e.register(ENTRY_LOOKUP, |_, _| Ret::default());
            e.register(POINTER_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(ENTRY_RELEASE, |_, _| Ret::default());

            e.put_vtable(0x0090_d000, &[0, 0x0040_d004, 0x0040_d008, 0x0040_d00c]);
            e.mem.set_u32(SECOND_MAP, 0x0090_d000);
            e.mem.set_u32(SECOND_MAP + 4, 1);
            let buckets = e.mem.alloc(4);
            e.mem.set_u32(SECOND_MAP + 8, buckets);
            e.register(0x0040_d004, |_, _| Ret::default());
            e.register(0x0040_d008, |_, _| Ret::default());
            e.register(0x0040_d00c, |_, _| Ret::default());
            e.register(ALLOCATE_ITEM, |e, _| e.mem.alloc(0xc).into_ret());
            e.register(LOADER_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(LOADER_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(0x0040_e048, |_, _| Ret::default());
            e.put_vtable(0x0090_e000, &[0; 0x4c / 4]);
            e.mem.set_u32(0x0090_e000 + 0x48, 0x0040_e048);
            let owner = e.mem.alloc(4);
            e.mem.set_u32(owner, 0x0090_e000);
            e.set_global(LOADER_OWNER, owner);
            let descriptor = e.mem.alloc(4);
            e.mem.set_u32(descriptor, 0x77);
            vec![descriptor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1980,pass_storage::find(u32)->u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let m = model(e, 2, false);
            let loader = e.mem.alloc(0x10);
            e.mem.set_u32(loader + 0xc, 3);
            e.mem.set_u32(m.entry + 0x24, loader);
            vec![m.descriptor]
        })
        .run()
        .assert_same();
    for ready in [false, true] {
        Diff::new(entry!(0x00b6_1980,pass_storage::find(u32)->u32))
            .with(check)
            .setup(move |e, _| {
                rig(e);
                let m = model(e, 2, false);
                if ready {
                    let loader = e.mem.alloc(0x25c);
                    let objects = e.mem.alloc(4);
                    e.mem.set_u32(objects, m.root);
                    e.mem.set_u32(loader + 8, 2);
                    e.mem.set_u32(loader + 0xc, 4);
                    e.mem.set_u32(loader + 0x250, objects);
                    e.mem.set_u32(loader + 0x258, 1);
                    e.mem.set_u32(m.entry + 0x24, loader);
                    e.set_global(INSTANCING_LEVEL, 2u32);
                    e.set_global(0x011f_91e8, 0x0040_e050u32);
                    e.register(0x0040_e050, |_, a| {
                        assert_eq!(a, &[0x77]);
                        Ret::default()
                    });
                }
                e.mem.set_u32(m.data + 0x44, 3);
                let triangles = e.mem.alloc(6);
                for (i, v) in [0u16, 1, 1].iter().enumerate() {
                    e.mem.set_u16(triangles + 2 * i as u32, *v);
                }
                e.register_double(TRI_LIST, move |_, _| triangles.into_ret());
                vec![m.descriptor]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x00b6_1980,pass_storage::find(u32)->u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let m = model(e, 3, true);
            let lengths = e.mem.alloc(2);
            e.mem.set_u16(lengths, 3);
            e.mem.set_u32(m.data + 0x48, lengths);
            let strip = e.mem.alloc(6);
            for (i, v) in [0u16, 1, 2].iter().enumerate() {
                e.mem.set_u16(strip + 2 * i as u32, *v);
            }
            e.register_double(STRIP_LISTS, move |_, _| strip.into_ret());
            vec![m.descriptor]
        })
        .run()
        .assert_same();
}
