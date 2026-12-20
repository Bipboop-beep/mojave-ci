use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{tile_clone, SHADER};

const DEPTH_FACTOR: u32 = 0x010b_9e30;

const DISTANCE_SCALE: u32 = 0x0103_a480;

const END_DISTANCE: u32 = 0x0103_17c4;

fn rig(e: &mut Engine) {
    for page in [0x0103_1000, 0x0103_a000, 0x010b_9000] {
        e.map(page, 0x1000);
    }
    e.set_global(DEPTH_FACTOR, 0.83f64);
    e.set_global(DISTANCE_SCALE, 163_840.0f64);
    e.set_global(END_DISTANCE, 163_840.0f32);
}

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const SHADER_PROPERTY_DESTRUCTOR_00BAA0E0: u32 = 0x00ba_a0e0;

const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const TILE_SHADER_PROPERTY_CONSTRUCTOR: u32 = 0x00bb_7c30;

const FREE_SIZED_00AA1460: u32 = 0x00aa_1460;

fn tile_rig(e: &mut Engine) {
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.put_vtable(0x0f00_1000, &[0, 0x0f00_0004]);
    for addr in [
        0x0f00_0004,
        MEMORY_DEALLOCATE,
        SHADER_PROPERTY_DESTRUCTOR_00BAA0E0,
        FREE_SIZED_00AA1460,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
}

fn object(e: &mut Engine, references: u32) -> u32 {
    let o = e.mem.alloc(8);
    e.mem.set_u32(o, 0x0f00_1000);
    e.mem.set_u32(o + 4, references);
    o
}

const TILE_SHADER_PROPERTY_RTTI: u32 = 0x0120_07d8;

const TILE_SHADER_PROPERTY_COPY_MEMBERS: u32 = 0x00bb_7ac0;

const SHADER_PROPERTY_GET_VIEWER_STRINGS: u32 = 0x00ba_9890;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

const VIEWER_STRING_NAME: u32 = 0x00a7_d330;

const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

const CAST_00653290: u32 = 0x0065_3290;

const TEXTURE_RTTI_011F444C: u32 = 0x011f_444c;

const TEXTURE_SLOT_9C: u32 = 0x9c;

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::process::PROCESS)
}
#[test]
fn scale_depth() {
    Diff::new(entry!(0x00bb_8140, tile_clone::scale_depth(Ptr, f32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0x40);
            args![this, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_8140, tile_clone::scale_depth(Ptr, f32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.set_global(END_DISTANCE, 0x7f80_0001u32);
            let this = e.mem.alloc(0x40);
            args![this, 0x7f80_0002u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bb_7d70, tile_clone::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            tile_rig(e);
            let this = e.mem.alloc(0xb0);
            let texture = object(e, 1);
            let alpha_map = object(e, 2);
            e.mem.set_u32(this + 0x60, texture);
            e.mem.set_u32(this + 0x64, alpha_map);
            e.mem.set_u32(this + 0x94, 0x9000);
            e.mem.set_u32(this + 0x98, 0x0010_0004);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create() {
    Diff::new(entry!(0x00bb_7ef0, tile_clone::create() -> u32))
        .with(check)
        .setup(|e, _| {
            tile_rig(e);
            e.map(0x0f00_2000, 0x1000);
            e.register(ALLOCATE_00AA13E0, |e, _| e.mem.u32(0x0f00_2000).into_ret());
            e.register(TILE_SHADER_PROPERTY_CONSTRUCTOR, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_7ef0, tile_clone::create() -> u32))
        .with(check)
        .setup(|e, _| {
            tile_rig(e);
            e.map(0x0f00_2000, 0x1000);
            e.register(ALLOCATE_00AA13E0, |e, _| e.mem.u32(0x0f00_2000).into_ret());
            e.register(TILE_SHADER_PROPERTY_CONSTRUCTOR, |_, a| a[0].into_ret());
            e.mem.set_u32(0x0f00_2000, 0x4000);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn clone_property() {
    Diff::new(entry!(0x00bb_7e70, tile_clone::clone_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(TILE_SHADER_PROPERTY_CONSTRUCTOR, |_, a| a[0].into_ret());
            e.register(TILE_SHADER_PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
            e.register(ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_7e70, tile_clone::clone_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(TILE_SHADER_PROPERTY_CONSTRUCTOR, |_, a| a[0].into_ret());
            e.register(TILE_SHADER_PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
            e.register(ALLOCATE_00AA13E0, |_, _| Ret::default());
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(0x00bb_7f90, tile_clone::viewer_strings(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            const NAME_SLOT: u32 = 0x03e0_0000;

            e.mem.map(TILE_SHADER_PROPERTY_RTTI, 4);
            e.mem.set_u32(TILE_SHADER_PROPERTY_RTTI, 0x0109_0000);
            e.register(SHADER_PROPERTY_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(VIEWER_STRING_NAME, |_, a| (a[0] + 1).into_ret());
            e.register(VIEWER_STRING_FLOAT, |_, a| (a[0] ^ a[1]).into_ret());
            e.register(VIEWER_STRING_TEXT, |_, a| (a[0] + a[1]).into_ret());
            e.register(CAST_00653290, |e, a| {
                assert_eq!(a[1], TEXTURE_RTTI_011F444C);
                u32::from(e.mem.u32(a[0] + 8) != 0)
                    .wrapping_mul(a[0])
                    .into_ret()
            });
            e.register(NAME_SLOT, |_, a| (a[0] + 0xc).into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |e, a| {
                let base = e.mem.alloc(4 * a[1]);
                let old = e.mem.u32(a[0] + 4);
                for i in 0..u32::from(e.mem.u16(a[0] + 0xa)) {
                    let value = e.mem.u32(old + 4 * i);
                    e.mem.set_u32(base + 4 * i, value);
                }
                e.mem.set_u32(a[0] + 4, base);
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                Ret::default()
            });
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + 4 * a[1], value);
                e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
                Ret::default()
            });
            let vtable = e.mem.alloc(0xa0);
            e.mem.set_u32(vtable + TEXTURE_SLOT_9C, NAME_SLOT);
            let texture = e.mem.alloc(0x10);
            e.mem.set_u32(texture, vtable);
            e.mem.set_u32(texture + 8, 1);
            e.mem.set_u32(texture + 0xc, 0x6000);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x60, texture);
            for (offset, value) in [(0x68u32, 1.0f32), (0x6c, 2.0), (0x70, 3.0)] {
                e.mem.set_f32(this + offset, value);
            }
            e.mem.set_u32(this + 0x74, 0x7f80_0001);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 0xe, 4);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_7f90, tile_clone::viewer_strings(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            const NAME_SLOT: u32 = 0x03e0_0000;

            e.mem.map(TILE_SHADER_PROPERTY_RTTI, 4);
            e.mem.set_u32(TILE_SHADER_PROPERTY_RTTI, 0x0109_0000);
            e.register(SHADER_PROPERTY_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(VIEWER_STRING_NAME, |_, a| (a[0] + 1).into_ret());
            e.register(VIEWER_STRING_FLOAT, |_, a| (a[0] ^ a[1]).into_ret());
            e.register(VIEWER_STRING_TEXT, |_, a| (a[0] + a[1]).into_ret());
            e.register(CAST_00653290, |e, a| {
                assert_eq!(a[1], TEXTURE_RTTI_011F444C);
                u32::from(e.mem.u32(a[0] + 8) != 0)
                    .wrapping_mul(a[0])
                    .into_ret()
            });
            e.register(NAME_SLOT, |_, a| (a[0] + 0xc).into_ret());
            e.register(STRING_ARRAY_SET_SIZE, |e, a| {
                let base = e.mem.alloc(4 * a[1]);
                let old = e.mem.u32(a[0] + 4);
                for i in 0..u32::from(e.mem.u16(a[0] + 0xa)) {
                    let value = e.mem.u32(old + 4 * i);
                    e.mem.set_u32(base + 4 * i, value);
                }
                e.mem.set_u32(a[0] + 4, base);
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                Ret::default()
            });
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + 4 * a[1], value);
                e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
                Ret::default()
            });
            let vtable = e.mem.alloc(0xa0);
            e.mem.set_u32(vtable + TEXTURE_SLOT_9C, NAME_SLOT);
            let texture = e.mem.alloc(0x10);
            e.mem.set_u32(texture, vtable);
            e.mem.set_u32(texture + 0xc, 0x6000);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x60, texture);
            for (offset, value) in [(0x68u32, 1.0f32), (0x6c, 2.0), (0x70, 3.0)] {
                e.mem.set_f32(this + offset, value);
            }
            e.mem.set_u32(this + 0x74, 0x7f80_0001);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 0xe, 4);

            let base = e.mem.u32(strings + 4);
            e.mem.set_u32(texture + 8, 0);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
}
