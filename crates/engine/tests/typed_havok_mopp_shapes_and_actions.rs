//! Differential fixtures for Havok MOPP and multi-sphere shapes, motor and spring actions.
use engine as _;
use engine_core::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
    let log = Rc::clone(log);
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        ret(eax)
    });
}
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}
fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x400);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    object
}
fn stream_fixture(e: &mut Engine, log: &Calls) -> u32 {
    let io = e.mem.alloc(0x20);
    e.mem.set_u32(io + 8, 0x0900_0008);
    e.mem.set_u32(io + 0xc, 0x0900_000c);
    let reader = Rc::clone(log);
    e.register_double(0x0900_0008, move |e, a| {
        reader.borrow_mut().push((0x0900_0008, a.to_vec()));
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, 0x10 + i as u8);
        }
        ret(a[2])
    });
    let writer = Rc::clone(log);
    e.register_double(0x0900_000c, move |_, a| {
        writer.borrow_mut().push((0x0900_000c, a.to_vec()));
        ret(a[2])
    });
    let stream = e.mem.alloc(0x300);
    e.mem.set_u32(stream + 0x24c, io);
    e.mem.set_u32(stream + 0x250, io);
    e.mem.set_u8(stream + 0x1e4, 1);
    e.mem.set_u8(stream + 0x1e5, 1);
    stream
}
mod bhkmoppbvtreeshape_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmoppbvtreeshape_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MOPP_BUILD_CODE: u32 = 0x00d5_4cd0;

    const MOPP_CONFIG_INIT: u32 = 0x00d5_4de0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    fn wrapper(e: &mut Engine, slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let shape = e.mem.alloc(0x50);
        e.mem.set_u32(this + 8, shape);
        (this, shape)
    }

    #[test]
    fn builds_the_code_and_runs_init_with_a_stack_cinfo() {
        Diff::new(entry!(
            0x00cc_a360,
            bhkmoppbvtreeshape_dispatch::builds_the_code_and_runs_init_with_a_stack_cinfo(Ptr, u32)
        ))
        .goes_by_address(&[MOPP_BUILD_CODE, MOPP_CONFIG_INIT])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, MOPP_CONFIG_INIT, 0, &log);
            record(e, MOPP_BUILD_CODE, 0x7000, &log);
            let seen = Rc::new(std::cell::RefCell::new(Vec::new()));
            let record_info = Rc::clone(&seen);
            e.register_double(0x0900_0058, move |e, a| {
                let words: Vec<u32> = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
                record_info.borrow_mut().push(words);
                Ret::default()
            });
            let this = vobject(e, 0x14, &[(0xb0, 0x0900_0058)]);
            let (wrapper_object, shape) = wrapper(e, &[]);
            e.mem.set_u32(shape + 0xc, 0xe);
            args![this, wrapper_object].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmultisphereshape_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmultisphereshape_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const EMPTY_CAPACITY: u32 = 0x8000_0000;

    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    fn reserve_double(e: &mut Engine, log: &Calls, buffers: &Rc<RefCell<Vec<u32>>>) {
        let log = Rc::clone(log);
        let buffers = Rc::clone(buffers);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let buffer = e.mem.alloc(0x100);
            buffers.borrow_mut().push(buffer);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn wrapper(e: &mut Engine, spheres: &[[f32; 4]], slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let havok = e.mem.alloc(0x30 + 0x10 * spheres.len() as u32);
        e.mem.set_u32(havok + 0x10, spheres.len() as u32);
        for (index, sphere) in spheres.iter().enumerate() {
            for (lane, value) in sphere.iter().enumerate() {
                let at = havok + 0x20 + 0x10 * index as u32 + 4 * lane as u32;
                e.mem.set_f32(at, *value);
            }
        }
        e.mem.set_u32(this + 8, havok);
        (this, havok)
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    pub(crate) fn allocator(e: &mut Engine) -> u32 {
        let router = e.call(MEMORY_ROUTER, &args![]).u32();
        e.mem.u32(router + 0x10)
    }

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn bhk_multi_sphere_shape_copy_cinfo() {
        Diff::new(entry!(
            0x00cb_7c60,
            bhkmultisphereshape_dispatch::bhk_multi_sphere_shape_copy_cinfo(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_4e20, 0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            let buffers: Rc<RefCell<Vec<u32>>> = Rc::default();
            record(e, SHAPE_COPY_CINFO, 0, &log);
            reserve_double(e, &log, &buffers);
            let (this, _) = wrapper(
                e,
                &[
                    [1.0, 2.0, 3.0, 4.0],
                    [5.0, 6.0, 7.0, 8.0],
                    [9.0, 10.0, 11.0, 12.0],
                ],
                &[],
            );
            let info = e.mem.alloc(0x10);
            e.mem.set_u32(info + 8, 99);
            e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
            let _heap = allocator(e);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmultisphereshape_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmultisphereshape_link;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;

    const STREAM_SAVE_ARRAY: u32 = 0x00cf_0cf0;

    const SWAP_HK_ARRAY: u32 = 0x00cf_0930;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    #[test]
    fn bhk_multi_sphere_shape_copy_members() {
        Diff::new(entry!(
            0x00cb_7a90,
            bhkmultisphereshape_link::bhk_multi_sphere_shape_copy_members(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_4df0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, SHAPE_COPY_MEMBERS, 0, &log);
            let info = e.mem.alloc(0x20);
            let spheres = e.mem.alloc(0x20);
            e.mem.set_u32(info + 4, spheres);
            e.mem.set_u32(info + 8, 2);
            let reset = |e: &mut Engine| {
                for lane in 0..8 {
                    e.mem.set_f32(spheres + 4 * lane, 1.0 + lane as f32);
                }
            };
            reset(e);
            e.register_double(0x0900_0048, move |_, _| ret(info));
            let this = vobject(e, 0x14, &[(0xb4, 0x0900_0048)]);
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, 2.0);
            args![this, 0x7000u32, process].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_multi_sphere_shape_save_binary() {
        Diff::new(entry!(
            0x00cb_8010,
            bhkmultisphereshape_link::bhk_multi_sphere_shape_save_binary(Ptr, u32)
        ))
        .goes_by_address(&[0x00cf_0cf0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, SHAPE_SAVE_BINARY, 0, &log);
            record(e, SWAP_HK_ARRAY, 0, &log);
            record(e, FREE_TARGET, 0, &log);
            record(e, 0x0900_004c, 0x44, &log);
            record(e, 0x0900_0050, 0, &log);
            let local: Rc<Cell<(u32, u32, u32)>> = Rc::default();
            let seen = Rc::clone(&local);
            let seen_log = Rc::clone(&log);
            e.register_double(STREAM_SAVE_ARRAY, move |e, a| {
                seen_log.borrow_mut().push((STREAM_SAVE_ARRAY, a.to_vec()));
                seen.set((e.mem.u32(a[1]), e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8)));
                Ret::default()
            });
            let info = e.mem.alloc(0x10);
            let created = Rc::new(Cell::new(1u8));
            let flag = Rc::clone(&created);
            e.register_double(0x0900_0048, move |e, a| {
                e.mem.set_u8(a[1], flag.get());
                ret(info)
            });
            let this = vobject(
                e,
                0x14,
                &[
                    (0xa8, 0x0900_004c),
                    (0xb4, 0x0900_0048),
                    (0xa4, 0x0900_0050),
                ],
            );
            let stream = e.mem.alloc(0x300);
            let data = e.mem.alloc(0x40);
            let fill = |e: &mut Engine, capacity: u32| {
                e.mem.set_u32(info + 4, data);
                e.mem.set_u32(info + 8, 2);
                e.mem.set_u32(info + 0xc, capacity);
            };

            fill(e, 4);
            e.mem.set_u8(stream + 0x1e4, 1);
            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_4d50])
        .run()
        .assert_same();
    }
}
mod mopp_container_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::AbiFn;
    use engine_typed::havok::mopp_shapes_and_actions::mopp_container_link::child_container;
    use engine_typed::havok::HAVOK;
    #[test]
    fn child_slot_receives_the_trailing_words() {
        for extra in [vec![], vec![3, 4, 5]] {
            Diff::new((0x00cc_9d70, child_container as AbiFn))
                .family(&HAVOK)
                .setup(move |e, _| {
                    let this = e.mem.alloc(0x38);
                    let child = e.mem.alloc(4);
                    let table = e.mem.alloc(20);
                    e.mem.set_u32(this + 0x34, child);
                    e.mem.set_u32(child, table);
                    e.mem.set_u32(table + 16, 0x7100_1020);
                    e.register(0x7100_1020, |_, a| Ret {
                        eax: a[0] + 1,
                        edx: a.len() as u32,
                        ..Ret::default()
                    });
                    let mut args = vec![this];
                    args.extend_from_slice(&extra);
                    args
                })
                .run()
                .assert_same();
        }
    }
}
mod bhkmoppbvtreeshape_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmoppbvtreeshape_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    fn wrapper(e: &mut Engine, slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let shape = e.mem.alloc(0x50);
        e.mem.set_u32(this + 8, shape);
        (this, shape)
    }

    pub(crate) const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const BV_TREE_GET_VIEWER_STRINGS: u32 = 0x00ca_5190;

    const FORMAT: u32 = 0x0040_6d00;

    const POINT_FROM_VECTOR: u32 = 0x004a_3970;

    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

    const RTTI_MOPP: u32 = 0x0126_8658;

    const VIEWER_STRING_NAME: u32 = 0x00a7_d330;

    const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    const MOPP_BUILD_CODE: u32 = 0x00d5_4cd0;

    const MOPP_CONFIG_INIT: u32 = 0x00d5_4de0;

    #[test]
    fn bhk_mopp_bv_tree_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_a570,
            bhkmoppbvtreeshape_object::bhk_mopp_bv_tree_shape_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[
            0x0045_8620,
            0x0096_ae90,
            0x00a5_9af0,
            0x00a7_d330,
            0x00a7_d5e0,
            0x00ca_5190,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0126_8000, 0x1000);
            e.set_global(RTTI_MOPP, 0x9100u32);
            let log: Calls = Rc::default();
            record(e, BV_TREE_GET_VIEWER_STRINGS, 0, &log);
            record(e, VIEWER_STRING_NAME, 0x3000, &log);
            record(e, FORMAT, 0, &log);
            record(e, VIEWER_STRING_TEXT, 0x3001, &log);
            record(e, POINT_FROM_VECTOR, 0, &log);
            record(e, POINT_GET_VIEWER_STRING, 0x3002, &log);
            e.register_double(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            e.map(0x0900_1000, 0x100);
            let (this, shape) = wrapper(e, &[]);
            e.map(0x5000, 0x40);
            e.map(0x011c_3000, 0x1000);
            e.mem.set_u32(shape + 0x14, 0x5000);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 8);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_init() {
        Diff::new(entry!(
            0x00cc_a6f0,
            bhkmoppbvtreeshape_object::bhk_mopp_bv_tree_shape_init(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cc_9d00, MOPP_BUILD_CODE, MOPP_CONFIG_INIT])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_, _) = (word, block);
            let log: Calls = Rc::default();
            record(e, MOPP_CONFIG_INIT, 0, &log);
            let code = e.mem.alloc(0x30);
            record(e, MOPP_BUILD_CODE, code, &log);
            record(e, 0x00cc_9d00, 0x8800, &log);
            record(e, REMOVE_REFERENCE, 0, &log);
            record(e, 0x0900_0060, 0, &log);
            record(e, 0x0900_0064, 0, &log);
            let this = vobject(e, 0x14, &[(0x8c, 0x0900_0060), (0xbc, 0x0900_0064)]);
            let child = e.mem.alloc(0x40);
            let info = e.mem.alloc(0x10);
            e.mem.set_u32(info + 4, child);
            e.mem.set_f32(info + 0xc, 1.0);
            let _raw = e.next_stack_local(0x94);
            args![this, info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmotoraction_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmotoraction_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    const MOTOR_ACTION_RTTI: u32 = 0x0126_85bc;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;

    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    #[test]
    fn bhk_motor_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_3840,
            bhkmotoraction_object::bhk_motor_action_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[0x0096_ae90, 0x00a7_d330, 0x00a7_d550, 0x00c8_6b80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(MOTOR_ACTION_RTTI, 0x1234u32);
            let log: Calls = Rc::default();
            record(e, UNARY_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, STRINGS_GROW, 0, &log);
            let floats: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let named = Rc::clone(&floats);
            e.register_double(VIEWER_STRING_FLOAT, move |_, a| {
                named.borrow_mut().push((a[0], a[1]));
                ret(0x3000 + named.borrow().len() as u32)
            });
            let pushed: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let stored = Rc::clone(&pushed);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                let text = e.mem.u32(a[2]);
                stored.borrow_mut().push((a[1], text));
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            let havok = e.mem.alloc(0x40);
            e.mem.set_f32(havok + 0x30, 1.5);
            e.mem.set_f32(havok + 0x34, -2.0);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, havok);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 1);
            e.mem.set_u16(strings + 0xe, 4);
            args![this, strings].to_vec()
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkmotoraction_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmotoraction_service;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPY_VECTOR: u32 = 0x004b_4db0;

    const DEFAULT_GAIN: u32 = 0x0101_62c0;

    const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;

    #[test]
    fn bhk_motor_action_create_cinfo() {
        Diff::new(entry!(0x00cc_3630, bhkmotoraction_service::bhk_motor_action_create_cinfo(Ptr, Ptr) -> u32)).family_with_doubles(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        e.set_global(DEFAULT_GAIN, 0.75f32);
        let base = e.mem.alloc(0x60);
        for offset in 0..0x18 {
            e.mem.set_u32(base + 4 * offset, 0xaaaa_aaaa);
        }
        let block = base + 4;
        let log: Calls = Rc::default();
        record(e, POOL_ALLOCATE, block, &log);
        record(e, UNARY_COPY_CINFO, 0, &log);
        record(e, COPY_VECTOR, 0, &log);
        let this = e.mem.alloc(0x10);
        let created = e.mem.alloc(4);
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
args![this, created].to_vec()
}).run().assert_same();
    }
}
mod bhkmousespringaction_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmousespringaction_service;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const CINFO_CONSTRUCT: u32 = 0x004b_4f40;

    const COPY_VECTOR: u32 = 0x004b_4db0;

    const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) const POOL_ALLOCATE: u32 = 0x00aa_3e40;

    const DEFAULT_FLOATS: [u32; 4] = [0x0101_6248, 0x0101_7870, 0x0101_b2d0, 0x0101_ffc0];

    const MOUSE_SPRING_RTTI: u32 = 0x0126_812c;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;

    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    #[test]
    fn bhk_mouse_spring_action_create_cinfo() {
        Diff::new(entry!(0x00c8_7100, bhkmousespringaction_service::bhk_mouse_spring_action_create_cinfo(Ptr, Ptr) -> u32)).family_with_doubles(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);

        let base = e.mem.alloc(0x70);
        let block = base + 4;
        let log: Calls = Rc::default();
        record(e, POOL_ALLOCATE, block, &log);
        record(e, UNARY_COPY_CINFO, 0, &log);
        record(e, COPY_VECTOR, 0, &log);
        let constructed = Rc::clone(&log);
        e.register_double(CINFO_CONSTRUCT, move |_, a| {
            constructed.borrow_mut().push((CINFO_CONSTRUCT, a.to_vec()));
            ret(a[0])
        });
        let this = e.mem.alloc(0x10);
        let created = e.mem.alloc(4);
        let word = e.tls() + 0x2b4;
        e.mem.set_u32(word, 0x77);
args![this, created].to_vec()
}).goes_by_address(&[0x004b_4f40])
.run().assert_same();
    }

    #[test]
    fn bhk_mouse_spring_action_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_73d0,
            bhkmousespringaction_service::bhk_mouse_spring_action_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[
            0x00c8_6d20,
            0x0096_ae90,
            0x00a7_d330,
            0x00a7_d550,
            0x00c8_6b80,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(MOUSE_SPRING_RTTI, 0x1234u32);
            e.set_global(DEFAULT_FLOATS[0], 0.5f32);
            e.set_global(DEFAULT_FLOATS[1], 0.25f32);
            e.set_global(DEFAULT_FLOATS[2], 250.0f32);
            e.set_global(DEFAULT_FLOATS[3], 0.75f32);
            let log: Calls = Rc::default();
            record(e, UNARY_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, STRINGS_GROW, 0, &log);
            record(e, UNARY_COPY_CINFO, 0, &log);
            record(e, COPY_VECTOR, 0, &log);
            let floats: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let named = Rc::clone(&floats);
            e.register_double(VIEWER_STRING_FLOAT, move |_, a| {
                named.borrow_mut().push((a[0], a[1]));
                ret(0x3000 + named.borrow().len() as u32)
            });
            let pushed: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let stored = Rc::clone(&pushed);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                let text = e.mem.u32(a[2]);
                stored.borrow_mut().push((a[1], text));
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });

            let this = e.mem.alloc(0x10);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 16);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmultisphereshape_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmultisphereshape_service;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ARRAYS_EQUAL: u32 = 0x00cf_08c0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;

    const SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    fn reserve_double(e: &mut Engine, log: &Calls, buffers: &Rc<RefCell<Vec<u32>>>) {
        let log = Rc::clone(log);
        let buffers = Rc::clone(buffers);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            let buffer = e.mem.alloc(0x100);
            buffers.borrow_mut().push(buffer);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn wrapper(e: &mut Engine, spheres: &[[f32; 4]], slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let havok = e.mem.alloc(0x30 + 0x10 * spheres.len() as u32);
        e.mem.set_u32(havok + 0x10, spheres.len() as u32);
        for (index, sphere) in spheres.iter().enumerate() {
            for (lane, value) in sphere.iter().enumerate() {
                let at = havok + 0x20 + 0x10 * index as u32 + 4 * lane as u32;
                e.mem.set_f32(at, *value);
            }
        }
        e.mem.set_u32(this + 8, havok);
        (this, havok)
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn bhk_multi_sphere_shape_is_equal() {
        Diff::new(entry!(0x00cb_8150, bhkmultisphereshape_service::bhk_multi_sphere_shape_is_equal(Ptr, u32) -> u8)).goes_by_address(&[0x00cb_7c60,0x00c8_5750,0x00cf_08c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let block = e.mem.alloc(0x100);
        let heap = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(heap, table);
        e.mem.set_u32(table + 4, 0x0900_0004);
        e.mem.set_u32(table + 0x10, FREE_TARGET);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0900_0004, move |_, a| {
            assert_eq!(a[0], heap);
            ret(block)
        });
        let word = e.tls() + SCOPE_WORD;
        e.mem.set_u32(word, 0x77);
        let ( _word, _) = (word, block);
        let log: Calls = Rc::default();
        let buffers: Rc<RefCell<Vec<u32>>> = Rc::default();
        let base = Rc::new(Cell::new(1u32));
        let answer = Rc::clone(&base);
        let base_log = Rc::clone(&log);
        e.register_double(SHAPE_IS_EQUAL, move |_, a| {
            base_log.borrow_mut().push((SHAPE_IS_EQUAL, a.to_vec()));
            ret(answer.get())
        });
        record(e, SHAPE_COPY_CINFO, 0, &log);
        record(e, ARRAYS_EQUAL, 1, &log);
        record(e, FREE_TARGET, 0, &log);
        reserve_double(e, &log, &buffers);
        let (this, _) = wrapper(e, &[[1.0; 4], [2.0; 4]], &[]);
        let (other, _) = wrapper(e, &[[1.0; 4], [2.0; 4]], &[]);
args![this, other].to_vec()
}).run().assert_same();
    }
}
mod bhkmultithreadedsystem_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmultithreadedsystem_service;
    use engine_typed::havok::mopp_shapes_and_actions::BhkMultithreadedSystem;
    use std::cell::Cell;
    use std::rc::Rc;
    const HAVOK_ALLOCATOR_HOLDER: u32 = 0x00c8_5750;

    const ALLOCATE_DOUBLE: u32 = 0x7100_0004;

    const ALLOCATOR: u32 = 0x7000_1000;

    const ALLOCATOR_VTABLE: u32 = 0x7000_2000;

    const FREE_ARRAY_DOUBLE: u32 = 0x7100_0010;

    const FREE_SIZED_DOUBLE: u32 = 0x7100_0008;

    const HOLDER: u32 = 0x7000_0000;

    const JOB_POOL_INFO_CONSTRUCTOR: u32 = 0x00d2_d380;

    const JOB_QUEUE_CONSTRUCTOR: u32 = 0x00d0_5490;

    const JOB_QUEUE_INFO_CONSTRUCTOR: u32 = 0x00d0_5450;

    const JOB_QUEUE_INSTALL: u32 = 0x00d2_cca0;

    const JOB_THREAD_POOL_CONSTRUCTOR: u32 = 0x00d2_d110;

    const THREAD_CONTEXT: u32 = 0x2b4;

    #[test]
    fn bhk_multithreaded_system_init_mt_system() {
        Diff::new(entry!(
            0x00cb_f540,
            bhkmultithreadedsystem_service::bhk_multithreaded_system_init_mt_system(
                Ptr<BhkMultithreadedSystem>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[
            0x00cb_f2f0,
            0x00d2_d380,
            0x00c8_5750,
            0x00d2_d110,
            0x00d0_5450,
            0x00d0_5490,
            0x00cb_f490,
            0x00d2_cca0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(HOLDER, 0x20);
            e.mem.set_u32(HOLDER + 0x10, ALLOCATOR);
            e.map(ALLOCATOR, 8);
            e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, ALLOCATE_DOUBLE, FREE_SIZED_DOUBLE, 0, FREE_ARRAY_DOUBLE],
            );
            e.register(HAVOK_ALLOCATOR_HOLDER, |_, _| Ret {
                eax: HOLDER,
                ..Ret::default()
            });
            e.register(ALLOCATE_DOUBLE, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register(FREE_SIZED_DOUBLE, |_, _| Ret::default());
            e.register(FREE_ARRAY_DOUBLE, |_, _| Ret::default());

            let context = e.tls() + THREAD_CONTEXT;
            e.mem.set_u32(context, 0x55);
            let seen_context = Rc::new(Cell::new(0));
            let seen_capacity = Rc::new(Cell::new(0));
            let seen_threads = Rc::new(Cell::new(0));
            e.register(JOB_POOL_INFO_CONSTRUCTOR, |e, a| {
                e.mem.set_u32(a[0] + 0x10, 0xd000);
                e.mem.set_u32(a[0] + 0x18, 2);
                Ret::default()
            });
            let threads = seen_threads.clone();
            e.register_double(JOB_THREAD_POOL_CONSTRUCTOR, move |e, a| {
                threads.set(e.mem.u32(a[1]));
                assert_eq!(e.mem.u16(a[0] + 4), 0x148);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register(JOB_QUEUE_INFO_CONSTRUCTOR, |e, a| {
                e.mem.set_u32(a[0] + 0x14, 0x8000_0000);
                Ret::default()
            });
            let capacity = seen_capacity.clone();
            e.register_double(JOB_QUEUE_CONSTRUCTOR, move |e, a| {
                capacity.set(e.mem.u32(a[1] + 0x18));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let context_during = seen_context.clone();
            e.register_double(JOB_QUEUE_INSTALL, move |e, _| {
                let at = e.tls() + THREAD_CONTEXT;
                context_during.set(e.mem.u32(at));
                Ret::default()
            });

            let this = e.new_object::<BhkMultithreadedSystem>();
            e.set(this, BhkMultithreadedSystem::iNumThreadsValue, 6);
            let thread_id = e.mem.alloc(4);
            e.mem.set_u32(thread_id, 0x1234);
            args![this, thread_id, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmoppbvtreeshape_shape_actions {
    use super::{record, ret, stream_fixture, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmoppbvtreeshape_shape_actions;
    use std::rc::Rc;
    const SERIALIZABLE_LOAD_CINFO: u32 = 0x00c8_7710;

    const BV_TREE_SAVE_BINARY: u32 = 0x00ca_4f80;

    const STREAM_SAVE_WORD: u32 = 0x00cf_0dc0;

    #[test]
    fn load_cinfo_reads_a_new_cinfo_and_swaps_a_foreign_word() {
        Diff::new(entry!(0x00cc_9f60, bhkmoppbvtreeshape_shape_actions::load_cinfo_reads_a_new_cinfo_and_swaps_a_foreign_word(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let log: Calls = Rc::default();
                record(e, SERIALIZABLE_LOAD_CINFO, 0, &log);
                let info = e.mem.alloc(0x10);
                record(e, 0x0900_0044, 0x10, &log);
                e.register_double(0x0900_0048, move |_, _| ret(info));
                let this = vobject(e, 0x14, &[(0xa8, 0x0900_0044), (0xb4, 0x0900_0048)]);
                let stream = stream_fixture(e, &log);
                e.mem.set_u32(stream + 4, 6);
                e.mem.set_u32(info + 0xc, 0x0102_0304);
                args![this, stream].to_vec()
            })
            .goes_by_address(&[0x00c8_7710])
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_mopp_bv_tree_shape_save_binary() {
        Diff::new(entry!(
            0x00cc_a130,
            bhkmoppbvtreeshape_shape_actions::bhk_mopp_bv_tree_shape_save_binary(Ptr, u32)
        ))
        .goes_by_address(&[0x00cf_0dc0, 0x00ca_4f80])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let log: Calls = Rc::default();
            record(e, BV_TREE_SAVE_BINARY, 0, &log);
            record(e, STREAM_SAVE_WORD, 0, &log);
            record(e, 0x0900_0050, 0, &log);
            let info = e.mem.alloc(0x10);
            e.mem.set_u32(info + 8, 0x7700);
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            let created = Rc::new(std::cell::Cell::new(1u8));
            let flag = Rc::clone(&created);
            e.register_double(0x0900_0048, move |e, a| {
                e.mem.set_u8(a[1], flag.get());
                ret(info)
            });
            let this = vobject(e, 0x14, &[(0xb4, 0x0900_0048), (0xa4, 0x0900_0050)]);
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e4, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmotoraction_shape_actions {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmotoraction_shape_actions;
    use engine_typed::havok::HAVOK;
    use std::rc::Rc;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;

    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;

    #[test]
    fn bhk_motor_action_load_binary() {
        Diff::new(entry!(
            0x00cc_3440,
            bhkmotoraction_shape_actions::bhk_motor_action_load_binary(Ptr, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x40);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
                e.mem.set_u32(info + offset, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmousespringaction_shape_actions {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmousespringaction_shape_actions;
    use engine_typed::havok::HAVOK;
    use std::rc::Rc;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;

    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;

    #[test]
    fn bhk_mouse_spring_action_load_binary() {
        Diff::new(entry!(
            0x00c8_6e80,
            bhkmousespringaction_shape_actions::bhk_mouse_spring_action_load_binary(Ptr, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for index in 0..12 {
                e.mem.set_u32(info + 0x10 + 4 * index, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            e.mem.set_u32(info + 0x40, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmultisphereshape_shape_actions {
    use super::{record, ret, vobject, Calls};
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmultisphereshape_shape_actions;
    use std::rc::Rc;
    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;

    const STREAM_LOAD_ARRAY: u32 = 0x00cf_0f40;

    const SWAP_HK_ARRAY: u32 = 0x00cf_0930;

    #[test]
    fn bhk_multi_sphere_shape_load_binary() {
        Diff::new(entry!(
            0x00cb_7b20,
            bhkmultisphereshape_shape_actions::bhk_multi_sphere_shape_load_binary(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, SHAPE_LOAD_BINARY, 0, &log);
            record(e, SWAP_HK_ARRAY, 0, &log);
            record(e, STREAM_LOAD_ARRAY, 0, &log);
            record(e, 0x0900_004c, 0x44, &log);
            let info = e.mem.alloc(0x20);
            e.register_double(0x0900_0048, move |_, _| ret(info));
            let this = vobject(e, 0x14, &[(0xa8, 0x0900_004c), (0xb4, 0x0900_0048)]);
            let stream = e.mem.alloc(0x300);
            e.mem.set_u8(stream + 0x1e5, 1);
            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_4d00, 0x00cf_0f40])
        .run()
        .assert_same();
    }
}
mod bhkmotoraction_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmotoraction_state;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;

    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
    }

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn bhk_motor_action_save_binary() {
        Diff::new(entry!(
            0x00cc_34a0,
            bhkmotoraction_state::bhk_motor_action_save_binary(Ptr, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x40);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
                e.mem.set_u32(info + offset, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            e.call(0x00cc_3440, &args![this, stream]);
            assert_eq!(e.mem.u32(info + 0x10), 0x0102_0304);
            assert_eq!(calls_to(&log, UNARY_LOAD_BINARY), [[this, stream]]);

            e.mem.set_u8(stream + 0x1e5, 0);
            e.call(0x00cc_3440, &args![this, stream]);
            for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24] {
                assert_eq!(e.mem.u32(info + offset), 0x0403_0201);
            }
            assert_eq!(e.mem.u32(info + 0xc), 0x0102_0304);

            e.mem.set_u8(stream + 0x1e4, 0);
            e.register_double(UNARY_SAVE_BINARY, move |e, _| {
                assert_eq!(e.mem.u32(info + 0x24), 0x0102_0304);
                Ret::default()
            });
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmousespringaction_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmousespringaction_state;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;

    const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) fn calls_to(log: &Calls, addr: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == addr)
            .map(|c| c.1.clone())
            .collect()
    }

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn bhk_mouse_spring_action_save_binary() {
        Diff::new(entry!(
            0x00c8_6f10,
            bhkmousespringaction_state::bhk_mouse_spring_action_save_binary(Ptr, u32)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log: Calls = Rc::default();
            record(e, UNARY_LOAD_BINARY, 0, &log);
            record(e, UNARY_SAVE_BINARY, 0, &log);
            let info = e.mem.alloc(0x50);
            e.register_double(0x0900_0080, move |_, _| ret(info));
            let this = vobject(e, 0x10, &[(0xb4, 0x0900_0080)]);
            let stream = e.mem.alloc(0x300);
            for index in 0..12 {
                e.mem.set_u32(info + 0x10 + 4 * index, 0x0102_0304);
            }
            e.mem.set_u32(info + 0xc, 0x0102_0304);
            e.mem.set_u32(info + 0x40, 0x0102_0304);

            e.mem.set_u8(stream + 0x1e5, 1);
            e.call(0x00c8_6e80, &args![this, stream]);
            assert_eq!(e.mem.u32(info + 0x10), 0x0102_0304);
            assert_eq!(calls_to(&log, UNARY_LOAD_BINARY), [[this, stream]]);

            e.mem.set_u8(stream + 0x1e5, 0);
            e.call(0x00c8_6e80, &args![this, stream]);
            for index in 0..12 {
                assert_eq!(e.mem.u32(info + 0x10 + 4 * index), 0x0403_0201);
            }
            assert_eq!(e.mem.u32(info + 0xc), 0x0102_0304);
            assert_eq!(e.mem.u32(info + 0x40), 0x0102_0304);

            e.mem.set_u8(stream + 0x1e4, 0);
            e.register_double(UNARY_SAVE_BINARY, move |e, _| {
                assert_eq!(e.mem.u32(info + 0x3c), 0x0102_0304);
                Ret::default()
            });
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkmultisphereshape_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::mopp_shapes_and_actions::bhkmultisphereshape_state;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SCOPE_WORD: u32 = 0x02b4;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const FORMAT: u32 = 0x0040_6d00;

    const MULTI_SPHERE_RTTI: u32 = 0x0126_83e0;

    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

    const POSITION_SCALE: u32 = 0x011b_1cd4;

    const SPHERE_REP_GET_VIEWER_STRINGS: u32 = 0x00ca_05b0;

    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;

    pub(crate) type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    pub(crate) const FREE_TARGET: u32 = 0x0900_0010;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    pub(crate) fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
        let log = Rc::clone(log);
        e.register_double(addr, move |_, a| {
            log.borrow_mut().push((addr, a.to_vec()));
            ret(eax)
        });
    }

    pub(crate) fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn wrapper(e: &mut Engine, spheres: &[[f32; 4]], slots: &[(u32, u32)]) -> (u32, u32) {
        let this = vobject(e, 0x14, slots);
        let havok = e.mem.alloc(0x30 + 0x10 * spheres.len() as u32);
        e.mem.set_u32(havok + 0x10, spheres.len() as u32);
        for (index, sphere) in spheres.iter().enumerate() {
            for (lane, value) in sphere.iter().enumerate() {
                let at = havok + 0x20 + 0x10 * index as u32 + 4 * lane as u32;
                e.mem.set_f32(at, *value);
            }
        }
        e.mem.set_u32(this + 8, havok);
        (this, havok)
    }

    pub(crate) fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x400);
        for (slot, target) in slots {
            e.mem.set_u32(table + slot, *target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn bhk_multi_sphere_shape_get_viewer_strings() {
        Diff::new(entry!(
            0x00cb_7d80,
            bhkmultisphereshape_state::bhk_multi_sphere_shape_get_viewer_strings(Ptr, u32)
        ))
        .goes_by_address(&[
            0x00ca_05b0,
            0x0096_ae90,
            0x00a5_9af0,
            0x00a7_d330,
            0x00a7_d550,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let block = e.mem.alloc(0x100);
            let heap = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(heap, table);
            e.mem.set_u32(table + 4, 0x0900_0004);
            e.mem.set_u32(table + 0x10, FREE_TARGET);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
            e.register_double(0x0900_0004, move |_, a| {
                assert_eq!(a[0], heap);
                ret(block)
            });
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            let (_word, _) = (word, block);
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(MULTI_SPHERE_RTTI, 0x1234u32);
            e.set_global(POSITION_SCALE, 2.0f32);
            let log: Calls = Rc::default();
            record(e, SPHERE_REP_GET_VIEWER_STRINGS, 0, &log);
            record(e, NI_GET_VIEWER_STRING, 0x3000, &log);
            record(e, VIEWER_STRING_INT, 0x3001, &log);
            record(e, STRINGS_GROW, 0, &log);
            let formats: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
            let seen = Rc::clone(&formats);
            e.register_double(FORMAT, move |_, a| {
                assert_eq!(a[1], 0x20);
                seen.borrow_mut().push((a[2], a[3]));
                Ret::default()
            });
            let points: Rc<RefCell<Vec<[f32; 3]>>> = Rc::default();
            let named = Rc::clone(&points);
            e.register_double(POINT_GET_VIEWER_STRING, move |e, a| {
                named
                    .borrow_mut()
                    .push([0, 4, 8].map(|offset| e.mem.f32(a[0] + offset)));
                ret(0x4000 + named.borrow().len() as u32)
            });
            let radii: Rc<RefCell<Vec<u32>>> = Rc::default();
            let radius_log = Rc::clone(&radii);
            e.register_double(VIEWER_STRING_FLOAT, move |_, a| {
                radius_log.borrow_mut().push(a[1]);
                ret(0x5000 + radius_log.borrow().len() as u32)
            });
            let pushed: Rc<RefCell<Vec<u32>>> = Rc::default();
            let stored = Rc::clone(&pushed);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                let text = e.mem.u32(a[2]);
                assert_eq!(a[1], stored.borrow().len() as u32);
                stored.borrow_mut().push(text);
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                Ret::default()
            });
            let (this, havok) = wrapper(e, &[[1.0, 2.0, 3.0, 0.5], [4.0, 5.0, 6.0, 0.0]], &[]);

            e.mem.set_u32(havok + 0x20 + 0x10 + 0xc, 0x7fa0_0000);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 32);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    }
}
