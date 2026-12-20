use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{texture_pool, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NI_POINTER_CONSTRUCT_00633C90: u32 = 0x0063_3c90;

const NI_POINTER_DESTRUCT_0045CEC0: u32 = 0x0045_cec0;

const LIST_ADD_HEAD_00C1B4A0: u32 = 0x00c1_b4a0;

const LIST_REMOVE_00B9FCC0: u32 = 0x00b9_fcc0;

const LIST_ADD_TAIL_00B58570: u32 = 0x00b5_8570;

const LIST_REMOVE_POSITION_00E7D7F0: u32 = 0x00e7_d7f0;

const MAKE_RENDERED_TEXTURE_00B6D170: u32 = 0x00b6_d170;

const LIST_NEW_ITEM_0043A010: u32 = 0x0043_a010;

fn return_rig(e: &mut Engine) {
    for addr in [
        LIST_ADD_HEAD_00C1B4A0,
        LIST_REMOVE_00B9FCC0,
        NI_POINTER_DESTRUCT_0045CEC0,
        LIST_ADD_TAIL_00B58570,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(NI_POINTER_CONSTRUCT_00633C90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });

    e.register(LIST_REMOVE_POSITION_00E7D7F0, |e, a| {
        e.mem.u32(a[1]).into_ret()
    });
}

const RENDERER_TARGET: u32 = 0x0f00_1000;

const TARGET_WIDTH: u32 = 0x0f00_208c;

const TARGET_HEIGHT: u32 = 0x0f00_2090;

const BUFFER_WIDTH: u32 = 0x0f00_3094;

const BUFFER_HEIGHT: u32 = 0x0f00_3098;

const MADE_TEXTURE: u32 = 0x0f00_7000;

fn borrow_rig(e: &mut Engine) -> (u32, u32) {
    e.map(0x011f_9000, 0x1000);
    let mut renderer_slots = vec![0u32; 0x33];
    renderer_slots[0x32] = 0x0f00_10c8;
    e.put_vtable(0x0f00_0000, &renderer_slots);
    let renderer = e.mem.alloc(4);
    e.mem.set_u32(renderer, 0x0f00_0000);
    e.register(0x0f00_10c8, |_, _| RENDERER_TARGET.into_ret());
    let mut target_slots = vec![0u32; 0x25];
    target_slots[0x23] = TARGET_WIDTH;
    target_slots[0x24] = TARGET_HEIGHT;
    e.put_vtable(0x0f00_2000, &target_slots);
    e.map(RENDERER_TARGET, 4);
    e.mem.set_u32(RENDERER_TARGET, 0x0f00_2000);
    e.register(TARGET_WIDTH, |_, _| 640u32.into_ret());
    e.register(TARGET_HEIGHT, |_, _| 480u32.into_ret());
    let mut buffer_slots = vec![0u32; 0x27];
    buffer_slots[0x25] = BUFFER_WIDTH;
    buffer_slots[0x26] = BUFFER_HEIGHT;
    e.put_vtable(0x0f00_3000, &buffer_slots);
    e.register(BUFFER_WIDTH, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register(BUFFER_HEIGHT, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register(LIST_REMOVE_POSITION_00E7D7F0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(LIST_NEW_ITEM_0043A010, |e, _| e.mem.alloc(0xc).into_ret());
    e.register(MAKE_RENDERED_TEXTURE_00B6D170, |_, _| {
        MADE_TEXTURE.into_ret()
    });
    e.map(MADE_TEXTURE, 0x40);
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    let this = e.mem.alloc(0x90);
    (this, renderer)
}

fn pool_entry(e: &mut Engine, width: u32, height: u32, format: u32, flags: u32) -> u32 {
    let buffer = e.mem.alloc(0x10);
    e.mem.set_u32(buffer, 0x0f00_3000);
    e.mem.set_u32(buffer + 8, width);
    e.mem.set_u32(buffer + 0xc, height);
    let texture = e.mem.alloc(0x40);
    e.mem.set_u32(texture + 0x30, buffer);
    let entry = e.mem.alloc(0x18);
    e.mem.set_u32(entry, texture);
    e.mem.set_u32(entry + 4, format);
    e.mem.set_u32(entry + 8, 0x1b);
    e.mem.set_u32(entry + 0xc, flags);
    entry
}

fn fill_unused(e: &mut Engine, this: u32, entries: &[u32]) -> Vec<u32> {
    let nodes: Vec<u32> = entries.iter().map(|_| e.mem.alloc(0xc)).collect();
    for (i, (node, entry)) in nodes.iter().zip(entries).enumerate() {
        e.mem.set_u32(node + 8, *entry);
        if let Some(next) = nodes.get(i + 1) {
            e.mem.set_u32(*node, *next);
        }
    }
    e.mem.set_u32(this + 0x78, nodes[0]);
    nodes
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::lights::LIGHTS)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
}
#[test]
fn give_back() {
    Diff::new(entry!(0x00b6_da10, texture_pool::give_back(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            return_rig(e);
            let this = e.mem.alloc(0x90);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_da10, texture_pool::give_back(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            return_rig(e);
            let this = e.mem.alloc(0x90);
            let texture = e.mem.alloc(0x30);
            e.mem.set_u32(texture + 0x2c, 0xffff_ffff);
            let other_entry = e.mem.alloc(0x18);
            e.mem.set_u32(other_entry, 0x5555);
            let entry = e.mem.alloc(0x18);
            e.mem.set_u32(entry, texture);
            let second = e.mem.alloc(0xc);
            e.mem.set_u32(second + 8, entry);
            let first = e.mem.alloc(0xc);
            e.mem.set_u32(first, second);
            e.mem.set_u32(first + 8, other_entry);
            e.mem.set_u32(this + 0x84, first);
            let seen = e.mem.alloc(8);
            e.register_double(LIST_ADD_TAIL_00B58570, move |e, a| {
                let element = e.mem.u32(a[1]);
                e.mem.set_u32(seen, element);
                Ret::default()
            });
            e.register_double(LIST_REMOVE_POSITION_00E7D7F0, move |e, a| {
                let node = e.mem.u32(a[1]);
                e.mem.set_u32(seen + 4, node);
                Ret::default()
            });
            args![this, texture].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_da10, texture_pool::give_back(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            return_rig(e);
            let this = e.mem.alloc(0x90);
            let texture = e.mem.alloc(0x30);
            e.mem.set_u32(texture + 0x2c, 0xffff_ffff);
            let other_entry = e.mem.alloc(0x18);
            e.mem.set_u32(other_entry, 0x5555);
            let entry = e.mem.alloc(0x18);
            let second = e.mem.alloc(0xc);
            e.mem.set_u32(second + 8, entry);
            let first = e.mem.alloc(0xc);
            e.mem.set_u32(first, second);
            e.mem.set_u32(first + 8, other_entry);
            e.mem.set_u32(this + 0x84, first);
            let seen = e.mem.alloc(8);
            e.register_double(LIST_ADD_TAIL_00B58570, move |e, a| {
                let element = e.mem.u32(a[1]);
                e.mem.set_u32(seen, element);
                Ret::default()
            });
            e.register_double(LIST_REMOVE_POSITION_00E7D7F0, move |e, a| {
                let node = e.mem.u32(a[1]);
                e.mem.set_u32(seen + 4, node);
                Ret::default()
            });
            e.mem.set_u32(entry, 0x6666);
            args![this, texture].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_da10, texture_pool::give_back(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            return_rig(e);
            let this = e.mem.alloc(0x90);
            let texture = e.mem.alloc(0x30);
            e.mem.set_u32(texture + 0x2c, 0xffff_ffff);
            let other_entry = e.mem.alloc(0x18);
            e.mem.set_u32(other_entry, 0x5555);
            let entry = e.mem.alloc(0x18);
            let second = e.mem.alloc(0xc);
            e.mem.set_u32(second + 8, entry);
            let first = e.mem.alloc(0xc);
            e.mem.set_u32(first, second);
            e.mem.set_u32(first + 8, other_entry);
            let seen = e.mem.alloc(8);
            e.register_double(LIST_ADD_TAIL_00B58570, move |e, a| {
                let element = e.mem.u32(a[1]);
                e.mem.set_u32(seen, element);
                Ret::default()
            });
            e.register_double(LIST_REMOVE_POSITION_00E7D7F0, move |e, a| {
                let node = e.mem.u32(a[1]);
                e.mem.set_u32(seen + 4, node);
                Ret::default()
            });
            e.mem.set_u32(entry, 0x6666);
            e.mem.set_u32(this + 0x84, 0);
            args![this, texture].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn borrow() {
    Diff::new(entry!(0x00b6_d5e0, texture_pool::borrow(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).with(check).setup(|e,_|{let (this, renderer,) = borrow_rig(e,);
let entry = pool_entry(e, 16, 16, 0x15, 0x20);
e.mem.set_u32(entry + 0x14, 9);
fill_unused(e, this, &[entry]);
args![
                this, renderer, 16u32, 16u32, 0x20u32, 0x15u32, 0x1bu32, 0x16u32, 0u32, 0u32, 0u32
            ].to_vec()}).run().assert_same();
    Diff::new(entry!(0x00b6_d5e0, texture_pool::borrow(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).with(check).setup(|e,_|{let (this, renderer,) = borrow_rig(e,);
let entry = pool_entry(e, 16, 16, 0x15, 0x20);
e.mem.set_u32(entry + 0x14, 9);
fill_unused(e, this, &[entry]);
args![
                    this, renderer, 16u32, 16u32, 0x20u32, 0x15u32, 0x1bu32, 9u32, 0u32, 0u32, 0u32
                ].to_vec()}).run().assert_same();
}
