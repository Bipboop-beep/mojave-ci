use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{fog_property, SHADER};

use fog_property::BSFogProperty;
const BASE_CONSTRUCT: u32 = 0x00a5_c200;

const COLOR_011F4998: u32 = 0x011f_4998;

const NI_PLANE_CONSTRUCT: u32 = 0x00a6_9940;

const DEPTH_FACTOR: u32 = 0x010b_9e30;

const DISTANCE_SCALE: u32 = 0x0103_a480;

const END_DISTANCE: u32 = 0x0103_17c4;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn construct() {
    Diff::new(entry!(
        0x00bb_8180,
        fog_property::construct(Ptr<BSFogProperty>) -> Ptr<BSFogProperty>
    ))
    .with(check)
    .setup(|e, _| {
        for page in [0x0103_1000, 0x0103_a000, 0x010b_9000, 0x011f_4000] {
            e.map(page, 0x1000);
        }
        e.set_global(DEPTH_FACTOR, 0.83f64);
        e.set_global(DISTANCE_SCALE, 163_840.0f64);
        e.set_global(END_DISTANCE, 163_840.0f32);
        for i in 0..3u32 {
            e.set_global(COLOR_011F4998 + 4 * i, 0x300 + i);
        }
        e.register(BASE_CONSTRUCT, |_, _| Ret::default());
        e.register(NI_PLANE_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0xdddd_dddd);
            Ret::default()
        });
        let this: Ptr<BSFogProperty> = e.new_object();
        let base = this.addr();
        for offset in (4..0x64).step_by(4) {
            e.mem.set_u32(base + offset, 0xeeee_eeee);
        }
        args![this].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn delete() {
    Diff::new(entry!(0x00a9_9f40,fog_property::delete(Ptr,u32)->Ptr))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, u32::MAX])])
        .setup(|e, c| {
            e.register(0x00a5_c240, |_, _| Ret::default());
            e.register(0x00aa_1460, |_, _| Ret::default());
            vec![e.mem.alloc(0x2c), c.word(0)]
        })
        .run()
        .assert_same();
}
