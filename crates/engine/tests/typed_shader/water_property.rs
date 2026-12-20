use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{water_property, SHADER};

const TLS_CONTEXT: u32 = 0x2b4;

const WATER_PASSES_ENABLED: u32 = 0x011a_d86e;

const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const SECOND_PASS_B69F30: u32 = 0x00b6_9f30;

const LIST_REMOVE_ALL: u32 = 0x004e_d900;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const SHADER_PROPERTY_DESTROY: u32 = 0x00ba_a0e0;

const DELETE_DOUBLE: u32 = 0xdead_8000;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;

const RENDERED_TEXTURE_GET_TEXTURE: u32 = 0x004b_c320;

const RENDER_PASS_CONSTRUCT: u32 = 0x00ba_8ec0;

const WATER_SHADER_PROPERTY_RTTI: u32 = 0x011f_a018;

const SHADER_PROPERTY_GET_VIEWER_STRINGS: u32 = 0x00ba_9890;

const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

const ARRAY_SET_SIZE_0096AD30: u32 = 0x0096_ad30;

const ARRAY_SET_AT_0096AE90: u32 = 0x0096_ae90;

const SHADER_PROPERTY_COPY_MEMBERS: u32 = 0x00ba_8b10;

const NODE_POOL_LOCK: u32 = 0x011c_5f80;

const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;

const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;

const LOCK_ENTER: u32 = 0x0040_fbf0;

const NODE_POOL_REFILL: u32 = 0x0043_a080;

const CLONING_PROCESS_CONSTRUCT: u32 = 0x004a_d0c0;

const CALLBACK: u32 = 0x0f00_0100;

const GET_RTTI: u32 = 0x0f00_0108;

const DELETE: u32 = 0x0f00_0104;

const VTABLE: u32 = 0x0f00_1000;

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
    e.put_vtable(VTABLE, &[DELETE, DELETE, GET_RTTI]);
    e.register(DELETE, |_, _| Ret::default());
    e.register(GET_RTTI, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register(CALLBACK, |_, _| Ret::default());
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let o = e.mem.alloc(0x10);
    e.mem.set_u32(o, VTABLE);
    e.mem.set_u32(o + 4, count);
    o
}
fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::process::PROCESS)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn passes() {
    check(entry!(0x00b6_9ff0, water_property::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .setup(|e, _| {
            e.map(0x011a_d000, 0x1000);
            e.map(0x011f_f000, 0x1000);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 7);
            e.register(CHECK_CREATE_RENDER_PASS_ARRAY, |_, _| Ret::default());
            e.register_double(RENDER_PASS_ARRAY_ADD, move |e, _| {
                assert_eq!(e.mem.u32(tls + TLS_CONTEXT), 0x1d);
                Ret::default()
            });
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, 0x4444);
            e.mem.set_u16(second + 4, 0x123);
            e.register_double(SECOND_PASS_B69F30, move |_, _| Ret {
                eax: second,
                ..Ret::default()
            });
            let list = e.mem.alloc(0x14);
            let data = e.mem.alloc(0x2c);
            e.mem.set_u32(data + 0x28, 1);
            let geometry = e.mem.alloc(0xbc);
            e.mem.set_u32(geometry + 0xb8, data);
            let this = e.mem.alloc(0x158);
            e.mem.set_u32(this + 0x3c, list);
            e.mem.set_u8(this + 0x7e, 1);
            e.mem.set_u8(this + 0x83, 1);
            e.mem.set_u32(this + 0x130, 1);
            let words = args![this, geometry, 0u32, 0u32, 0u32, 0u32, 0u32];
            words.to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_9ff0, water_property::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .setup(|e, _| {
            e.map(0x011a_d000, 0x1000);
            e.map(0x011f_f000, 0x1000);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 7);
            e.register(CHECK_CREATE_RENDER_PASS_ARRAY, |_, _| Ret::default());
            e.register_double(RENDER_PASS_ARRAY_ADD, move |e, _| {
                assert_eq!(e.mem.u32(tls + TLS_CONTEXT), 0x1d);
                Ret::default()
            });
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, 0x4444);
            e.mem.set_u16(second + 4, 0x123);
            e.register_double(SECOND_PASS_B69F30, move |_, _| Ret {
                eax: second,
                ..Ret::default()
            });
            let list = e.mem.alloc(0x14);
            let data = e.mem.alloc(0x2c);
            e.mem.set_u32(data + 0x28, 1);
            let geometry = e.mem.alloc(0xbc);
            e.mem.set_u32(geometry + 0xb8, data);
            let this = e.mem.alloc(0x158);
            e.mem.set_u32(this + 0x3c, list);
            e.mem.set_u8(this + 0x7e, 1);
            e.mem.set_u8(this + 0x83, 1);
            e.mem.set_u32(this + 0x130, 1);
            let words = args![this, geometry, 0u32, 0u32, 0u32, 0u32, 0u32];
            e.set_global(WATER_PASSES_ENABLED, 1u8);
            e.mem.set_u32(list + 0x10, 3);
            words.to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_9ff0, water_property::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .setup(|e, _| {
            e.map(0x011a_d000, 0x1000);
            e.map(0x011f_f000, 0x1000);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 7);
            e.register(CHECK_CREATE_RENDER_PASS_ARRAY, |_, _| Ret::default());
            e.register_double(RENDER_PASS_ARRAY_ADD, move |e, _| {
                assert_eq!(e.mem.u32(tls + TLS_CONTEXT), 0x1d);
                Ret::default()
            });
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, 0x4444);
            e.mem.set_u16(second + 4, 0x123);
            e.register_double(SECOND_PASS_B69F30, move |_, _| Ret {
                eax: second,
                ..Ret::default()
            });
            let list = e.mem.alloc(0x14);
            let data = e.mem.alloc(0x2c);
            e.mem.set_u32(data + 0x28, 1);
            let geometry = e.mem.alloc(0xbc);
            e.mem.set_u32(geometry + 0xb8, data);
            let this = e.mem.alloc(0x158);
            e.mem.set_u32(this + 0x3c, list);
            e.mem.set_u8(this + 0x7e, 1);
            e.mem.set_u8(this + 0x83, 1);
            e.mem.set_u32(this + 0x130, 1);
            let words = args![this, geometry, 0u32, 0u32, 0u32, 0u32, 0u32];
            e.set_global(WATER_PASSES_ENABLED, 1u8);
            e.mem.set_u32(list + 0x10, 2);
            words.to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    check(entry!(0x00b6_a520, water_property::destroy(Ptr)))
        .setup(|e, _| {
            e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
            e.register(SHADER_PROPERTY_DESTROY, |_, _| Ret::default());
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let count = e.mem.u32(a[0]) - 1;
                e.mem.set_u32(a[0], count);
                Ret {
                    eax: count,
                    ..Ret::default()
                }
            });
            e.register(DELETE_DOUBLE, |_, _| Ret::default());
            let vtable = e.mem.alloc(8);
            e.mem.set_u32(vtable + 4, DELETE_DOUBLE);
            let last = e.mem.alloc(8);
            e.mem.set_u32(last, vtable);
            e.mem.set_u32(last + 4, 1);
            let shared = e.mem.alloc(8);
            e.mem.set_u32(shared, vtable);
            e.mem.set_u32(shared + 4, 2);
            let this = e.mem.alloc(0x158);
            e.mem.set_u32(this + 0x148, last);
            e.mem.set_u32(this + 0x134, shared);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn visit_textures() {
    check(entry!(
        0x00b6_9e10,
        water_property::visit_textures(Ptr, u32, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let own = e.mem.alloc(8);
        e.mem.set_u32(own + 4, SOURCE_TEXTURE_RTTI);
        let noise = object(e, 1);
        e.mem.set_u32(noise + 8, own);
        e.register(RENDERED_TEXTURE_GET_TEXTURE, |e, a| {
            e.mem.u32(a[0] + 8).into_ret()
        });
        let with_texture = e.mem.alloc(0x10);
        e.mem.set_u32(with_texture + 8, 0x7000);
        let without_texture = e.mem.alloc(0x10);
        let this = e.mem.alloc(0x158);
        e.mem.set_u32(this + 0x134, noise);
        e.mem.set_u32(this + 0x13c, with_texture);
        e.mem.set_u32(this + 0x144, without_texture);
        args![this, CALLBACK, 0x55u32].to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00b6_9e10,
        water_property::visit_textures(Ptr, u32, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let own = e.mem.alloc(8);
        let noise = object(e, 1);
        e.mem.set_u32(noise + 8, own);
        e.register(RENDERED_TEXTURE_GET_TEXTURE, |e, a| {
            e.mem.u32(a[0] + 8).into_ret()
        });
        let with_texture = e.mem.alloc(0x10);
        e.mem.set_u32(with_texture + 8, 0x7000);
        let without_texture = e.mem.alloc(0x10);
        let this = e.mem.alloc(0x158);
        e.mem.set_u32(this + 0x134, noise);
        e.mem.set_u32(this + 0x13c, with_texture);
        e.mem.set_u32(this + 0x144, without_texture);
        e.mem.set_u32(own + 4, 0);
        args![this, CALLBACK, 0x55u32].to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00b6_9e10,
        water_property::visit_textures(Ptr, u32, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let own = e.mem.alloc(8);
        let noise = object(e, 1);
        e.mem.set_u32(noise + 8, own);
        e.register(RENDERED_TEXTURE_GET_TEXTURE, |e, a| {
            e.mem.u32(a[0] + 8).into_ret()
        });
        let with_texture = e.mem.alloc(0x10);
        e.mem.set_u32(with_texture + 8, 0x7000);
        let without_texture = e.mem.alloc(0x10);
        let this = e.mem.alloc(0x158);
        e.mem.set_u32(this + 0x134, noise);
        e.mem.set_u32(this + 0x13c, with_texture);
        e.mem.set_u32(this + 0x144, without_texture);
        e.mem.set_u32(own + 4, 0);
        let empty = e.mem.alloc(0x158);
        args![empty, CALLBACK, 0x55u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn second_pass() {
    check(entry!(0x00b6_9f30, water_property::second_pass(Ptr, u32) -> u32))
        .setup(|e, _| {
            rig(e);
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(RENDER_PASS_CONSTRUCT, |_, a| a[0].into_ret());
            let data = e.mem.alloc(0x30);
            let geometry = e.mem.alloc(0xc0);
            e.mem.set_u32(geometry + 0xb8, data);
            let this = e.mem.alloc(0x158);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_9f30, water_property::second_pass(Ptr, u32) -> u32))
        .setup(|e, _| {
            rig(e);
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(RENDER_PASS_CONSTRUCT, |_, a| a[0].into_ret());
            let data = e.mem.alloc(0x30);
            let geometry = e.mem.alloc(0xc0);
            e.mem.set_u32(geometry + 0xb8, data);

            e.mem.set_u32(data + 0x28, 1);
            let other = e.mem.alloc(0x158);
            args![other, geometry].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_9f30, water_property::second_pass(Ptr, u32) -> u32))
        .setup(|e, _| {
            rig(e);
            e.register(RENDER_PASS_CONSTRUCT, |_, a| a[0].into_ret());
            let data = e.mem.alloc(0x30);
            let geometry = e.mem.alloc(0xc0);
            e.mem.set_u32(geometry + 0xb8, data);

            e.mem.set_u32(data + 0x28, 1);

            e.register(MEMORY_ALLOCATE, |_, _| 0u32.into_ret());
            let third = e.mem.alloc(0x158);
            args![third, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn viewer_strings() {
    check(entry!(
        0x00b6_a670,
        water_property::viewer_strings(Ptr, u32)
    ))
    .setup(|e, _| {
        rig(e);
        e.map(0x011f_a000, 0x1000);
        e.set_global(WATER_SHADER_PROPERTY_RTTI, 0x0123_4567u32);
        e.register(SHADER_PROPERTY_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
        e.register(ARRAY_SET_SIZE_0096AD30, |_, _| Ret::default());
        e.register(ARRAY_SET_AT_0096AE90, |e, a| {
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(0x011f_aff0, value);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 4);
        e.mem.set_u16(strings + 0xa, 2);
        e.mem.set_u16(strings + 0xe, 3);
        args![0x900u32, strings].to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00b6_a670,
        water_property::viewer_strings(Ptr, u32)
    ))
    .setup(|e, _| {
        rig(e);
        e.map(0x011f_a000, 0x1000);
        e.set_global(WATER_SHADER_PROPERTY_RTTI, 0x0123_4567u32);
        e.register(SHADER_PROPERTY_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
        e.register(ARRAY_SET_SIZE_0096AD30, |_, _| Ret::default());
        e.register(ARRAY_SET_AT_0096AE90, |e, a| {
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(0x011f_aff0, value);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 4);
        e.mem.set_u16(strings + 0xe, 3);
        e.mem.set_u16(strings + 0xa, 4);
        args![0x900u32, strings].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn copy_members() {
    check(entry!(
        0x00b6_a6c0,
        water_property::copy_members(Ptr, u32, u32)
    ))
    .setup(|e, _| {
        rig(e);
        e.map(0x011c_5000, 0x1000);
        e.register(SHADER_PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
        e.register(LIST_REMOVE_ALL, |e, a| {
            for i in 0..3 {
                e.mem.set_u32(a[0] + 4 * i, 0);
            }
            Ret::default()
        });
        e.register(LOCK_ENTER, |e, _| {
            let n = e.mem.u32(NODE_POOL_LOCK_COUNT) + 1;
            e.mem.set_u32(NODE_POOL_LOCK_COUNT, n);
            e.mem.set_u32(NODE_POOL_LOCK, 9);
            Ret::default()
        });
        e.register(NODE_POOL_REFILL, |e, _| {
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(NODE_POOL_FREE_LIST, node);
            Ret::default()
        });
        let this = e.mem.alloc(0x158);
        let clone = e.mem.alloc(0x158);
        for offset in (0x64..0x128).step_by(4) {
            e.mem.set_u32(this + offset, 0x1000 + offset);
        }
        e.mem.set_u32(this + 0x60, 0x0101_0101);
        e.mem.set_u32(this + 0x6c, 0x7f80_0001);
        let texture = object(e, 1);
        let old = object(e, 1);
        e.mem.set_u32(this + 0x13c, texture);
        e.mem.set_u32(clone + 0x13c, old);
        let mut next = 0;
        for element in [0x22u32, 0, 0x11] {
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item, next);
            e.mem.set_u32(item + 8, element);
            next = item;
        }
        e.mem.set_u32(this + 0x128, next);
        args![this, clone, 0x77u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn clone_property() {
    check(entry!(
        0x00b6_ab20,
        water_property::clone_property(Ptr, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let first = object(e, 1);
        e.register_double(CLONING_PROCESS_CONSTRUCT, move |e, a| {
            e.mem.set_u32(a[0], first);
            e.mem.set_u32(a[0] + 4, 0);
            Ret::default()
        });
        e.register(SHADER_PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
        e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
        let this = e.mem.alloc(0x158);
        let clone = e.mem.alloc(0x158);
        args![this, clone].to_vec()
    })
    .run()
    .assert_same();
}
