use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::layout::BSShaderProperty;
use engine_typed::shader::{splatter_property, SHADER};
use splatter_property::Splatter;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const SHADER_PROPERTY_CONSTRUCT: u32 = 0x00ba_8e50;

const SHADER_PROPERTY_DESTROY: u32 = 0x00ba_a0e0;

const SHADER_PROPERTY_COPY_MEMBERS: u32 = 0x00ba_8b10;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const FREE_SIZED_00AA1460: u32 = 0x00aa_1460;

const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const PASS_LOG_COUNT_011FF0F0: u32 = 0x011f_f0f0;

const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;

const GET_PROPERTY: u32 = 0x00a5_9d30;

const DELETE: u32 = 0x0f00_0004;

const GET_RTTI: u32 = 0x0f00_0008;

const VTABLE: u32 = 0x0f00_1000;

const CALLBACK: u32 = 0x0f00_0100;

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
    e.put_vtable(VTABLE, &[0, DELETE, GET_RTTI]);
    e.register(DELETE, |_, _| Ret::default());
    e.register(GET_RTTI, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register(CALLBACK, |_, _| Ret::default());
    for quiet in [
        SHADER_PROPERTY_CONSTRUCT,
        SHADER_PROPERTY_DESTROY,
        SHADER_PROPERTY_COPY_MEMBERS,
        VECTOR_CONSTRUCT,
        VECTOR_DESTRUCT,
        FREE_SIZED_00AA1460,
        CHECK_CREATE_RENDER_PASS_ARRAY,
        RENDER_PASS_ARRAY_ADD,
    ] {
        e.register(quiet, |_, _| Ret::default());
    }
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let o = e.mem.alloc(0x10);
    e.mem.set_u32(o, VTABLE);
    e.mem.set_u32(o + 4, count);
    o
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
}
#[test]
fn reset_clamp() {
    Diff::new(entry!(
        0x00b8_1110,
        splatter_property::reset_clamp(Ptr<Splatter>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.new_object::<Splatter>();
        args![this, 3u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_1110,
        splatter_property::reset_clamp(Ptr<Splatter>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.new_object::<Splatter>();
        args![this, 9u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_clamp() {
    Diff::new(entry!(
        0x00b8_11f0,
        splatter_property::set_clamp(Ptr<Splatter>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.new_object::<Splatter>();
        args![this, 5u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(
        0x00b8_1130,
        splatter_property::destroy(Ptr<Splatter>)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.new_object::<Splatter>();
        let texture = object(e, 1);
        e.set(this, Splatter::spTexture1, texture);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(
        0x00b8_1200,
        splatter_property::construct(Ptr<Splatter>) -> Ptr<Splatter>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.new_object::<Splatter>();
        e.mem.set_u32(this.addr() + 0x6c, 9);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(
        0x00b8_1290,
        splatter_property::delete(Ptr<Splatter>, u8) -> Ptr<Splatter>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.new_object::<Splatter>();
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_1290,
        splatter_property::delete(Ptr<Splatter>, u8) -> Ptr<Splatter>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.new_object::<Splatter>();
        args![this, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn copy_members() {
    Diff::new(entry!(
        0x00b8_12b0,
        splatter_property::copy_members(Ptr<Splatter>, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.new_object::<Splatter>();
        let clone = e.new_object::<Splatter>();
        let texture = object(e, 1);
        let old = object(e, 1);
        e.set(this, Splatter::spTexture0, texture);
        e.set(clone, Splatter::spTexture1, old);
        e.set(this, Splatter::TextureClampMode, 2);
        args![this, clone, 0x44u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn passes() {
    Diff::new(entry!(
        0x00b8_1330,
        splatter_property::passes(Ptr<BSShaderProperty>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 0x312])])
    .setup(|e, c| {
        rig(e);
        e.map(0x011f_e000, 0x2000);
        let this = e.new_object::<Splatter>();
        let list = e.mem.alloc(0x14);
        let passes = e.mem.alloc(4);
        e.mem.set_u32(passes, 0x7777);
        e.mem.set_u32(list + 4, passes);
        e.mem.set_u32(list + 0x10, 3);
        e.mem.set_u32(this.addr() + 0x3c, list);
        e.mem.set_u32(this.addr() + 0x38, c.word(0));
        e.mem.set_u32(this.addr() + 0x64, 1);
        args![this, 0x900u32, 0x12u32, 0u32, 0x3u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_1330,
        splatter_property::passes(Ptr<BSShaderProperty>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x011f_e000, 0x2000);
        let this = e.new_object::<Splatter>();
        let list = e.mem.alloc(0x14);
        let passes = e.mem.alloc(4);
        e.mem.set_u32(passes, 0x7777);
        e.mem.set_u32(list + 4, passes);
        e.mem.set_u32(list + 0x10, 3);
        e.mem.set_u32(this.addr() + 0x3c, list);
        e.set_global(PASS_LOG_COUNT_011FF0F0, 100u32);
        e.mem.set_u32(this.addr() + 0x64, 0);
        args![this, 0x900u32, 0x13u32, 0u32, 0x3u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn visit_textures() {
    Diff::new(entry!(
        0x00b8_13b0,
        splatter_property::visit_textures(Ptr<Splatter>, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let own = e.mem.alloc(8);
        e.mem.set_u32(own + 4, SOURCE_TEXTURE_RTTI);
        let first = object(e, 1);
        e.mem.set_u32(first + 8, own);
        let second = object(e, 1);
        let this = e.new_object::<Splatter>();
        e.set(this, Splatter::spTexture0, first);
        e.set(this, Splatter::spTexture1, second);
        args![this, CALLBACK, 0x33u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_fade() {
    Diff::new(entry!(0x00b8_1420, splatter_property::set_fade(u32, u32)))
        .with(check)
        .setup(|e, _| {
            const IS_GEOMETRY: u32 = 0x0f00_0018;
            const IS_NODE: u32 = 0x0f00_000c;
            rig(e);
            e.put_vtable(0x0f00_2000, &[0, 0, 0, IS_NODE, 0, 0, IS_GEOMETRY]);
            e.register(IS_NODE, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
            e.register(IS_GEOMETRY, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
            e.register(GET_PROPERTY, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
            let make = |e: &mut Engine| {
                let o = e.mem.alloc(0xb0);
                e.mem.set_u32(o, 0x0f00_2000);
                o
            };
            let splatter = e.mem.alloc(0x70);
            e.mem.set_u32(splatter + 0x1c, 0x17);
            let other = e.mem.alloc(0x70);
            e.mem.set_u32(other + 0x1c, 0x16);
            let geometry = make(e);
            e.mem.set_u32(geometry + 0x14, 1);
            e.mem.set_u32(geometry + 0x18, splatter);
            let plain = make(e);
            e.mem.set_u32(plain + 0x14, 1);
            e.mem.set_u32(plain + 0x18, other);
            let node = make(e);
            e.mem.set_u32(node + 0x10, node);
            let children = e.mem.alloc(12);
            e.mem.set_u32(children, geometry);
            e.mem.set_u32(children + 8, plain);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa6, 3);
            args![node, 0x4321u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_1420, splatter_property::set_fade(u32, u32)))
        .with(check)
        .setup(|e, _| {
            const IS_GEOMETRY: u32 = 0x0f00_0018;
            const IS_NODE: u32 = 0x0f00_000c;
            rig(e);
            e.put_vtable(0x0f00_2000, &[0, 0, 0, IS_NODE, 0, 0, IS_GEOMETRY]);
            e.register(IS_NODE, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
            e.register(IS_GEOMETRY, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
            e.register(GET_PROPERTY, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
            let make = |e: &mut Engine| {
                let o = e.mem.alloc(0xb0);
                e.mem.set_u32(o, 0x0f00_2000);
                o
            };
            let splatter = e.mem.alloc(0x70);
            e.mem.set_u32(splatter + 0x1c, 0x17);
            let other = e.mem.alloc(0x70);
            e.mem.set_u32(other + 0x1c, 0x16);
            let geometry = make(e);
            e.mem.set_u32(geometry + 0x14, 1);
            e.mem.set_u32(geometry + 0x18, splatter);
            let plain = make(e);
            e.mem.set_u32(plain + 0x14, 1);
            e.mem.set_u32(plain + 0x18, other);
            let node = make(e);
            e.mem.set_u32(node + 0x10, node);
            let children = e.mem.alloc(12);
            e.mem.set_u32(children, geometry);
            e.mem.set_u32(children + 8, plain);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa6, 3);
            args![0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_1420, splatter_property::set_fade(u32, u32)))
        .with(check)
        .setup(|e, _| {
            const IS_GEOMETRY: u32 = 0x0f00_0018;
            const IS_NODE: u32 = 0x0f00_000c;
            rig(e);
            e.put_vtable(0x0f00_2000, &[0, 0, 0, IS_NODE, 0, 0, IS_GEOMETRY]);
            e.register(IS_NODE, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
            e.register(IS_GEOMETRY, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
            e.register(GET_PROPERTY, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
            let make = |e: &mut Engine| {
                let o = e.mem.alloc(0xb0);
                e.mem.set_u32(o, 0x0f00_2000);
                o
            };
            let splatter = e.mem.alloc(0x70);
            e.mem.set_u32(splatter + 0x1c, 0x17);
            let other = e.mem.alloc(0x70);
            e.mem.set_u32(other + 0x1c, 0x16);
            let geometry = make(e);
            e.mem.set_u32(geometry + 0x14, 1);
            e.mem.set_u32(geometry + 0x18, splatter);
            let plain = make(e);
            e.mem.set_u32(plain + 0x14, 1);
            e.mem.set_u32(plain + 0x18, other);
            let node = make(e);
            e.mem.set_u32(node + 0x10, node);
            let children = e.mem.alloc(12);
            e.mem.set_u32(children, geometry);
            e.mem.set_u32(children + 8, plain);
            e.mem.set_u32(node + 0xa0, children);
            e.mem.set_u16(node + 0xa6, 3);
            let leaf = make(e);
            args![leaf, 1u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clone_property() {
    Diff::new(entry!(
        0x00b8_14a0,
        splatter_property::clone_property(Ptr<Splatter>, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
        let this = e.new_object::<Splatter>();
        e.set(this, Splatter::TextureClampMode, 1);
        args![this, 0x55u32].to_vec()
    })
    .run()
    .assert_same();
}
