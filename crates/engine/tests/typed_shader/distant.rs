//! Distant lighting, the group and texture references, and their maps.
use super::{
    bs_shader::{counted, interlocked},
    ret, set,
    tree_property::{property, Property},
    Common,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::distant;

fn distant_property(e: &mut Engine, mode: u32) -> u32 {
    let this = property(e, mode);
    let texture = if mode == 0 { 0 } else { counted(e, mode) };
    set(e, this + 0x80, texture);
    set(e, this + 0x84, 0x8967_4523);
    set(e, this + 0x88, 0xabc0_50bb);
    this
}

fn parameters(e: &mut Engine, mode: u32) -> u32 {
    interlocked(e);
    e.map(0x011f_4000, 4096);
    set(e, 0x011f_4400, 21);
    e.register(0x00aa_1460, |_, _| ret(0));
    let this = e.mem.alloc(0x34);
    e.mem.write(this, &[0x6b; 0x34]);
    for offset in [8, 0x18, 0x1c, 0x20, 0x24] {
        let member = if mode == 0 { 0 } else { counted(e, mode) };
        set(e, this + offset, member);
    }
    this
}

fn list(e: &mut Engine, size: u32) -> u32 {
    e.register(0x00aa_3e40, |e, a| {
        let item = e.mem.alloc(a[1]);
        e.mem.write(item, &[0x6b; 12]);
        ret(item)
    });
    e.register(0x00aa_4060, |e, a| {
        assert_eq!(e.mem.u32(a[1] + 8), 0);
        ret(0)
    });
    let list = e.mem.alloc(12);
    let mut tail = 0;
    for index in 0..size {
        let node = e.mem.alloc(12);
        set(e, if tail == 0 { list } else { tail }, node);
        set(e, node + 4, tail);
        set(e, node + 8, 0x7430 + index);
        tail = node;
    }
    set(e, list + 4, tail);
    set(e, list + 8, size);
    list
}

pub(super) fn static_maps(e: &mut Engine, guard: u32) {
    e.map(0x011f_9000, 4096);
    e.mem.write(0x011f_965c, &[0x6b; 0x28]);
    for slot in [0x011f_966c, 0x011f_9680] {
        set(e, slot, 0x5340 | guard);
    }
    e.register(0x00aa_1070, |e, a| {
        let table = e.mem.alloc(a[0]);
        e.mem.write(table, &vec![0xa9; a[0] as usize]);
        ret(table)
    });
    e.register(0x00ec_61c0, |e, a| {
        e.mem.write(a[0], &vec![0; a[2] as usize]);
        ret(a[0])
    });
    e.register(0x00ec_658f, |_, _| ret(0));
}

pub(super) fn map_for_cleanup(e: &mut Engine) -> u32 {
    let map = e.mem.alloc(20);
    let table = e.mem.alloc(12);
    set(e, map + 4, 3);
    set(e, map + 8, table);
    set(e, map + 12, 1);
    let item = e.mem.alloc(12);
    set(e, table + 4, item);
    e.register(0x00b6_01a0, |e, a| {
        let table = e.mem.u32(a[0] + 8);
        set(e, table + 4, 0);
        set(e, a[0] + 12, 0);
        ret(0)
    });
    e.register(0x00aa_10f0, |_, _| ret(0));
    e.register(0x00aa_4060, |_, _| ret(0));
    map
}

pub(super) fn shared_items(e: &mut Engine, map: u32, old: u32) {
    const HASH: u32 = 0x00ff_2500;
    let vt = e.mem.alloc(24);
    for slot in [4, 8, 12, 20] {
        set(e, vt + slot, HASH + slot);
    }
    e.register(HASH + 4, |_, a| ret(a[1] & 1));
    e.register(HASH + 8, |_, a| ret(u32::from(a[1] == a[2])));
    e.register(HASH + 12, |e, a| {
        set(e, a[1] + 4, a[2]);
        set(e, a[1] + 8, a[3]);
        ret(0)
    });
    e.register(HASH + 20, |e, _| ret(e.mem.alloc(12)));
    let table = e.mem.alloc(8);
    let first = e.mem.alloc(12);
    let last = e.mem.alloc(12);
    set(e, first, last);
    set(e, first + 4, 7);
    set(e, last + 4, 5);
    set(e, last + 8, old);
    set(e, table + 4, first);
    set(e, map, vt);
    set(e, map + 4, 2);
    set(e, map + 8, table);
    set(e, map + 12, 2);
}

#[test]
fn clamp_modes_and_hidden_bit() {
    Diff::new(entry!(0x00b5_7e80, distant::set_clamp_d3d(Ptr, u32)))
        .with_shader_doubles()
        .inputs(&[Input::Of(&[0, 2, 3, 4, u32::MAX])])
        .setup(|e, c| vec![distant_property(e, 1), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_7fe0, distant::set_clamp(Ptr, u32)))
        .with_shader_doubles()
        .inputs(&[Input::Of(&[0, 2, 3, 4, u32::MAX])])
        .setup(|e, c| vec![distant_property(e, 1), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_8070,distant::set_hidden(u8) -> u8))
        .with_shader_doubles()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x80])])
        .setup(|e, c| {
            e.map(0x011f_9000, 4096);
            let object = e.mem.alloc(0x34);
            set(e, 0x011f_9644, object);
            set(e, object + 0x30, 0xf7ac_32b0 | c.word(0));
            vec![c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn lighting_lifetime() {
    Diff::new(entry!(0x00b5_7f90,distant::construct(Ptr) -> Ptr))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![distant_property(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_7ff0, distant::destroy(Ptr)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![distant_property(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_8090,distant::base_texture(Ptr) -> u32))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![distant_property(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_8110,distant::delete(Ptr,u8) -> Ptr))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 0xff])])
        .setup(|e, c| vec![distant_property(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_81c0, distant::destroy_parameters(Ptr)))
        .with_shader_doubles()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![parameters(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_84c0,distant::delete_parameters(Ptr,u8) -> Ptr))
        .with_shader_doubles()
        .goes_by_address(&[0x00aa_1460])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 0xff])])
        .setup(|e, c| vec![parameters(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
}

#[test]
fn clone_lighting() {
    Diff::new(entry!(0x00b5_8140, distant::copy_members(Ptr, Ptr, u32)))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let this = distant_property(e, c.word(0));
            let other = e.mem.alloc(0x8c);
            e.mem.write(other, &[0x92; 0x8c]);
            let old = match c.word(1) {
                0 => 0,
                3 => e.mem.u32(this + 0x80),
                n => counted(e, n),
            };
            set(e, other + 0x80, old);
            vec![this, other, e.mem.alloc(16)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_8420,distant::create_clone(Ptr,u32) -> Ptr))
        .tree()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .expect_stops(|c| c.word(1) == 0)
        .setup(|e, c| {
            let this = distant_property(e, c.word(0));
            if c.word(1) == 0 {
                e.register(0x00aa_13e0, |_, _| ret(0));
            }
            vec![this, e.mem.alloc(16)]
        })
        .run()
        .assert_same();
}

#[test]
fn list_links_and_cleanup() {
    Diff::new(entry!(0x00b5_7e70, distant::init_list(Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let list = list(e, c.word(0));
            vec![list]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_8530, distant::clear(Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let list = list(e, c.word(0));
            vec![list]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_84e0, distant::append(Ptr, Ptr)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let list = list(e, c.word(0));
            let element = e.mem.alloc(4);
            set(e, element, 0x1023_5476);
            vec![list, element]
        })
        .run()
        .assert_same();
}

#[test]
fn static_map_lifetime() {
    Diff::new(entry!(0x00b5_85c0,distant::group_map() -> u32))
        .common()
        .goes_by_address(&[0x00aa_1070, 0x00ec_61c0, 0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            static_maps(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_8670,distant::shared_map() -> u32))
        .common()
        .goes_by_address(&[0x00aa_1070, 0x00ec_61c0, 0x00ec_658f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            static_maps(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_80a0, distant::destroy_map(Ptr)))
        .common()
        .goes_by_address(&[0x00aa_10f0, 0x00b6_01a0])
        .setup(|e, _| vec![map_for_cleanup(e)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_8400,distant::delete_map(Ptr,u8) -> Ptr))
        .common()
        .goes_by_address(&[0x00aa_10f0, 0x00b6_01a0])
        .inputs(&[Input::Of(&[0, 1, 2, 0xff])])
        .setup(|e, c| vec![map_for_cleanup(e), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn shared_map_lookup_and_assignment() {
    Diff::new(entry!(0x00b5_82b0, distant::set_shared(Ptr, u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[2, 3, 5]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| {
            interlocked(e);
            let map = e.mem.alloc(16);
            let old = if c.word(1) == 0 {
                0
            } else {
                counted(e, c.word(1))
            };
            shared_items(e, map, old);
            let value = match c.word(2) {
                0 => 0,
                3 => old,
                n => counted(e, n),
            };
            vec![map, c.word(0), value]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_8720,distant::has_shared(u32) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 2, 3, 5, 7])])
        .setup(|e, c| {
            interlocked(e);
            static_maps(e, 1);
            let value = counted(e, 2);
            shared_items(e, 0x011f_9670, value);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}
