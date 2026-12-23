use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{batch_lists, SHADER};

use batch_lists::BSBatchRenderer;
use engine_core::types::NiTPointerList;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;

const POINTER_LIST_REMOVE_ALL: u32 = 0x00b7_1300;

const PERSISTENT_LIST_VTABLE: u32 = 0x010b_7dc0;

const PERSISTENT_LIST_CLEAR: u32 = 0x00b6_3e90;

const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;

const ALLOCATE_BUCKETS: u32 = 0x00aa_1070;

const INSTANCE_RENDERER_CONSTRUCTOR: u32 = 0x00bd_9120;

const RENDERER_METHOD_B99BC0: u32 = 0x00b9_9bc0;

const GEOMETRY_GROUP_CONSTRUCTOR: u32 = 0x00b9_a560;

const TLS_WORD_2B4: u32 = 0x2b4;

fn renderer_engine(e: &mut Engine, fail: u32) {
    fn in_context(e: &mut Engine) {
        let tls = e.tls();
        assert_eq!(e.mem.u32(tls + TLS_WORD_2B4), 0x26);
    }
    e.register(OBJECT_CONSTRUCTOR, |_, a| a[0].into_ret());
    e.register(ALLOCATE_BUCKETS, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, a| a[0].into_ret());
    e.register_double(MEMORY_ALLOCATE, move |e, a| {
        in_context(e);
        if a[1] == fail {
            0u32.into_ret()
        } else {
            e.mem.alloc(a[1].min(0x1000)).into_ret()
        }
    });
    e.register(INSTANCE_RENDERER_CONSTRUCTOR, |e, a| {
        in_context(e);
        a[0].into_ret()
    });
    e.register(RENDERER_METHOD_B99BC0, |e, _| {
        in_context(e);
        0u32.into_ret()
    });
    e.register(GEOMETRY_GROUP_CONSTRUCTOR, |e, a| {
        in_context(e);
        e.mem.set_u8(a[0], 0x10);
        a[0].into_ret()
    });
    e.register(POINTER_LIST_REMOVE_ALL, |_, _| 0u32.into_ret());
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_WORD_2B4, 7);
}

const ACTIVE_LIST_CLEAR: u32 = 0x00b6_4ec0;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const LIST_NODE_ALLOCATE: u32 = 0x0043_a010;

const NODE_POOL_LOCK: u32 = 0x011c_5f80;

const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;

const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;

const LOCK_ENTER: u32 = 0x0040_fbf0;

const INSTANCE_RENDERER_DESTRUCTOR: u32 = 0x00bd_9150;

const MAP_DESTRUCTOR: u32 = 0x006e_2150;

const OBJECT_DESTRUCTOR: u32 = 0x00a5_d3d0;

const ALPHA_LIST_REMOVE: u32 = 0x00e7_db70;

fn engine(e: &mut Engine) {
    e.map(0x0101_5000, 0x2000);
    e.map(0x011a_d000, 0x2000);
    e.map(0x011c_5000, 0x1000);
    e.map(0x011f_4000, 0xc000);
    e.map(0x0120_0000, 0x1000);
    e.map(0x0126_f000, 0x1000);
}

fn quiet(e: &mut Engine, addr: u32) {
    e.register(addr, |_, _| Ret::default());
}

fn object(e: &mut Engine, base: u32, slots: &[u32]) -> u32 {
    let vtable = e.mem.alloc(0x120);
    for &slot in slots {
        e.mem.set_u32(vtable + slot, base + slot);
        quiet(e, base + slot);
    }
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(object, vtable);
    object
}

fn camera(e: &mut Engine, d: [f32; 3]) -> u32 {
    let camera = e.mem.alloc(0x84);
    for (offset, value) in [0x68, 0x74, 0x80].into_iter().zip(d) {
        e.mem.set_f32(camera + offset, value);
    }
    camera
}

fn bound(e: &mut Engine, values: [f32; 4]) -> u32 {
    let bound = e.mem.alloc(0x10);
    for (i, value) in values.into_iter().enumerate() {
        e.mem.set_f32(bound + i as u32 * 4, value);
    }
    bound
}

fn geometry_group(e: &mut Engine) -> u32 {
    let group = e.mem.alloc(0x24);
    e.mem.set_u32(group + 0xc, PERSISTENT_LIST_VTABLE);
    group
}

fn grouping_engine(e: &mut Engine) -> (u32,) {
    engine(e);
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(LIST_NODE_ALLOCATE, |e, _| e.mem.alloc(0xc).into_ret());
    quiet(e, PERSISTENT_LIST_CLEAR);
    e.register(LOCK_ENTER, |e, _| {
        e.mem.set_u32(NODE_POOL_LOCK, 1);
        let count = e.mem.u32(NODE_POOL_LOCK_COUNT);
        e.mem.set_u32(NODE_POOL_LOCK_COUNT, count + 1);
        Ret::default()
    });
    let this = e.mem.alloc(0x98);
    (this,)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::crt::CRT)
}
#[test]
fn reset() {
    Diff::new(entry!(
        0x00b9_98e0,
        batch_lists::reset(Ptr<NiTPointerList>) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        e.register(POINTER_LIST_REMOVE_ALL, |_, _| 0u32.into_ret());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, a| a[0].into_ret());
        e.register(VECTOR_DESTRUCTOR_ITERATOR, |_, _| 0x66u32.into_ret());
        let list = e.mem.alloc(0xc);
        e.mem.write(list, &[0xff; 0xc]);
        [list].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn clear() {
    Diff::new(entry!(0x00b9_98f0, batch_lists::clear(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.register(POINTER_LIST_REMOVE_ALL, |_, _| 0u32.into_ret());
            e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, a| a[0].into_ret());
            e.register(VECTOR_DESTRUCTOR_ITERATOR, |_, _| 0x66u32.into_ret());
            let list = e.mem.alloc(0xc);
            e.mem.write(list, &[0xff; 0xc]);
            [list].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_lists() {
    Diff::new(entry!(0x00b9_a530, batch_lists::construct_lists(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(POINTER_LIST_REMOVE_ALL, |_, _| 0u32.into_ret());
            e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, a| a[0].into_ret());
            e.register(VECTOR_DESTRUCTOR_ITERATOR, |_, _| 0x66u32.into_ret());
            let list = e.mem.alloc(0xc);
            e.mem.write(list, &[0xff; 0xc]);
            let group = e.mem.alloc(0x68);
            e.mem.set_u32(group + 0x64, 9);
            [group].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b9_9bb0, batch_lists::destroy(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(POINTER_LIST_REMOVE_ALL, |_, _| 0u32.into_ret());
            e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, a| a[0].into_ret());
            e.register(VECTOR_DESTRUCTOR_ITERATOR, |_, _| 0x66u32.into_ret());
            let list = e.mem.alloc(0xc);
            e.mem.write(list, &[0xff; 0xc]);
            let group = e.mem.alloc(0x68);
            e.mem.set_u32(group + 0x64, 9);
            [group].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_list() {
    Diff::new(entry!(0x00b9_a560, batch_lists::construct_list(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(PERSISTENT_LIST_CLEAR, |e, a| {
                assert_eq!(e.mem.u32(a[0]), PERSISTENT_LIST_VTABLE);
                e.mem.set_u32(a[0] + 4, 0x44);
                e.mem.set_u32(a[0] + 0x10, 0x10);
                0u32.into_ret()
            });
            let this = e.mem.alloc(0x24);
            e.mem.write(this, &[0xee; 0x24]);
            [this, 0x2f7].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_group() {
    for (kind, fail) in [(99u32, 0x24u32), (99, 0), (100, 0), (101, 0), (102, 0)] {
        Diff::new(entry!(
            0x00b9_a5b0,
            batch_lists::construct_group(Ptr<BSBatchRenderer>, u32, i32) -> Ptr<BSBatchRenderer>
        ))
        .with(check)
        .setup(move |e, _| {
            renderer_engine(e, fail);
            let this = e.mem.alloc(0x98);
            e.mem.write(this + 0x3c, &[0xa5; 15 * 4]);
            e.map(0, 0x1000);
            [this, 1, kind].to_vec()
        })
        .run()
        .assert_same();
    }
}
#[test]
fn push_front() {
    Diff::new(entry!(0x00b9_8e20, batch_lists::push_front(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            let head = e.mem.alloc(8);
            let item = e.mem.alloc(4);
            e.mem.set_u16(item, 4);
            [head, item].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_8e20, batch_lists::push_front(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            let head = e.mem.alloc(8);
            let item = e.mem.alloc(4);
            e.mem.set_u16(item, 2);
            [head, item].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_8e20, batch_lists::push_front(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            let head = e.mem.alloc(8);
            let item = e.mem.alloc(4);
            let _node = e.mem.u32(head + 4);
            e.mem.set_u16(item, 0);
            [head, item].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_group() {
    Diff::new(entry!(0x00b9_a410, batch_lists::destroy_group(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            quiet(e, PERSISTENT_LIST_CLEAR);
            let group = geometry_group(e);
            let renderer = object(e, 0x0069_0000, &[0]);
            e.mem.set_u32(group + 8, renderer);
            e.mem.set_u32(group + 0x10, 0x77);
            [group].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_renderer() {
    Diff::new(entry!(
        0x00b9_aa80,
        batch_lists::destroy_renderer(Ptr<BSBatchRenderer>)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b9_9bc0])
    .setup(|e, _| {
        engine(e);
        for addr in [
            PERSISTENT_LIST_CLEAR,
            ACTIVE_LIST_CLEAR,
            VECTOR_DESTRUCTOR_ITERATOR,
            MEMORY_DEALLOCATE,
            INSTANCE_RENDERER_DESTRUCTOR,
            MAP_DESTRUCTOR,
            OBJECT_DESTRUCTOR,
        ] {
            quiet(e, addr);
        }
        let this = e.mem.alloc(0x98);
        let block = e.mem.alloc(4 + 2 * 0x68);
        e.mem.set_u32(block, 2);
        e.mem.set_u32(this + 8, block + 4);
        e.mem.set_u32(this + 0x28, 0x2828);
        let group = geometry_group(e);
        e.mem.set_u32(this + 0x3c, group);
        [this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn start_grouping() {
    Diff::new(entry!(
        0x00b9_ac80,
        batch_lists::start_grouping(Ptr<BSBatchRenderer>, Ptr, u8, Ptr, u8)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = grouping_engine(e);
        let _cam = camera(e, [1.0, 0.0, 0.0]);
        let point = bound(e, [5.0, 0.0, 0.0, 1.0]);
        [this, point, 0, 0, 0].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_ac80,
        batch_lists::start_grouping(Ptr<BSBatchRenderer>, Ptr, u8, Ptr, u8)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = grouping_engine(e);
        let cam = camera(e, [1.0, 0.0, 0.0]);
        let point = bound(e, [5.0, 0.0, 0.0, 1.0]);
        e.mem.set_u32(this + 0x34, 0);
        [this, point, 0, cam, 1].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_ac80,
        batch_lists::start_grouping(Ptr<BSBatchRenderer>, Ptr, u8, Ptr, u8)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = grouping_engine(e);
        let pool = e.mem.alloc(0xc);
        e.mem.set_u32(NODE_POOL_FREE_LIST, pool);
        let near = e.mem.alloc(0x24);
        e.mem.set_f32(near + 0x20, 2.0);
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node + 8, near);
        e.mem.set_u32(this + 0x78, node);
        e.mem.set_u32(this + 0x7c, node);
        e.mem.set_u32(this + 0x80, 1);
        let cam = camera(e, [1.0, 0.0, 0.0]);
        let point = bound(e, [5.0, 0.0, 0.0, 1.0]);
        [this, point, 1, cam, 0].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn stop_grouping() {
    Diff::new(entry!(
        0x00b9_aec0,
        batch_lists::stop_grouping(Ptr<BSBatchRenderer>)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        quiet(e, PERSISTENT_LIST_CLEAR);
        quiet(e, ALPHA_LIST_REMOVE);
        quiet(e, MEMORY_DEALLOCATE);
        let this = e.mem.alloc(0x98);
        let empty = geometry_group(e);
        let used = geometry_group(e);
        e.mem.set_u16(used + 2, 1);
        e.mem.set_u32(this + 0x90, empty);
        e.mem.set_u32(this + 0x94, used);
        e.mem.set_u8(this + 0x38, 1);
        e.mem.set_u32(this + 0x34, 2);
        [this].to_vec()
    })
    .run()
    .assert_same();
}

fn element(e: &mut Engine, head: u32, tail: u32, count: u32) -> u32 {
    let element = e.mem.alloc(0x14);
    e.mem.set_u32(element + 4, head);
    e.mem.set_u32(element + 8, tail);
    e.mem.set_u32(element + 0x10, count);
    element
}

#[test]
fn delete() {
    for flags in [0, 0x100, 1] {
        Diff::new(entry!(0x00b9_9b70, batch_lists::delete(Ptr,u32) ->Ptr))
            .with(check)
            .setup(move |e, _| {
                engine(e);
                quiet(e, PERSISTENT_LIST_CLEAR);
                quiet(e, MEMORY_DEALLOCATE);
                let head = e.mem.alloc(0xc);
                let list = element(e, head, head, 1);
                vec![list, flags]
            })
            .run()
            .assert_same();
    }
}
