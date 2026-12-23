use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{sky::SkyShaderProperty, sky_blend, SHADER};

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
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn set_texture() {
    for (references, same, clear) in [
        (0, false, false),
        (1, true, false),
        (1, false, false),
        (2, false, true),
    ] {
        Diff::new(entry!(
            0x00ba_e930,
            sky_blend::set_texture(Ptr<SkyShaderProperty>, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            interlocked(e);
            e.register(0x0050_0004, |_, _| Ret::default());
            let sky: Ptr<SkyShaderProperty> = e.new_object();
            let old = if references == 0 {
                0
            } else {
                texture(e, references)
            };
            e.set(sky, SkyShaderProperty::blend_texture, old);
            let next = if clear {
                0
            } else if same {
                old
            } else {
                texture(e, 1)
            };
            vec![sky.addr(), next]
        })
        .run()
        .assert_same();
    }
}
