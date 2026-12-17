//! Differential tests for all 27 `NiObjectNET` functions (`00a5b870`..`00a5ca80`).

use super::math_world::{object_viewer_doubles, sync_doubles};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{layout::NiObjectNET, object_net, NIMAIN};
use engine_typed::shader::layout::NiTArray;

const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NI_OBJECT_NET_RTTI: u32 = 0x011f_4304;
const VERT_WEIGHTS_EXTRA_DATA_RTTI: u32 = 0x011f_5b78;
const EXTRA_DATA_TEXT: u32 = 0x0109_b224;
const EXTRA_DATA_NAME_FORMAT: u32 = 0x0109_b230;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;

const ALLOCATE: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMCPY: u32 = 0x00ec_44d0;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const STRSTR: u32 = 0x00ec_7750;
const STRNCPY_S: u32 = 0x00a5_74b0;
const STRCAT_S: u32 = 0x00ec_6bd2;
const STRCPY_S: u32 = 0x00ec_65a6;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const NAME_ADDRESS: u32 = 0x00a6_2660;
const LINK_STUB: u32 = 0x00a8_9af0;
const CLEAR_WORD_AT_8: u32 = 0x00aa_0fe0;
const USHORT_ARRAY_GROW: u32 = 0x00a5_b790;
const STREAM_LOAD_FIXED: u32 = 0x00a6_4df0;
const STREAM_LOAD_CSTR: u32 = 0x00a6_4ea0;
const STREAM_READ_MULTI: u32 = 0x00a6_4670;
const STREAM_READ_LINK: u32 = 0x00a6_45b0;
const STREAM_GET_OBJ: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const STREAM_SAVE_FIXED: u32 = 0x00a6_41f0;
const CONTROLLER_CHAIN_LEN: u32 = 0x00a6_cd00;
const CONTROLLER_HEAD_ASSIGN: u32 = 0x00a5_f860;
const CONTROLLER_NEXT_ASSIGN: u32 = 0x00a6_7260;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

const NI_OBJECT_RTTI: u32 = 0x011f_4418;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const FAKE_DELETE_THIS: u32 = 0x00ff_2a00;
const FAKE_GET_RTTI: u32 = 0x00ff_2a04;
const FAKE_CREATE_CLONE: u32 = 0x00ff_2a08;
const FAKE_REG_STREAM: u32 = 0x00ff_2a0c;
const FAKE_IS_EQUAL: u32 = 0x00ff_2a10;
const FAKE_PROC_CLONE: u32 = 0x00ff_2a14;
const FAKE_EXTRA_STREAMABLE: u32 = 0x00ff_2a18;
const FAKE_EXTRA_CLONEABLE: u32 = 0x00ff_2a1c;
const FAKE_CTRL_SAVEABLE: u32 = 0x00ff_2a20;
const FAKE_STREAM_REG_STR: u32 = 0x00ff_2a24;
const FAKE_STREAM_SAVE_LINK: u32 = 0x00ff_2a28;
const FAKE_WRITE: u32 = 0x00ff_2a2c;

fn init_world(e: &mut Engine) -> u32 {
    sync_doubles(e);
    e.map(0x0109_b000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(EMPTY_FIXED_STRING, 0);
    e.mem.set_u32(REF_OBJECT_COUNT, 10);
    e.mem.set_u32(NI_OBJECT_RTTI, 0x5151_0000);
    e.mem.set_u32(NI_OBJECT_NET_RTTI, 0x5151_0001);
    e.mem.write(EXTRA_DATA_TEXT, b"ExtraData\0");
    e.mem.write(EXTRA_DATA_NAME_FORMAT, b"ED%03d\0");
    e.register(ALLOCATE, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(FREE, |_, _| Ret::default());
    e.register(SIZED_DELETE, |_, _| Ret::default());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(MEMCPY, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        a[0].into_ret()
    });
    e.register(NAME_ADDRESS, |_, a| a[0].wrapping_add(8).into_ret());
    e.register(LINK_STUB, |_, _| Ret::default());
    e.register(CLEAR_WORD_AT_8, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        Ret::default()
    });
    0
}

fn make_process_map(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x20);
    e.mem.set_u32(vt + 0x04, 0x00ff_2a30);
    e.mem.set_u32(vt + 0x08, 0x00ff_2a34);
    e.mem.set_u32(vt + 0x0c, 0x00ff_2a38);
    e.mem.set_u32(vt + 0x14, 0x00ff_2a3c);
    e.register(0x00ff_2a30, |_, _| 0u32.into_ret());
    e.register(0x00ff_2a34, |_, a| u32::from(a[1] == a[2]).into_ret());
    e.register(0x00ff_2a38, |_, _| Ret::default());
    e.register(0x00ff_2a3c, |e, _| e.mem.alloc(0xc).into_ret());
    let map = e.mem.alloc(0x10);
    let table = e.mem.alloc(0x10);
    e.mem.set_u32(map, vt);
    e.mem.set_u32(map + 4, 4);
    e.mem.set_u32(map + 8, table);
    map
}

fn make_extra(e: &mut Engine, vt: u32, name_handle: u32, refcount: u32) -> u32 {
    let x = e.mem.alloc(0x10);
    e.mem.set_u32(x, vt);
    e.mem.set_u32(x + 4, refcount);
    e.mem.set_u32(x + 8, name_handle);
    x
}

fn make_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0xb8);
    e.mem.set_u32(vt + 0x04, FAKE_DELETE_THIS);
    e.mem.set_u32(vt + 0x08, FAKE_GET_RTTI);
    e.mem.set_u32(vt + 0x48, FAKE_CREATE_CLONE);
    e.mem.set_u32(vt + 0x54, FAKE_REG_STREAM);
    e.mem.set_u32(vt + 0x5c, FAKE_IS_EQUAL);
    e.mem.set_u32(vt + 0x68, FAKE_PROC_CLONE);
    e.mem.set_u32(vt + 0x8c, FAKE_EXTRA_STREAMABLE);
    e.mem.set_u32(vt + 0x90, FAKE_EXTRA_CLONEABLE);
    e.mem.set_u32(vt + 0xac, FAKE_CTRL_SAVEABLE);
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_PROC_CLONE, |_, _| Ret::default());
    e.register(FAKE_REG_STREAM, |_, _| 1u32.into_ret());
    e.register(FAKE_CREATE_CLONE, |_, a| (a[0] + 0x40).into_ret());
    e.register(FAKE_EXTRA_STREAMABLE, |_, _| 1u32.into_ret());
    e.register(FAKE_EXTRA_CLONEABLE, |_, _| 1u32.into_ret());
    e.register(FAKE_CTRL_SAVEABLE, |_, _| 1u32.into_ret());
    e.register(FAKE_IS_EQUAL, |_, _| 1u32.into_ret());
    vt
}

fn seed_extras(e: &mut Engine, obj: u32, items: &[u32], cap: u16) {
    let base = e.mem.alloc((cap.max(1) as u32) * 4);
    for (i, &it) in items.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, it);
    }
    e.mem.set_u32(obj + 0x10, base);
    e.mem.set_u16(obj + 0x14, items.len() as u16);
    e.mem.set_u16(obj + 0x16, cap);
}

#[test]
fn object_net_ushort_array_set_at_and_basic_methods() {
    Diff::new(entry!(
        0x00a5_b870,
        object_net::ushort_array_set_at(Ptr<NiTArray>, u32, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Of(&[0, 7])])
    .setup(|e, c| {
        let arr = e.mem.alloc(0x10);
        let base = e.mem.alloc(0x10);
        e.mem.set_u16(base, 0);
        e.mem.set_u16(base + 2, 5);
        e.mem.set_u32(arr + 4, base);
        e.mem.set_u16(arr + 8, 8);
        e.mem.set_u16(arr + 0xa, 2);
        e.mem.set_u16(arr + 0xc, 1);
        let val = e.mem.alloc(4);
        e.mem.set_u16(val, c.word(1) as u16);
        vec![arr, c.word(0), val]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_b8f0,
        object_net::process_clone(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let pmap = make_process_map(e);
        let cloning = e.mem.alloc(0x10);
        e.mem.set_u32(cloning + 4, pmap);
        let obj = e.mem.alloc(0x18);
        let x = make_extra(e, vt, 0x100, 1);
        let ctrl = e.mem.alloc(0x38);
        e.mem.set_u32(ctrl, vt);
        if c.word(0) != 0 {
            seed_extras(e, obj, &[0, x], 2);
            e.mem.set_u32(obj + 0xc, ctrl);
        }
        vec![obj, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_b950,
        object_net::set_name(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = init_world(e);
        let s1 = e.mem.alloc(0x10) + 8;
        let s2 = e.mem.alloc(0x10) + 8;
        e.mem.set_u32(s1 - 8, 2);
        e.mem.set_u32(s2 - 8, 3);
        let pick = |i| match i {
            0 => empty,
            1 => s1,
            _ => s2,
        };
        let obj = e.mem.alloc(0x18);
        e.mem.set_u32(obj + 8, pick(c.word(0)));
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, pick(c.word(1)));
        vec![obj, slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_c230, object_net::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[])
        .setup(|_, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn object_net_extra_data_operations() {
    Diff::new(entry!(
        0x00a5_b990,
        object_net::remove_extra_data_at(Ptr<NiObjectNET>, u16)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let obj = e.mem.alloc(0x18);
        let x0 = make_extra(e, vt, 0x100, 1);
        let x1 = make_extra(e, vt, 0x200, 2);
        seed_extras(e, obj, &[x0, 0, x1], 4);
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_ba40,
        object_net::insert_extra_data(Ptr<NiObjectNET>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ALLOCATE, FREE, MEMCPY, NAME_ADDRESS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let obj = e.mem.alloc(0x18);
        let x1 = make_extra(e, vt, 0x2000, 2);
        let x2 = make_extra(e, vt, 0x4000, 2);
        let extra = match c.word(0) {
            0 => 0,
            1 => make_extra(e, vt, 0x3000, 1), // cap 0 -> fresh 1-slot alloc
            2 => {
                seed_extras(e, obj, &[x1, x2], 2); // full -> grow + insert middle
                make_extra(e, vt, 0x3000, 1)
            }
            3 => {
                seed_extras(e, obj, &[x1, x2], 4); // room -> insert at front
                make_extra(e, vt, 0x1000, 1)
            }
            4 => {
                seed_extras(e, obj, &[x1, x2], 4); // duplicate -> remove and false
                make_extra(e, vt, 0x2000, 1)
            }
            _ => {
                seed_extras(e, obj, &[x1, x2], 4); // insert at end
                make_extra(e, vt, 0x5000, 1)
            }
        };
        vec![obj, extra]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_bba0,
        object_net::set_extra_data_size(Ptr<NiObjectNET>, u16) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ALLOCATE, FREE, MEMCPY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 4]), Input::Of(&[0, 2])])
    .setup(|e, c| {
        let _ = init_world(e);
        let obj = e.mem.alloc(0x18);
        if c.word(1) != 0 {
            seed_extras(e, obj, &[0x1111, 0x2222], 2);
        }
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_bc40,
        object_net::add_extra_data(Ptr<NiObjectNET>, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ALLOCATE, FREE, MEMCPY, NAME_ADDRESS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let empty = init_world(e);
        let vt = make_vtable(e);
        let s1 = e.mem.alloc(0x10) + 8;
        let s2 = e.mem.alloc(0x10) + 8;
        e.mem.set_u32(s1 - 8, 2);
        e.mem.set_u32(s2 - 8, 2);
        let obj = e.mem.alloc(0x18);
        let name_slot = e.mem.alloc(4);
        let (name_val, extra) = match c.word(0) {
            0 => (empty, make_extra(e, vt, empty, 1)),
            1 => (s1, 0),
            2 => (s1, make_extra(e, vt, empty, 1)),
            3 => (s1, make_extra(e, vt, s1, 1)),
            _ => (s1, make_extra(e, vt, s2, 1)),
        };
        e.mem.set_u32(name_slot, name_val);
        vec![obj, name_slot, extra]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_bca0,
        object_net::add_extra_data_unnamed(Ptr<NiObjectNET>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        ALLOCATE,
        FREE,
        MEMCPY,
        NAME_ADDRESS,
        STRCAT_S,
        FIXED_STRING_CONSTRUCT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let empty = init_world(e);
        let vt = make_vtable(e);
        let cls_name = e.mem.alloc(0x20);
        match c.word(0) {
            2 => e.mem.write(cls_name, b"\0"),
            3 => e.mem.write(cls_name, b"NiStringExtraData\0"),
            _ => e.mem.write(cls_name, b"PlainClass\0"),
        }
        let rtti = e.mem.alloc(8);
        e.mem.set_u32(rtti, cls_name);
        e.register_double(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
        e.register(NI_SPRINTF, |e, a| {
            e.mem.write(a[0], b"ED000\0");
            5u32.into_ret()
        });
        e.register(STRSTR, |e, a| {
            let hay = e.mem.cstr(a[0]);
            let needle = e.mem.cstr(a[1]);
            let pos = hay
                .windows(needle.len())
                .position(|w| w == needle)
                .map(|p| a[0] + p as u32)
                .unwrap_or(0);
            pos.into_ret()
        });
        e.register(STRNCPY_S, |e, a| {
            for i in 0..a[3] {
                let b = e.mem.u8(a[2] + i);
                e.mem.set_u8(a[0] + i, b);
            }
            e.mem.set_u8(a[0] + a[3], 0);
            0u32.into_ret()
        });
        e.register(STRCAT_S, |_, _| 0u32.into_ret());
        let interned = e.mem.alloc(0x10) + 8;
        e.mem.set_u32(interned - 8, 2);
        e.register_double(FIXED_STRING_CONSTRUCT, move |e, a| {
            e.mem.set_u32(a[0], interned);
            a[0].into_ret()
        });
        let obj = e.mem.alloc(0x18);
        let extra = match c.word(0) {
            0 => 0,
            1 => make_extra(e, vt, interned, 1),
            _ => make_extra(e, vt, 0, 1),
        };
        let _ = empty;
        vec![obj, extra]
    })
    .run()
    .assert_same();
}

#[test]
fn object_net_removals_and_controllers() {
    Diff::new(entry!(
        0x00a5_be90,
        object_net::remove_extra_data(Ptr<NiObjectNET>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NAME_ADDRESS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let empty = init_world(e);
        let vt = make_vtable(e);
        let obj = e.mem.alloc(0x18);
        let x1 = make_extra(e, vt, 0x1000, 2);
        let x2 = make_extra(e, vt, 0x2000, 1);
        let x3 = make_extra(e, vt, 0x3000, 2);
        if c.word(0) != 0 {
            seed_extras(e, obj, &[x1, x2, x3], 4);
        }
        let slot = e.mem.alloc(4);
        let key = match c.word(0) {
            1 => empty,
            2 => 0x1000,
            3 => 0x2000,
            4 => 0x3000,
            _ => 0x2500,
        };
        e.mem.set_u32(slot, key);
        vec![obj, slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_bf50,
        object_net::remove_extra_data_at_checked(Ptr<NiObjectNET>, u16) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let obj = e.mem.alloc(0x18);
        let x0 = make_extra(e, vt, 0x1000, 1);
        seed_extras(e, obj, &[x0], 2);
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_bfa0,
        object_net::remove_all_extra_data(Ptr<NiObjectNET>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let obj = e.mem.alloc(0x18);
        if c.word(0) != 0 {
            let x0 = make_extra(e, vt, 0x1000, 1);
            let x1 = make_extra(e, vt, 0x2000, 2);
            seed_extras(e, obj, &[x0, x1], 2);
        }
        vec![obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c050,
        object_net::remove_all_controllers(Ptr<NiObjectNET>)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let obj = e.mem.alloc(0x18);
        if c.word(0) != 0 {
            let ctrl = e.mem.alloc(0x38);
            e.mem.set_u32(ctrl, vt);
            e.mem.set_u32(ctrl + 4, c.word(0));
            e.mem.set_u32(obj + 0xc, ctrl);
        }
        vec![obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c400,
        object_net::prepend_controller(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let obj = e.mem.alloc(0x18);
        let old = e.mem.alloc(0x38);
        let new = e.mem.alloc(0x38);
        e.mem.set_u32(old, vt);
        e.mem.set_u32(old + 4, 1);
        e.mem.set_u32(new, vt);
        e.mem.set_u32(new + 4, 1);
        if c.word(0) == 2 {
            e.mem.set_u32(obj + 0xc, old);
        }
        vec![obj, if c.word(0) == 0 { 0 } else { new }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c480,
        object_net::remove_controller(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CONTROLLER_HEAD_ASSIGN, NI_POINTER_DESTRUCT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        e.register(CONTROLLER_HEAD_ASSIGN, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register(CONTROLLER_NEXT_ASSIGN, |e, a| {
            e.mem.set_u32(a[0] + 0x30, a[1]);
            Ret::default()
        });
        e.register(NI_POINTER_DESTRUCT, |_, _| Ret::default());
        let obj = e.mem.alloc(0x18);
        let c1 = e.mem.alloc(0x38);
        let c2 = e.mem.alloc(0x38);
        let c3 = e.mem.alloc(0x38);
        let other = e.mem.alloc(0x38);
        for ctrl in [c1, c2, c3, other] {
            e.mem.set_u32(ctrl, vt);
            e.mem.set_u32(ctrl + 4, 1);
        }
        e.mem.set_u32(c1 + 0x30, c2);
        e.mem.set_u32(c2 + 0x30, c3);
        let target = match c.word(0) {
            0 => 0,
            1 => c1, // empty head
            2 => {
                e.mem.set_u32(obj + 0xc, c1);
                c1
            }
            3 => {
                e.mem.set_u32(obj + 0xc, c1);
                c2
            }
            4 => {
                e.mem.set_u32(obj + 0xc, c1);
                c3
            }
            _ => {
                e.mem.set_u32(obj + 0xc, c1);
                other
            }
        };
        vec![obj, target]
    })
    .run()
    .assert_same();
}

#[test]
fn object_net_streaming_lifecycle_and_cloning() {
    Diff::new(entry!(
        0x00a5_c080,
        object_net::load_binary(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x0500_000a, 0x0500_000b, 0x1401_0001])])
    .setup(|e, c| {
        let _ = init_world(e);
        e.register(STREAM_LOAD_FIXED, |_, _| Ret::default());
        e.register(STREAM_LOAD_CSTR, |_, _| Ret::default());
        e.register(STREAM_READ_MULTI, |_, _| Ret::default());
        e.register(STREAM_READ_LINK, |_, _| Ret::default());
        e.register(0x00a6_34e0, |_, _| 0u32.into_ret());
        e.register(0x00ff_2a44, |e, a| {
            e.mem.set_u32(a[1], 0);
            a[2].into_ret()
        });
        e.register(0x00ff_2a48, |_, _| Ret::default());
        let vt = e.mem.alloc(0x90);
        e.mem.set_u32(vt + 0x84, 0x00ff_2a48);
        let obj = e.mem.alloc(0x18);
        e.mem.set_u32(obj, vt);
        let stream = e.mem.alloc(0x260);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input + 4, 0);
        e.mem.set_u32(input + 8, 0x00ff_2a44);
        e.mem.set_u32(stream + 0xd8, c.word(0));
        e.mem.set_u32(stream + 0x24c, input);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c0e0,
        object_net::link_object(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LINK_STUB, ALLOCATE, FREE, MEMCPY, NAME_ADDRESS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x0500_000a, 0x0500_000b])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let x1 = make_extra(e, vt, 0x100, 1);
        let x2 = make_extra(e, vt, 0x200, 1);
        let ctrl = e.mem.alloc(0x38);
        e.mem.set_u32(ctrl, vt);
        e.mem.set_u32(ctrl + 4, 1);
        e.register(STREAM_GET_COUNT, |_, _| 2u32.into_ret());
        let step = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let st = step.clone();
        e.register_double(STREAM_GET_OBJ, move |_, _| {
            let n = st.get();
            st.set(n + 1);
            match n {
                0 => x1,
                1 => x2,
                _ => ctrl,
            }
            .into_ret()
        });
        let obj = e.mem.alloc(0x18);
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 0xd8, c.word(0));
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c180,
        object_net::register_streamables(Ptr<NiObjectNET>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let mode = c.word(0);
        let svt = e.mem.alloc(0x40);
        e.mem.set_u32(svt + 0x20, FAKE_STREAM_REG_STR);
        e.mem.set_u32(svt + 0x24, 0x00ff_2a40);
        e.register_double(0x00ff_2a40, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(FAKE_STREAM_REG_STR, move |_, _| {
            u32::from(mode == 2).into_ret()
        });
        let obj = e.mem.alloc(0x18);
        let x1 = make_extra(e, vt, 0x100, 1);
        let x2 = make_extra(e, vt, 0x200, 1);
        e.register_double(FAKE_EXTRA_STREAMABLE, move |_, a| {
            u32::from(a[0] == x1).into_ret()
        });
        seed_extras(e, obj, &[0, x1, x2], 3);
        let ctrl = e.mem.alloc(0x38);
        e.mem.set_u32(ctrl, vt);
        e.mem.set_u32(obj + 0xc, ctrl);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, svt);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c200,
        object_net::construct(Ptr<NiObjectNET>) -> Ptr<NiObjectNET>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let _ = init_world(e);
        let obj = e.mem.alloc(0x18);
        vec![obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_c240, object_net::destruct(Ptr<NiObjectNET>)))
        .family(&NIMAIN)
        .goes_by_address(&[FREE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let empty = init_world(e);
            let vt = make_vtable(e);
            let obj = e.mem.alloc(0x18);
            let live = e.mem.alloc(0x10) + 8;
            e.mem.set_u32(live - 8, 2);
            e.mem
                .set_u32(obj + 8, if c.word(0) == 0 { empty } else { live });
            if c.word(0) != 0 {
                let x = make_extra(e, vt, 0x100, 1);
                seed_extras(e, obj, &[x], 1);
                let ctrl = e.mem.alloc(0x38);
                e.mem.set_u32(ctrl, vt);
                e.mem.set_u32(ctrl + 4, 1);
                e.mem.set_u32(obj + 0xc, ctrl);
            }
            vec![obj]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_c290,
        object_net::copy_members(Ptr<NiObjectNET>, Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        CLONE_MAP_SET_AT,
        ALLOCATE,
        FREE,
        MEMCPY,
        NAME_ADDRESS,
        STRCPY_S,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let empty = init_world(e);
        let vt = make_vtable(e);
        e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
        e.register(STRCPY_S, |e, a| {
            let s = e.mem.cstr(a[2]);
            e.mem.write(a[0], &s);
            e.mem.set_u8(a[0] + s.len() as u32, 0);
            0u32.into_ret()
        });
        let created = e.mem.alloc(0x10) + 8;
        e.mem.set_u32(created - 8, 2);
        e.register_double(FIXED_STRING_CREATE, move |_, _| created.into_ret());
        let name = e.mem.alloc(0x18) + 8;
        e.mem.set_u32(name - 8, 3);
        e.mem.write(name, b"Root\0");
        let this = e.mem.alloc(0x18);
        let clone = e.mem.alloc(0x18);
        e.mem
            .set_u32(this + 8, if c.word(0) == 3 { 0 } else { name });
        e.mem.set_u32(clone + 8, empty);
        let x1 = make_extra(e, vt, 0x100, 1);
        let cloned_x1 = make_extra(e, vt, 0x100, 1);
        seed_extras(e, this, &[0, x1], 2);
        let ctrl = e.mem.alloc(0x38);
        e.mem.set_u32(ctrl, vt);
        e.mem.set_u32(ctrl + 4, 2);
        e.mem.set_u32(this + 0xc, ctrl);
        let cloned_ctrl = e.mem.alloc(0x38);
        e.mem.set_u32(cloned_ctrl, vt);
        e.mem.set_u32(cloned_ctrl + 4, 1);
        e.register_double(FAKE_CREATE_CLONE, move |_, a| {
            if a[0] == x1 { cloned_x1 } else { cloned_ctrl }.into_ret()
        });
        let proc = e.mem.alloc(0x10);
        e.mem.set_u32(proc, 0x6666_0000);
        let copy_type = match c.word(0) {
            0 => 0,
            1 => 1,
            _ => 2,
        };
        e.mem.set_u32(proc + 8, copy_type);
        e.mem.set_u8(proc + 0xc, b'_');
        vec![this, clone, proc]
    })
    .run()
    .assert_same();
}

#[test]
fn object_net_save_postlink_destructors_equality_and_viewer() {
    Diff::new(entry!(
        0x00a5_c5b0,
        object_net::save_binary(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LINK_STUB])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        e.register(STREAM_SAVE_FIXED, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        e.register(FAKE_STREAM_SAVE_LINK, |_, _| Ret::default());
        let svt = e.mem.alloc(0x40);
        e.mem.set_u32(svt + 0x30, FAKE_STREAM_SAVE_LINK);
        let stream = e.mem.alloc(0x260);
        let out = e.mem.alloc(0x10);
        e.mem.set_u32(out + 4, 8);
        e.mem.set_u32(out + 0xc, FAKE_WRITE);
        e.mem.set_u32(stream, svt);
        e.mem.set_u32(stream + 0x250, out);

        let obj = e.mem.alloc(0x18);
        let x1 = make_extra(e, vt, 0x100, 1);
        let x2 = make_extra(e, vt, 0x200, 1);
        e.register_double(FAKE_EXTRA_STREAMABLE, move |_, a| {
            u32::from(a[0] == x1).into_ret()
        });
        seed_extras(e, obj, &[x1, x2], 2);
        if c.word(0) != 0 {
            let c1 = e.mem.alloc(0x38);
            let c2 = e.mem.alloc(0x38);
            e.mem.set_u32(c1, vt);
            e.mem.set_u32(c2, vt);
            e.mem.set_u32(c1 + 0x30, c2);
            e.register_double(FAKE_CTRL_SAVEABLE, move |_, a| {
                u32::from(a[0] == c2).into_ret()
            });
            e.mem.set_u32(obj + 0xc, c1);
        }
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c6a0,
        object_net::post_link_object(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        LINK_STUB,
        NAME_ADDRESS,
        CLEAR_WORD_AT_8,
        ALLOCATE,
        FREE,
        MEMCPY,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let cls_name = e.mem.alloc(0x10);
        e.mem.write(cls_name, b"\0");
        let rtti_empty = e.mem.alloc(8);
        e.mem.set_u32(rtti_empty, cls_name);
        let obj = e.mem.alloc(0x18);
        let stream = e.mem.alloc(0x100);
        if c.word(0) == 0 {
            e.register_double(FAKE_GET_RTTI, move |_, _| rtti_empty.into_ret());
            e.mem.set_u32(stream + 0xd8, 0x0500_000a);
            let n1 = make_extra(e, vt, 0, 1);
            let n2 = make_extra(e, vt, 0, 1);
            e.mem.set_u32(n1 + 8, n2);
            e.mem.set_u32(obj + 0x10, n1);
        } else {
            e.mem.set_u32(stream + 0xd8, 0x0500_000b);
            let x1 = make_extra(e, vt, 0x100, 1);
            let x2 = make_extra(e, vt, 0x200, 1);
            e.register_double(FAKE_GET_RTTI, move |_, a| {
                if a[0] == x1 {
                    VERT_WEIGHTS_EXTRA_DATA_RTTI
                } else {
                    0x1111_0000
                }
                .into_ret()
            });
            seed_extras(e, obj, &[x1, 0, x2], 3);
        }
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c780,
        object_net::ushort_array_scalar_deleting_destructor(Ptr, u8) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let _ = init_world(e);
        let arr = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, 0x3333_0000);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c7b0,
        object_net::scalar_deleting_destructor(Ptr<NiObjectNET>, u8) -> Ptr<NiObjectNET>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FREE, SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let _ = init_world(e);
        let obj = e.mem.alloc(0x18);
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_c820,
        object_net::is_equal(Ptr<NiObjectNET>, Ptr<NiObjectNET>) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FREE, USHORT_ARRAY_GROW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let _ = init_world(e);
        let vt = make_vtable(e);
        let mode = c.word(0);
        let name_a = e.mem.alloc(0x10);
        e.mem.write(name_a, b"NiObjectNET\0");
        let name_b = e.mem.alloc(0x10);
        e.mem.write(name_b, b"Other\0");
        let rtti_a = e.mem.alloc(8);
        e.mem.set_u32(rtti_a, name_a);
        let rtti_b = e.mem.alloc(8);
        e.mem.set_u32(rtti_b, name_b);
        e.register(USHORT_ARRAY_GROW, |e, a| {
            let new_cap = a[1];
            let new_base = e.mem.alloc(new_cap * 2);
            let old_base = e.mem.u32(a[0] + 4);
            let old_sz = u32::from(e.mem.u16(a[0] + 0xa));
            for i in 0..old_sz {
                let v = e.mem.u16(old_base + 2 * i);
                e.mem.set_u16(new_base + 2 * i, v);
            }
            e.mem.set_u32(a[0] + 4, new_base);
            e.mem.set_u16(a[0] + 8, new_cap as u16);
            Ret::default()
        });
        let this = e.mem.alloc(0x18);
        let other = e.mem.alloc(0x18);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(other, vt);
        e.register_double(FAKE_GET_RTTI, move |_, a| {
            if mode == 0 && a[0] == other {
                rtti_b
            } else {
                rtti_a
            }
            .into_ret()
        });
        e.mem.set_u32(this + 8, 0x5000);
        e.mem
            .set_u32(other + 8, if mode == 1 { 0x6000 } else { 0x5000 });
        let x1 = make_extra(e, vt, 0x100, 1);
        let x2 = make_extra(e, vt, 0x200, 1);
        seed_extras(e, this, &[x1, x2], 2);
        if mode == 2 {
            seed_extras(e, other, &[x1], 1);
        } else {
            seed_extras(e, other, &[x1, x2], 2);
        }
        let c1 = e.mem.alloc(0x38);
        let c2 = e.mem.alloc(0x38);
        e.mem.set_u32(c1, vt);
        e.mem.set_u32(c2, vt);
        e.mem.set_u32(this + 0xc, c1);
        e.mem.set_u32(other + 0xc, c2);
        e.register_double(CONTROLLER_CHAIN_LEN, move |_, a| {
            if mode == 4 && a[0] == c2 { 2u32 } else { 1u32 }.into_ret()
        });
        e.register_double(FAKE_IS_EQUAL, move |_, a| {
            let ok = !((mode == 3 && a[0] == x2) || (mode == 5 && a[0] == c1));
            u32::from(ok).into_ret()
        });
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_ca80,
        object_net::get_viewer_strings(Ptr<NiObjectNET>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let _ = init_world(e);
        object_viewer_doubles(e);
        let obj = e.mem.alloc(0x18);
        e.mem.set_u32(obj + 8, 0x7000);
        let strings = e.mem.alloc(0x10);
        e.mem
            .set_u16(strings + 8, if c.word(0) == 0 { 1 } else { 4 });
        e.mem.set_u16(strings + 0xa, 0);
        e.mem.set_u16(strings + 0xe, 2);
        vec![obj, strings]
    })
    .run()
    .assert_same();
}
