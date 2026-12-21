const RENDERER: u32 = 0x0f10_0000;

const MADE: u32 = 0x0f20_0000;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{texture_lists, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const RENDERER_011F9508: u32 = 0x011f_9508;

const LIST_REMOVE_ALL: u32 = 0x00e7_4d40;

const TEXTURE_QUERY_00B6C2C0: u32 = 0x00b6_c2c0;

const OBJECT_011F4748: u32 = 0x011f_4748;

const FLAG_011BF400: u32 = 0x011b_f400;

const MAKE_00A9FE90: u32 = 0x00a9_fe90;

const NI_POINTER_ASSIGN_0066B0D0: u32 = 0x0066_b0d0;

const BORROW_RENDERED_TEXTURE: u32 = 0x00b6_d5e0;

const RETURN_RENDERED_TEXTURE: u32 = 0x00b6_da10;

const SETTING_011F941E: u32 = 0x011f_941e;

const SETTING_011F941F: u32 = 0x011f_941f;

const SETTING_011F9420: u32 = 0x011f_9420;

const OBJECT_011F91AC: u32 = 0x011f_91ac;

const LIST_ADD_00C1B4A0: u32 = 0x00c1_b4a0;

const LIST_TAKE_00B9E7C0: u32 = 0x00b9_e7c0;

fn counting(e: &mut Engine) {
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

const DEVICE_SLOT_8C: u32 = 0x0f00_108c;

const DEVICE_SLOT_90: u32 = 0x0f00_1090;

const DEVICE_SLOT_AC: u32 = 0x0f00_10ac;

const DEVICE_SLOT_B0: u32 = 0x0f00_10b0;

const DEVICE_SLOT_B4: u32 = 0x0f00_10b4;

const FORMAT_SLOT_94: u32 = 0x0f00_3094;

fn constructor_rig(e: &mut Engine, existing: u32, format: u32) -> (u32,) {
    e.map(0x011f_9000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x011b_f000, 0x1000);
    counting(e);
    let renderer = e.mem.alloc(8);
    let mut renderer_slots = vec![0u32; 0x33];
    renderer_slots[0xc8 / 4] = 0x0f00_20c8;
    e.put_vtable(0x0f00_2000, &renderer_slots);
    e.mem.set_u32(renderer, 0x0f00_2000);
    e.set_global(RENDERER_011F9508, renderer);
    let device = e.mem.alloc(8);
    let mut device_slots = vec![0u32; 0x2e];
    for (i, slot) in device_slots.iter_mut().enumerate() {
        *slot = 0x0f00_1000 + 4 * i as u32;
    }
    e.put_vtable(0x0f00_0100, &device_slots);
    e.mem.set_u32(device, 0x0f00_0100);
    e.register_double(0x0f00_20c8, move |_, _| device.into_ret());
    e.register_double(DEVICE_SLOT_B4, move |_, _| existing.into_ret());
    e.register(DEVICE_SLOT_8C, |_, _| 800u32.into_ret());
    e.register(DEVICE_SLOT_90, |_, _| 600u32.into_ret());
    e.register(DEVICE_SLOT_AC, |_, _| Ret::default());
    let surface = e.mem.alloc(0x14);
    let inner = e.mem.alloc(0x10);
    e.mem.set_u32(surface + 0x10, inner);
    e.mem.set_u32(inner + 0xc, 0x15);
    e.register_double(DEVICE_SLOT_B0, move |_, _| surface.into_ret());
    let formats = e.mem.alloc(8);
    let mut format_slots = vec![0u32; 0x26];
    format_slots[0x94 / 4] = FORMAT_SLOT_94;
    e.put_vtable(0x0f00_3000, &format_slots);
    e.mem.set_u32(formats, 0x0f00_3000);
    e.set_global(OBJECT_011F4748, formats);
    e.register(FORMAT_SLOT_94, |_, a| (a[1] + 0x100).into_ret());
    e.register_double(TEXTURE_QUERY_00B6C2C0, move |e, a| {
        let (width, height) = if a[1] == 0x2b {
            (1000, 500)
        } else {
            (700, 900)
        };
        e.mem.set_u32(a[2], width);
        e.mem.set_u32(a[3], height);
        e.mem.set_u32(a[7], format);
        Ret::default()
    });
    e.register_double(MAKE_00A9FE90, |e, a| {
        assert_eq!(e.global::<u32>(FLAG_011BF400), 0);
        (0x0bf0_0000 + a[4]).into_ret()
    });
    e.register(NI_POINTER_ASSIGN_0066B0D0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    for plain in [VECTOR_CONSTRUCT, LIST_REMOVE_ALL] {
        e.register(plain, |_, _| Ret::default());
    }
    let this = e.mem.alloc(0xb0);
    (this,)
}

fn warm_up_rig(e: &mut Engine) -> (u32, u32) {
    e.map(0x011f_9000, 0x1000);
    counting(e);
    e.set_global(RENDERER_011F9508, 0x0777_0000u32);
    let inner = e.mem.alloc(8);
    let mut slots = vec![0u32; 0x26];
    slots[0x94 / 4] = 0x0f00_5094;
    e.put_vtable(0x0f00_5000, &slots);
    e.mem.set_u32(inner, 0x0f00_5000);
    e.register(0x0f00_5094, |_, _| Ret::default());
    e.put_vtable(0x0f00_6000, &[0, 0x0f00_6004]);
    e.register(0x0f00_6004, |_, _| Ret::default());
    let owner = e.mem.alloc(0x28);
    e.mem.set_u32(owner + 0x24, inner);
    let holder = e.mem.alloc(0x40);
    e.mem.set_u32(holder + 0x30, owner);
    let image_space = e.mem.alloc(0x31c);
    e.mem.set_u32(image_space + 0x318, holder);
    e.set_global(OBJECT_011F91AC, image_space);
    e.register_double(TEXTURE_QUERY_00B6C2C0, |e, a| {
        for i in 0..6 {
            e.mem.set_u32(a[2 + i as usize], a[1] * 0x10 + i);
        }
        Ret::default()
    });
    e.register_double(BORROW_RENDERED_TEXTURE, move |e, _| {
        let texture = e.mem.alloc(0x34);
        e.mem.set_u32(texture, 0x0f00_6000);
        e.mem.set_u32(texture + 0x30, owner);
        texture.into_ret()
    });
    e.register(RETURN_RENDERED_TEXTURE, |_, _| Ret::default());
    e.register(LIST_ADD_00C1B4A0, |_, _| Ret::default());

    e.register(LIST_TAKE_00B9E7C0, |e, a| {
        e.mem.set_u32(a[1], 0);
        Ret::default()
    });
    let this = e.mem.alloc(0xb0);
    (this, inner)
}

const TLS_ALLOCATION_CONTEXT: u32 = 0x2b4;

const NI_POINTER_FROM_00633C90: u32 = 0x0063_3c90;

const NI_POINTER_DESTRUCT_0045CEC0: u32 = 0x0045_cec0;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const LIST_REMOVE_AT_00E7D7F0: u32 = 0x00e7_d7f0;

const LIST_TAKE_00B9E850: u32 = 0x00b9_e850;

const LIST_ADD_00A5A310: u32 = 0x00a5_a310;

const RENDERED_TARGET_00B6B260: u32 = 0x00b6_b260;

const LINK_OBJECT_00BA8A70: u32 = 0x00ba_8a70;

const FLAG_011A2FE4: u32 = 0x011a_2fe4;

const NODE_POOL_FREE_011C5F58: u32 = 0x011c_5f58;

const NODE_POOL_LOCK_011C5F80: u32 = 0x011c_5f80;

const NODE_POOL_LOCK_COUNT_011C5F84: u32 = 0x011c_5f84;

const SPIN_LOCK_ENTER_0040FBF0: u32 = 0x0040_fbf0;

const LIST_REMOVE_ALL_00B71300: u32 = 0x00b7_1300;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    let mut slots = [0u32; 0x2c];
    slots[1] = 0x0f00_0004;
    slots[0xac / 4] = 0x0f00_00ac;
    e.put_vtable(0x0f00_1000, &slots);
    for addr in [0x0f00_0004, 0x0f00_00ac, MEMORY_DEALLOCATE] {
        e.register(addr, |_, _| Ret::default());
    }
}

fn object(e: &mut Engine, references: u32) -> u32 {
    let o = e.mem.alloc(0x40);
    e.mem.set_u32(o, 0x0f00_1000);
    e.mem.set_u32(o + 4, references);
    o
}

fn manager(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0xb0);
    e.register(RENDERED_TARGET_00B6B260, |e, a| {
        e.mem.u32(a[0] + 0x10).into_ret()
    });
    for addr in [
        RETURN_RENDERED_TEXTURE,
        NI_POINTER_FROM_00633C90,
        NI_POINTER_DESTRUCT_0045CEC0,
        LIST_ADD_00C1B4A0,
        LIST_TAKE_00B9E7C0,
        TEXTURE_QUERY_00B6C2C0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }

    e.register(LIST_TAKE_00B9E850, |e, a| {
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count - 1);
        let texture = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[1], texture);
        Ret::default()
    });
    e.register(LIST_ADD_00A5A310, |e, a| {
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count + 1);
        Ret::default()
    });
    this
}

fn texture_with_target(e: &mut Engine, references: u32) -> u32 {
    let texture = object(e, references);
    let target = object(e, 1);
    e.mem.set_u32(texture + 0x10, target);
    texture
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::lights::LIGHTS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b6_dd80, texture_lists::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let (this,) = constructor_rig(e, 0, 1);
            let _renderer = e.global::<u32>(RENDERER_011F9508);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_dd80, texture_lists::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let (this,) = constructor_rig(e, 0, 4);
            let _renderer = e.global::<u32>(RENDERER_011F9508);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_dd80, texture_lists::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let (this,) = constructor_rig(e, 0, 8);
            let buffer = e.mem.alloc(8);
            e.register_double(DEVICE_SLOT_B4, move |_, _| buffer.into_ret());
            e.mem.set_u32(this + 0xac, 0xdead_beef);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn warm_up() {
    Diff::new(entry!(0x00b6_e450, texture_lists::warm_up(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, _inner) = warm_up_rig(e);
            e.set_global(SETTING_011F941E, 1u8);
            e.set_global(SETTING_011F941F, 1u8);
            e.set_global(SETTING_011F9420, 1u8);
            args![this, 0x0888_0000u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_e450, texture_lists::warm_up(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, _) = warm_up_rig(e);
            e.set_global(SETTING_011F941F, 1u8);
            let texture = e.mem.alloc(0x34);
            e.mem.set_u32(texture, 0x0f00_6000);
            e.mem.set_u32(texture + 4, 1);
            let owner = e.mem.alloc(0x28);
            let inner = e.mem.alloc(8);
            e.mem.set_u32(inner, 0x0f00_5000);
            e.mem.set_u32(owner + 0x24, inner);
            e.mem.set_u32(texture + 0x30, owner);
            let item = e.mem.alloc(12);
            e.mem.set_u32(item + 8, texture);
            e.mem.set_u32(this + 0xc, item);
            e.mem.set_u32(this + 0x14, 1);
            args![this, 0x0888_0000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn trim() {
    Diff::new(entry!(0x00b6_dd00, texture_lists::trim(Ptr, u32, u8)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(LIST_REMOVE_AT_00E7D7F0, |e, a| {
                let node = e.mem.u32(a[1]);
                let next = e.mem.u32(node);
                let previous = e.mem.u32(node + 4);
                if previous == 0 {
                    e.mem.set_u32(a[0], next);
                } else {
                    e.mem.set_u32(previous, next);
                }
                e.mem.set_u32(a[1], next);
                Ret::default()
            });
            let this = e.mem.alloc(0xb0);
            let texture = object(e, 1);
            let mut entries = vec![];
            let mut nodes = vec![];
            for (byte, flags) in [(0u8, 0u32), (1, 0), (0, 0x200)] {
                let entry = e.mem.alloc(0x14);
                e.mem.set_u32(entry, texture);
                e.mem.set_u8(entry + 0x10, byte);
                e.mem.set_u32(entry + 0xc, flags);
                let node = e.mem.alloc(0xc);
                e.mem.set_u32(node + 8, entry);
                entries.push(entry);
                nodes.push(node);
            }
            e.mem.set_u32(this + 0x78, nodes[0]);
            e.mem.set_u32(nodes[0], nodes[1]);
            e.mem.set_u32(nodes[1], nodes[2]);
            e.mem.set_u32(nodes[1] + 4, nodes[0]);
            e.mem.set_u32(nodes[2] + 4, nodes[1]);
            args![this, 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_dd00, texture_lists::trim(Ptr, u32, u8)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(LIST_REMOVE_AT_00E7D7F0, |e, a| {
                let node = e.mem.u32(a[1]);
                let next = e.mem.u32(node);
                let previous = e.mem.u32(node + 4);
                if previous == 0 {
                    e.mem.set_u32(a[0], next);
                } else {
                    e.mem.set_u32(previous, next);
                }
                e.mem.set_u32(a[1], next);
                Ret::default()
            });
            let this = e.mem.alloc(0xb0);
            let texture = object(e, 1);
            let mut entries = vec![];
            let mut nodes = vec![];
            for (byte, flags) in [(0u8, 0u32), (1, 0), (0, 0x200)] {
                let entry = e.mem.alloc(0x14);
                e.mem.set_u32(entry, texture);
                e.mem.set_u8(entry + 0x10, byte);
                e.mem.set_u32(entry + 0xc, flags);
                let node = e.mem.alloc(0xc);
                e.mem.set_u32(node + 8, entry);
                entries.push(entry);
                nodes.push(node);
            }
            e.mem.set_u32(this + 0x78, nodes[0]);
            e.mem.set_u32(nodes[0], nodes[1]);
            e.mem.set_u32(nodes[1], nodes[2]);
            e.mem.set_u32(nodes[1] + 4, nodes[0]);
            e.mem.set_u32(nodes[2] + 4, nodes[1]);
            args![this, 0u32, 0x100u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn resize() {
    Diff::new(entry!(0x00b6_ee70, texture_lists::resize(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = manager(e);
            let texture = texture_with_target(e, 3);
            e.mem.set_u32(this + 0x94, texture);
            e.mem.set_u32(this + 0x98, 4);
            let context = e.tls() + TLS_ALLOCATION_CONTEXT;
            e.mem.set_u32(context, 7);
            args![this, 0x5000u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_ee70, texture_lists::resize(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = manager(e);
            let listed = texture_with_target(e, 1);
            let borrowed = texture_with_target(e, 1);
            e.register_double(BORROW_RENDERED_TEXTURE, move |_, _| borrowed.into_ret());
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(node + 8, listed);
            e.mem.set_u32(this, node);
            e.mem.set_u32(this + 8, 1);
            e.register(LIST_TAKE_00B9E7C0, |e, a| {
                e.mem.set_u32(a[0] + 8, 0);
                Ret::default()
            });
            e.mem.set_u32(this + 0xa8, 0x77);
            let context = e.tls() + TLS_ALLOCATION_CONTEXT;
            e.register(TEXTURE_QUERY_00B6C2C0, |e, _| {
                let context = e.tls() + 0x2b4;
                assert_eq!(e.mem.u32(context), 0x20);
                Ret::default()
            });
            e.mem.set_u32(context, 9);
            args![this, 0x5000u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_ee70, texture_lists::resize(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = manager(e);
            e.mem.set_u32(this + 0xa4, 1);
            e.mem.set_u32(this + 0x98, 5);
            args![this, 0x5000u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b6_f0b0, texture_lists::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = manager(e);
            e.map(0x011a_2000, 0x1000);
            e.map(0x011c_5000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            e.set_global(FLAG_011A2FE4, 1u8);
            for addr in [
                SPIN_LOCK_ENTER_0040FBF0,
                LIST_REMOVE_ALL,
                LIST_REMOVE_ALL_00B71300,
                VECTOR_DESTRUCT,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(LIST_TAKE_00B9E7C0, |e, a| {
                let count = e.mem.u32(a[0] + 8);
                e.mem.set_u32(a[0] + 8, count - 1);
                e.mem.set_u32(a[1], 0);
                Ret::default()
            });
            let texture = object(e, 10);
            e.mem.set_u32(this + 0x94, texture);
            e.mem.set_u32(this + 0xa0, texture);
            e.mem.set_u32(this + 0xa4, 1);
            e.mem.set_u32(this + 0x98, 2);
            let held = object(e, 1);
            let entry = e.mem.alloc(8);
            e.mem.set_u32(entry, held);
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(node + 8, entry);
            e.mem.set_u32(this + 0x84, node);
            e.mem.set_u32(this + 0x88, node);
            e.mem.set_u32(this + 0x8c, 1);
            e.mem.set_u32(NODE_POOL_FREE_011C5F58, 0x4444);
            e.mem.set_u32(NODE_POOL_LOCK_COUNT_011C5F84, 1);
            e.mem.set_u32(NODE_POOL_LOCK_011C5F80, 0x99);
            e.mem.set_u32(this + 0x8, 2);
            e.mem.set_u32(this + 0x24 + 8, 1);
            let shared = object(e, 1);
            e.mem.set_u32(this + 0xa8, shared);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_f0b0, texture_lists::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = manager(e);
            e.map(0x011a_2000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            e.set_global(OBJECT_011F4748, 0x6000u32);
            for addr in [LIST_REMOVE_ALL, LIST_REMOVE_ALL_00B71300, VECTOR_DESTRUCT] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(BORROW_RENDERED_TEXTURE, |_, _| Ret::default());
            e.register(RENDERED_TARGET_00B6B260, |_, _| 0x0f00_2000u32.into_ret());
            e.map(0x0f00_2000, 0x10);
            e.mem.set_u32(0x0f00_2000, 0x0f00_1000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn link() {
    Diff::new(entry!(0x00b6_f460, texture_lists::link(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(LINK_OBJECT_00BA8A70, |_, _| Ret::default());
            args![0x5000u32, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn enabled() {
    Diff::new(entry!(0x00b6_f470, texture_lists::enabled(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(LINK_OBJECT_00BA8A70, |_, _| Ret::default());
            args![0x5000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update() {
    Diff::new(entry!(0x00b6_f480, texture_lists::update(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0x88);
            args![this, 3u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_f480, texture_lists::update(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0x88);
            args![this, 2u32].to_vec()
        })
        .run()
        .assert_same();
}

fn engine(e: &mut Engine) -> (u32,) {
    for addr in [
        NI_POINTER_FROM_00633C90,
        LIST_ADD_00C1B4A0,
        NI_POINTER_DESTRUCT_0045CEC0,
        LIST_TAKE_00B9E7C0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(TEXTURE_QUERY_00B6C2C0, |e, a| {
        for (index, value) in [0x400u32, 0x300, 0x15, 7, 0x10, 0x99].iter().enumerate() {
            e.mem.set_u32(a[2 + index], *value);
        }
        Ret::default()
    });
    e.register(BORROW_RENDERED_TEXTURE, |_, _| MADE.into_ret());

    let this = e.mem.alloc(0x78);
    (this,)
}

#[test]
fn by_kind() {
    for (kind, slot, zero) in [
        (0x2bu32, Some(0u32), 0),
        (0x11, Some(0xc), 0),
        (9, Some(0x18), 0),
        (0x16, Some(0x24), 0),
        (0x13, Some(0x30), 0),
        (0x2b, None, 0),
        (3, None, 0),
        (3, None, 1),
    ] {
        Diff::new(entry!(0x00b6_e110, texture_lists::by_kind(Ptr,u32,u32,u32,u32,u32) ->u32))
            .with(check)
            .setup(move |e, _| {
                let (this,) = engine(e);
                if let Some(slot) = slot {
                    let head = e.mem.alloc(0xc);
                    e.mem.set_u32(head + 8, 0x0f30_0000);
                    e.mem.set_u32(this + slot, head);
                    e.mem.set_u32(this + slot + 8, 1);
                }
                vec![this, RENDERER, kind, 0x100, zero, 0x55]
            })
            .run()
            .assert_same();
    }
}
