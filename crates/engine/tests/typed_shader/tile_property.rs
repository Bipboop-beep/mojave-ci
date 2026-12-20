use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{tile_property, SHADER};

use tile_property::TileShaderProperty;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const BS_SHADER_PROPERTY_CONSTRUCTOR: u32 = 0x00ba_8e50;

const SHADER_PROPERTY_LOAD_BINARY: u32 = 0x00ba_92c0;

const NI_STREAM_LOAD_C_STRING: u32 = 0x00a6_4ce0;

const BS_STRING_SET_004037F0: u32 = 0x0040_37f0;

const FREE_00AA10F0: u32 = 0x00aa_10f0;

fn rig(e: &mut Engine) {
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.put_vtable(0x0f00_1000, &[0, 0x0f00_0004]);
    e.register(0x0f00_0004, |_, _| Ret::default());
}

fn texture(e: &mut Engine, references: u32) -> u32 {
    let t = e.mem.alloc(8);
    e.mem.set_u32(t, 0x0f00_1000);
    e.mem.set_u32(t + 4, references);
    t
}

const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const BASE_COPY_MEMBERS: u32 = 0x00ba_8b10;

const BASE_SAVE_BINARY: u32 = 0x00ba_9380;

const STREAM_SAVE_C_STRING_00A64160: u32 = 0x00a6_4160;
fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::magic::MAGIC)
}
#[test]
fn set_texture() {
    check(entry!(
        0x00bb_7a10,
        tile_property::set_texture(Ptr<TileShaderProperty>, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let this = e.mem.alloc(0xb0);
        let first = texture(e, 1);
        let _second = texture(e, 5);
        args![this, first].to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00bb_7a10,
        tile_property::set_texture(Ptr<TileShaderProperty>, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let this = e.mem.alloc(0xb0);
        let first = texture(e, 1);
        let second = texture(e, 5);
        e.mem.set_u32(first + 4, 1);
        args![this, second].to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00bb_7a10,
        tile_property::set_texture(Ptr<TileShaderProperty>, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let this = e.mem.alloc(0xb0);
        let first = texture(e, 1);
        let _second = texture(e, 5);
        e.mem.set_u32(first + 4, 1);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn load() {
    check(entry!(
        0x00bb_7b60,
        tile_property::load(Ptr<TileShaderProperty>, u32)
    ))
    .setup(|e, _| {
        rig(e);
        e.register(SHADER_PROPERTY_LOAD_BINARY, |_, _| Ret::default());
        e.register(0x0f00_0100, |e, a| {
            e.mem.set_u32(a[1], 2);
            4u32.into_ret()
        });
        e.register(NI_STREAM_LOAD_C_STRING, |e, a| {
            assert_eq!(e.mem.u32(a[1]), 0);
            e.mem.set_u32(a[1], 0x9000);
            Ret::default()
        });
        e.register(BS_STRING_SET_004037F0, |_, _| Ret::default());
        e.register(FREE_00AA10F0, |_, _| Ret::default());
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(file + 8, 0x0f00_0100);
        let stream = e.mem.alloc(0x250);
        e.mem.set_u32(stream + 0x24c, file);
        let this = e.mem.alloc(0xb0);
        args![this, stream].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn construct() {
    check(entry!(
        0x00bb_7c30,
        tile_property::construct(Ptr<TileShaderProperty>, u8) -> Ptr<TileShaderProperty>
    ))
    .setup(|e, _| {
        rig(e);
        e.register(BS_SHADER_PROPERTY_CONSTRUCTOR, |e, a| {
            for off in (0x60..0xb0).step_by(4) {
                e.mem.set_u32(a[0] + off, 0xdead_beef);
            }
            a[0].into_ret()
        });
        let this = e.mem.alloc(0xb0);
        args![this, 0x101u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn passes() {
    check(entry!(
        0x00bb_7a60,
        tile_property::passes(Ptr<TileShaderProperty>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .setup(|e, _| {
        e.register(CHECK_CREATE_RENDER_PASS_ARRAY, |_, _| Ret::default());
        e.register(RENDER_PASS_ARRAY_ADD, |e, a| {
            let pass = e.mem.alloc(0x10);
            let count = e.mem.u32(a[0] + 0x10);
            let buffer = e.mem.u32(a[0] + 4);
            e.mem.set_u32(buffer + 4 * count, pass);
            e.mem.set_u32(a[0] + 0x10, count + 1);
            Ret::default()
        });
        let this = e.mem.alloc(0xb0);
        let list = e.mem.alloc(0x14);
        let buffer = e.mem.alloc(0x10);
        e.mem.set_u32(list + 4, buffer);
        e.mem.set_u32(this + 0x3c, list);
        let words = args![this, 0x5000u32, 7u32, 1u32, 3u32, 2u32, 9u32];
        words.to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00bb_7a60,
        tile_property::passes(Ptr<TileShaderProperty>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .setup(|e, _| {
        e.register(CHECK_CREATE_RENDER_PASS_ARRAY, |_, _| Ret::default());
        e.register(RENDER_PASS_ARRAY_ADD, |e, a| {
            let pass = e.mem.alloc(0x10);
            let count = e.mem.u32(a[0] + 0x10);
            let buffer = e.mem.u32(a[0] + 4);
            e.mem.set_u32(buffer + 4 * count, pass);
            e.mem.set_u32(a[0] + 0x10, count + 1);
            Ret::default()
        });
        let this = e.mem.alloc(0xb0);
        let list = e.mem.alloc(0x14);
        let buffer = e.mem.alloc(0x10);
        e.mem.set_u32(list + 4, buffer);
        e.mem.set_u32(this + 0x3c, list);
        let words = args![this, 0x5000u32, 7u32, 1u32, 3u32, 2u32, 9u32];
        let pass = e.mem.u32(buffer);
        e.mem.set_u32(this + 0x38, 0);
        words.to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn copy_members() {
    check(entry!(
        0x00bb_7ac0,
        tile_property::copy_members(Ptr<TileShaderProperty>, Ptr<TileShaderProperty>, u32)
    ))
    .setup(|e, _| {
        const DELETE: u32 = 0x03d0_0000;

        e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
        e.register(DELETE, |_, _| Ret::default());
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let count = e.mem.u32(a[0]) + 1;
            e.mem.set_u32(a[0], count);
            count.into_ret()
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let count = e.mem.u32(a[0]) - 1;
            e.mem.set_u32(a[0], count);
            count.into_ret()
        });
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable + 4, DELETE);
        let texture = |e: &mut Engine| {
            let texture = e.mem.alloc(8);
            e.mem.set_u32(texture, vtable);
            e.mem.set_u32(texture + 4, 1);
            texture
        };
        let new = texture(e);
        let old = texture(e);
        let this = e.mem.alloc(0xb0);
        let target = e.mem.alloc(0xb0);
        e.mem.set_u32(this + 0x60, new);
        e.mem.set_u32(target + 0x60, old);
        for (offset, value) in [(0x68u32, 1u32), (0x6c, 2), (0x70, 3), (0x74, 4), (0x8c, 5)] {
            e.mem.set_u32(this + offset, value);
        }
        e.mem.set_u32(this + 0x78, 0x7f80_0001);
        e.mem.set_u32(this + 0x7c, 0x1234);
        e.mem.set_u8(this + 0x93, 1);
        e.mem.set_u8(this + 0x90, 1);
        args![this, target, 6u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn save() {
    check(entry!(
        0x00bb_7be0,
        tile_property::save(Ptr<TileShaderProperty>, u32)
    ))
    .setup(|e, _| {
        const WRITE: u32 = 0x03d1_0000;

        e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
        e.register(STREAM_SAVE_C_STRING_00A64160, |_, _| Ret::default());
        e.register(WRITE, |e, a| {
            assert_eq!((e.mem.u32(a[3]), a[4]), (4, 1));
            a[2].into_ret()
        });
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(output + 0xc, WRITE);
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream + 0x250, output);
        let this = e.mem.alloc(0xb0);
        e.mem.set_u32(this + 0x94, 0x6000);
        args![this, stream].to_vec()
    })
    .run()
    .assert_same();
}
