use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{sky_blend, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

fn interlocked(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        Ret {
            eax: value,
            ..Ret::default()
        }
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        Ret {
            eax: value,
            ..Ret::default()
        }
    });
}

fn texture(e: &mut Engine, count: u32) -> u32 {
    e.put_vtable(0x0109_0000, &[0x0050_0000, 0x0050_0004]);
    let texture = e.mem.alloc(8);
    e.mem.set_u32(texture, 0x0109_0000);
    e.mem.set_u32(texture + 4, count);
    texture
}
fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn set_texture() {
    check(entry!(
        0x00ba_e930,
        sky_blend::set_texture(Ptr<SkyShaderProperty>, u32)
    ))
    .setup(|e, _| {
        interlocked(e);
        e.register(0x0050_0004, |_, _| Ret::default());
        let sky: Ptr<SkyShaderProperty> = e.new_object();
        let first = texture(e, 0);
        args![sky, first].to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00ba_e930,
        sky_blend::set_texture(Ptr<SkyShaderProperty>, u32)
    ))
    .setup(|e, _| {
        interlocked(e);
        e.register(0x0050_0004, |_, _| Ret::default());
        let sky: Ptr<SkyShaderProperty> = e.new_object();
        let _first = texture(e, 0);
        let second = texture(e, 1);
        args![sky, second].to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00ba_e930,
        sky_blend::set_texture(Ptr<SkyShaderProperty>, u32)
    ))
    .setup(|e, _| {
        interlocked(e);
        e.register(0x0050_0004, |_, _| Ret::default());
        let sky: Ptr<SkyShaderProperty> = e.new_object();
        let _first = texture(e, 0);
        let _second = texture(e, 1);
        args![sky, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
