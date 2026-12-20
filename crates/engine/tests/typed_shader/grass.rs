//! Tall grass load tasks, reference counts, stream fields and model caches.
use super::{
    base_property,
    bs_shader::{counted, interlocked},
    distant::{map_for_cleanup, shared_items, static_maps},
    ret, set,
    tree_property::{property, Property},
    vtable, Common, ROUNDING_BY_THREAD, VT_FN,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::grass;

const MODES: Input = Input::Of(&[0, 1, 2]);
const FLAGS: Input = Input::Of(&[0, 1, 2, 0xff]);
const FREE_MAP: &[u32] = &[0x00aa_10f0, 0x00b6_01a0];

fn filled(e: &mut Engine, bytes: u32) -> u32 {
    let ptr = e.mem.alloc(bytes);
    e.mem.write(ptr, &vec![0x6b; bytes as usize]);
    ptr
}
fn member(e: &mut Engine, count: u32) -> u32 {
    if count == 0 {
        0
    } else {
        counted(e, count)
    }
}
fn loader(e: &mut Engine, count: u32) -> u32 {
    if count == 0 {
        return 0;
    }
    let task = counted(e, 97);
    set(e, task + 8, count);
    e.register(VT_FN, |_, a| {
        assert_eq!(a[1], 1);
        ret(0)
    });
    task
}
fn load_task(e: &mut Engine) -> u32 {
    interlocked(e);
    let this = filled(e, 0x600);
    let vt = vtable(e, &[]);
    set(e, this + 0x30, vt);
    let name = e.mem.alloc(12);
    e.mem.write(name, b"field.nif\0");
    set(e, this + 0x28, name);
    e.register(0x00af_4250, |e, a| {
        e.mem.write(a[1], b"path.nif\0");
        ret(0)
    });
    e.register(VT_FN + 0x60, |e, a| {
        assert_eq!(e.mem.u8(a[1]), b'p');
        ret(1)
    });
    e.register(0x00c3_d0e0, |_, _| ret(0x1a2b_3456));
    for addr in [
        0x00c3_ce60,
        0x00a6_6150,
        0x00c3_cee0,
        0x00c3_cf60,
        0x0043_d090,
        0x00c3_cea0,
        0x00aa_4060,
    ] {
        e.register(addr, |_, _| ret(0));
    }
    this
}
fn grass_property(e: &mut Engine, mode: u32) -> u32 {
    let this = property(e, mode);
    let data = member(e, mode);
    set(e, this + 0x80, data);
    set(e, this + 0x90, 0x9112);
    set(e, this + 0x94, 0x7fa0_1234);
    this
}
fn entry_object(e: &mut Engine, mode: u32) -> u32 {
    interlocked(e);
    e.map(0x011f_4000, 4096);
    set(e, 0x011f_4400, 15);
    e.register(0x00aa_1460, |_, _| ret(0));
    let this = filled(e, 0x38);
    for at in [8, 0x14, 0x18, 0x1c, 0x20] {
        let held = member(e, mode);
        set(e, this + at, held);
    }
    let task = loader(e, mode);
    set(e, this + 0x24, task);
    this
}
fn names(e: &mut Engine, owns: u32) -> u32 {
    let map = map_for_cleanup(e);
    e.mem.set_u8(map + 16, owns as u8);
    let head = e.mem.u32(e.mem.u32(map + 8) + 4);
    let tail = e.mem.alloc(12);
    set(e, head, tail);
    for item in [head, tail] {
        let key = e.mem.alloc(8);
        set(e, item + 4, key);
    }
    set(e, map + 12, 2);
    map
}
fn record(e: &mut Engine, mode: u32) -> u32 {
    interlocked(e);
    let this = e.mem.alloc(0x40);
    let map = map_for_cleanup(e);
    for at in [0, 4, 8, 12] {
        e.mem.set_u32(this + 0x30 + at, e.mem.u32(map + at));
    }
    let held = member(e, mode);
    set(e, this + 0x2c, held);
    for i in 0..mode * 2 {
        let node = e.mem.alloc(12);
        let first = e.mem.u32(this + 0x20);
        set(e, node, first);
        if first == 0 {
            set(e, this + 0x24, node);
        } else {
            set(e, first + 4, node);
        }
        if i != 1 {
            let element = e.mem.alloc(16);
            set(e, node + 8, element);
        }
        set(e, this + 0x20, node);
        set(e, this + 0x28, i + 1);
    }
    e.register(0x00bd_8f90, |e, a| {
        set(e, a[0], 0x1234);
        ret(0)
    });
    e.register(0x00aa_4060, |e, a| {
        assert_eq!(e.mem.u32(a[1]), 0x1234);
        ret(0)
    });
    e.register(0x00b7_1300, |e, a| {
        for at in [0, 4, 8] {
            set(e, a[0] + at, 0);
        }
        ret(0)
    });
    this
}

#[test]
fn loader_lifetime() {
    Diff::new(entry!(0x00b6_0060, grass::load_model(Ptr)))
        .common()
        .goes_by_address(&[0x00af_4250])
        .setup(|e, _| vec![load_task(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_00c0,grass::describe_loader(Ptr,u32,u32) -> u32))
        .common()
        .setup(|e, _| vec![load_task(e), e.mem.alloc(31), 31])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0640,grass::new_loader(Ptr,u32) -> Ptr))
        .goes_by_address(&[0x00c3_ce60, 0x00c3_cee0, 0x00c3_cf60])
        .common()
        .inputs(&[Input::Of(&[0, 0x7130])])
        .setup(|e, c| vec![load_task(e), c.word(0)])
        .goes_by_address(&[0x00a6_6150])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_06f0, grass::destroy_loader(Ptr)))
        .common()
        .goes_by_address(&[0x0043_d090, 0x00c3_cea0])
        .setup(|e, _| vec![load_task(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0c90,grass::delete_loader(Ptr,u32) -> Ptr))
        .common()
        .goes_by_address(&[0x0043_d090, 0x00c3_cea0])
        .inputs(&[FLAGS])
        .setup(|e, c| vec![load_task(e), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0750,grass::first_object(Ptr,Ptr) -> Ptr))
        .common()
        .inputs(&[MODES, Input::Flag])
        .setup(|e, c| {
            let task = load_task(e);
            set(e, task + 0x258, c.word(0));
            if c.word(0) != 0 {
                let array = e.mem.alloc(8);
                set(e, task + 0x250, array);
                let object = member(e, c.word(1));
                set(e, array, object);
                set(e, array + 4, 0x7373);
            }
            vec![task, filled(e, 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn loader_references() {
    Diff::new(entry!(0x00b6_0280,grass::assign_loader(Ptr,u32) -> Ptr))
        .common()
        .inputs(&[MODES, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            interlocked(e);
            let slot = e.mem.alloc(4);
            let old = loader(e, c.word(0));
            set(e, slot, old);
            let new = match c.word(1) {
                3 => old,
                n => loader(e, n),
            };
            vec![slot, new]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0b10,grass::new_entry(Ptr) -> Ptr))
        .common()
        .inputs(&[MODES])
        .setup(|e, c| vec![entry_object(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0b50, grass::destroy_entry(Ptr)))
        .common()
        .inputs(&[MODES])
        .setup(|e, c| vec![entry_object(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0f30,grass::delete_entry(Ptr,u32) -> Ptr))
        .common()
        .goes_by_address(&[0x00aa_1460])
        .inputs(&[MODES, FLAGS])
        .setup(|e, c| vec![entry_object(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
}

#[test]
fn record_and_parameters() {
    Diff::new(entry!(0x00b6_00e0,grass::init_record(Ptr) -> Ptr))
        .common()
        .setup(|e, _| vec![filled(e, 28)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0100, grass::set_clamp(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 2, 3, 4, u32::MAX])])
        .setup(|e, c| vec![filled(e, 0x98), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0120, grass::set_ranges(f32, f32, f32, f32)))
        .common()
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0x8000_0000, 0x3300_0000, 0x7f80_0001, 0x3fff_ffff]),
            Input::Of(&[0x7100_0000, 0xc04d_0020, 0xff80_0000]),
        ])
        .setup(|e, c| {
            e.map(0x011f_9000, 4096);
            e.mem.write(0x011f_9ee0, &[0x6b; 16]);
            vec![c.word(0), 0x3f80_0001, 0xc04d_0021, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0170,grass::instance_limit() -> u32))
        .common()
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0,
            0x8000_0000,
            0x40bf_ffff,
            0xc0bb_0000,
            0x4f01_0021,
            0x7f80_0000,
            0x7f80_0001,
        ])])
        .setup(|e, c| {
            e.map(0x011f_d000, 4096);
            set(e, 0x011f_d890, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn streamed_texture() {
    Diff::new(entry!(0x00b6_0150, grass::link(Ptr, u32)))
        .with_shader_doubles()
        .setup(|e, _| {
            e.register(0x00b6_f460, |_, _| ret(0));
            vec![filled(e, 0x98), e.mem.alloc(32)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0160,grass::register(Ptr,u32) -> u32))
        .with_shader_doubles()
        .goes_by_address(&[0x00bc_3770])
        .inputs(&[Input::Of(&[0, 1, 0x100])])
        .setup(|e, c| {
            let answer = c.word(0);
            e.register_double(0x00bc_3770, move |_, _| ret(answer));
            vec![filled(e, 0x98), e.mem.alloc(32)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0210, grass::save(Ptr, u32)))
        .with_shader_doubles()
        .goes_by_address(&[0x00a8_15c0])
        .inputs(&[MODES])
        .setup(|e, c| {
            let stream = base_property::stream(e, 0)[1];
            e.register(0x00a6_4160, |_, _| ret(0));
            vec![grass_property(e, c.word(0)), stream]
        })
        .goes_by_address(&[0x00a6_4160])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0240, grass::post_link(Ptr, u32)))
        .with_shader_doubles()
        .goes_by_address(&[0x00a5_c6a0])
        .inputs(&[MODES, Input::Flag])
        .setup(|e, c| {
            let this = grass_property(e, c.word(0));
            set(e, this + 0x20, c.word(1) << 26);
            e.register(0x00a5_c6a0, |_, _| ret(0));
            e.register(0x00b5_5840, |e, a| {
                set(e, a[2], 0x9020);
                ret(1)
            });
            vec![this, e.mem.alloc(24)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0fc0, grass::load(Ptr, u32)))
        .with_shader_doubles()
        .goes_by_address(&[0x0040_37f0, 0x00aa_10f0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let text = if c.word(0) == 0 {
                0
            } else {
                let p = e.mem.alloc(12);
                e.mem.write(p, b"grass.dds\0");
                p
            };
            e.register(0x00b7_0260, |_, _| ret(0));
            e.register_double(0x00a6_4ce0, move |e, a| {
                set(e, a[1], text);
                ret(0)
            });
            e.register(0x0040_37f0, |e, a| {
                set(e, a[0], a[1]);
                ret(1)
            });
            e.register(0x00aa_10f0, |_, _| ret(0));
            vec![filled(e, 0x98), e.mem.alloc(24)]
        })
        .goes_by_address(&[0x00a6_4ce0])
        .run()
        .assert_same();
}

#[test]
fn property_lifetime() {
    Diff::new(entry!(0x00b6_0cb0,grass::construct(Ptr) -> Ptr))
        .tree()
        .inputs(&[MODES])
        .setup(|e, c| vec![grass_property(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0d80, grass::destroy(Ptr)))
        .tree()
        .inputs(&[MODES])
        .setup(|e, c| vec![grass_property(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1220,grass::delete(Ptr,u32) -> Ptr))
        .tree()
        .inputs(&[MODES, FLAGS])
        .setup(|e, c| vec![grass_property(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0f50,grass::create() -> u32))
        .tree()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            grass_property(e, 0);
            if c.word(0) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_and_clone() {
    Diff::new(entry!(0x00b6_0a50, grass::copy_members(Ptr, Ptr, u32)))
        .tree()
        .inputs(&[MODES, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let from = grass_property(e, c.word(0));
            let to = filled(e, 0x98);
            for at in [0x80, 0x84] {
                let old = match c.word(1) {
                    3 => e.mem.u32(from + at),
                    n => member(e, n),
                };
                set(e, to + at, old);
            }
            vec![from, to, e.mem.alloc(16)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0e80,grass::create_clone(Ptr,u32) -> u32))
        .tree()
        .inputs(&[MODES, Input::Flag])
        .setup(|e, c| {
            let from = grass_property(e, c.word(0));
            let context = e.tls() + 0x2b4;
            set(e, context, 7);
            if c.word(1) == 0 {
                e.map(0, 4096);
                e.register(0x00aa_13e0, |_, _| ret(0));
            } else {
                e.register(0x00aa_13e0, |e, a| {
                    let context = e.tls() + 0x2b4;
                    assert_eq!(e.mem.u32(context), 0x1c);
                    ret(filled(e, a[0]))
                });
            }
            vec![from, e.mem.alloc(16)]
        })
        .run()
        .assert_same();
}

#[test]
fn map_cleanup() {
    Diff::new(entry!(0x00b6_0360, grass::destroy_groups(Ptr)))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .setup(|e, _| vec![map_for_cleanup(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_03e0, grass::destroy_group_base(Ptr)))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .setup(|e, _| vec![map_for_cleanup(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0400, grass::destroy_name_base(Ptr)))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .setup(|e, _| vec![map_for_cleanup(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0420, grass::destroy_names(Ptr)))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![names(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_05a0,grass::delete_group_base(Ptr,u8) -> Ptr))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .inputs(&[FLAGS])
        .setup(|e, c| vec![map_for_cleanup(e), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_05e0,grass::delete_name_base(Ptr,u8) -> Ptr))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .inputs(&[FLAGS])
        .setup(|e, c| vec![map_for_cleanup(e), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0620,grass::delete_names(Ptr,u8) -> Ptr))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .inputs(&[Input::Flag, FLAGS])
        .setup(|e, c| vec![names(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0c70,grass::delete_groups(Ptr,u32) -> Ptr))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .inputs(&[FLAGS])
        .setup(|e, c| vec![map_for_cleanup(e), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1250, grass::destroy_record(Ptr)))
        .with_shader_doubles()
        .goes_by_address(FREE_MAP)
        .goes_by_address(&[0x00b7_1300])
        .inputs(&[MODES])
        .setup(|e, c| vec![record(e, c.word(0))])
        .run()
        .assert_same();
}

#[test]
fn static_caches() {
    Diff::new(entry!(0x00b6_1170,grass::groups() -> u32))
        .common()
        .goes_by_address(&[0x00aa_1070, 0x00ec_61c0, 0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            static_maps(e, c.word(0));
            e.mem.write(0x011f_9f08, &[0x6b; 44]);
            for guard in [0x011f_9f18, 0x011f_9f30] {
                set(e, guard, 0x9120 | c.word(0));
            }
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1890,grass::names() -> u32))
        .common()
        .goes_by_address(&[0x00aa_1070, 0x00ec_61c0, 0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            static_maps(e, c.word(0));
            e.mem.write(0x011f_9f08, &[0x6b; 44]);
            for guard in [0x011f_9f18, 0x011f_9f30] {
                set(e, guard, 0x9120 | c.word(0));
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn cache_values() {
    Diff::new(entry!(
        0x00b6_04b0,
        grass::set_name_item(Ptr, Ptr, u32, u32)
    ))
    .common()
    .goes_by_address(&[0x00aa_1070, 0x00ec_65a6])
    .inputs(&[Input::Flag, MODES, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        interlocked(e);
        let map = e.mem.alloc(20);
        e.mem.set_u8(map + 16, c.word(0) as u8);
        let old = member(e, c.word(1));
        let new = match c.word(2) {
            3 => old,
            n => member(e, n),
        };
        let item = e.mem.alloc(12);
        set(e, item + 8, old);
        let key = e.mem.alloc(8);
        e.mem.write(key, b"wheat\0");
        e.register(0x00aa_1070, |e, a| ret(filled(e, a[0])));
        e.register(0x00ec_65a6, |e, a| {
            let b = e.mem.bytes(a[2], a[1]);
            e.mem.write(a[0], &b);
            ret(0)
        });
        vec![map, item, key, new]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b6_1010, grass::set_entry(Ptr, u32, u32)))
        .common()
        .goes_by_address(&[0x0043_a010])
        .inputs(&[
            Input::Flag,
            MODES,
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[2, 3, 5]),
        ])
        .setup(|e, c| {
            interlocked(e);
            let map = e.mem.alloc(20);
            e.mem.set_u8(map + 16, c.word(0) as u8);
            let old = member(e, c.word(1));
            let new = match c.word(2) {
                3 => old,
                n => member(e, n),
            };
            shared_items(e, map, old);
            e.register(0x0043_a010, |e, _| ret(e.mem.alloc(12)));
            vec![map, c.word(3), new]
        })
        .run()
        .assert_same();
}

const GROUPS: u32 = 0x011f_9f08;
const NAMES: u32 = 0x011f_9f1c;

fn cache_world(e: &mut Engine, mode: u32) {
    static_maps(e, 1);
    e.map(0x011c_5000, 0x1000);
    set(e, 0x011c_5f84, mode & 1);
    e.register(0x0040_fbf0, |e, a| {
        set(e, a[0], 42);
        let count = e.mem.u32(a[0] + 4);
        set(e, a[0] + 4, count + 1);
        ret(0)
    });
    set(e, 0x011f_9ef4, 12);
    set(e, 0x011f_9ef8, 23);
    set(e, GROUPS + 16, 1);
    set(e, NAMES + 20, 1);
    let context = e.tls() + 0x2b4;
    set(e, context, 7);
    let record = record(e, 0);
    shared_items(e, GROUPS, record);
    shared_items(e, record + 0x30, 0x7210);
    let entry = entry_object(e, 2);
    let table = vtable(e, &[]);
    set(e, entry, table);
    set(e, entry + 4, 3);
    e.mem.set_u8(entry + 0x32, u8::from(mode == 3));
    shared_items(e, NAMES, entry);
    if mode == 0 || mode == 1 {
        for map in [GROUPS, NAMES] {
            let table = e.mem.u32(map + 8);
            set(e, table + 4, 0);
            set(e, map + 12, mode);
        }
    }
    for index in 0..if mode == 3 { 1 } else { 6 } {
        let node = e.mem.alloc(12);
        let list = record + 0x20;
        let tail = e.mem.u32(list + 4);
        if tail == 0 {
            set(e, list, node);
        } else {
            set(e, tail, node);
        }
        set(e, node + 4, tail);
        set(e, list + 4, node);
        set(e, list + 8, index + 1);
        if index == 1 {
            continue;
        }
        let element = e.mem.alloc(0x44);
        set(e, node + 8, element);
        set(e, element + 0x3c, if index == 2 { 99 } else { 31 });
        set(e, element + 0x40, if index == 4 { 17 } else { 73 });
        let keys = e.mem.alloc(8);
        set(e, keys, 5);
        set(e, keys + 4, 7);
        set(e, element + 0x18, keys);
        e.mem
            .set_u16(element + 0x12, if index == 3 { 0 } else { 2 });
    }
    e.register(0x00bd_8670, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 0x3c) != 31))
    });
    e.register(0x00e9_1fd0, |e, a| {
        let mut slot = e.mem.u32(a[0] + 8) + 4;
        while e.mem.u32(slot) != 0 {
            let item = e.mem.u32(slot);
            if e.mem.u32(item + 4) == a[1] {
                e.mem.set_u32(slot, e.mem.u32(item));
                let count = e.mem.u32(a[0] + 12);
                set(e, a[0] + 12, count - 1);
                return ret(1);
            }
            slot = item;
        }
        ret(0)
    });
    e.register(0x00aa_4060, |_, _| ret(0));
}

const CACHE_MODES: Input = Input::Of(&[0, 1, 2, 3]);
trait Cache {
    fn cache(self) -> Self;
}
impl Cache for Diff {
    fn cache(self) -> Self {
        self.with_shader_doubles()
            .family(&engine_typed::animation::ANIMATION)
            .family(&engine_typed::misc_arrays::MISC_ARRAYS)
            .family(&engine_typed::scene_node::SCENE_NODE)
            .goes_by_address(FREE_MAP)
            .goes_by_address(&[0x0040_fbf0, 0x00e9_1fd0, 0x00b7_1300])
    }
}

#[test]
fn nested_lookup() {
    Diff::new(entry!(0x00b6_17f0,grass::new_record(Ptr) -> Ptr))
        .with_shader_doubles()
        .goes_by_address(&[0x00aa_1070, 0x00ec_61c0])
        .setup(|e, _| {
            static_maps(e, 0);
            vec![filled(e, 0x40)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_17b0,grass::contains(u32, u32) -> bool))
        .cache()
        .inputs(&[Input::Of(&[3, 5]), Input::Of(&[2, 5, 7])])
        .setup(|e, c| {
            cache_world(e, 2);
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1940,grass::contains_object(u32, u32) -> bool))
        .cache()
        .inputs(&[Input::Of(&[3, 5]), Input::Of(&[2, 5, 7])])
        .setup(|e, c| {
            cache_world(e, 2);
            let object = filled(e, 8);
            set(e, object + 4, c.word(0));
            vec![object, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_cells_and_keys() {
    Diff::new(entry!(0x00b6_1370, grass::remove_key(u32)))
        .cache()
        .inputs(&[CACHE_MODES, Input::Of(&[3, 5])])
        .setup(|e, c| {
            cache_world(e, c.word(0));
            vec![c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_1570, grass::remove_cell(u32, u32)))
        .cache()
        .inputs(&[CACHE_MODES, Input::Of(&[31, 41])])
        .setup(|e, c| {
            cache_world(e, c.word(0));
            vec![c.word(1), 73]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_records_and_models() {
    Diff::new(entry!(0x00b6_2970, grass::clear_records()))
        .cache()
        .inputs(&[CACHE_MODES])
        .setup(|e, c| {
            cache_world(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_2a20, grass::clear_caches()))
        .cache()
        .inputs(&[CACHE_MODES])
        .setup(|e, c| {
            cache_world(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}
