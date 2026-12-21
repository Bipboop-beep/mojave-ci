const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const FADE_END_011F9474: u32 = 0x011f_9474;

const FADE_LIMIT_011F9478: u32 = 0x011f_9478;

const CAMERA_011F91C8: u32 = 0x011f_91c8;

const CRT_SQRT_00EC6040: u32 = 0x00ec_6040;

const INTERPOLATE_004B3AB0: u32 = 0x004b_3ab0;

const SET_ALPHA: u32 = 0x00ba_8ab0;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{tree_pass, SHADER};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::scene::SCENE)
}

#[test]
fn update() {
    for (x, key, high, old, has_property) in [
        (30.1f32, 1, 7, 0.0, true),
        (30.1, 1, 2, 0.0, true),
        (30.1, 1, 2, 40.0, true),
        (15.0, 0, 1, 0.0, true),
        (48.5, 1, 0, 0.0, true),
        (70.0, 1, 2, 0.0, true),
        (70.0, 1, 2, 0.0, false),
        (f32::NAN, 1, 2, 40.0, true),
    ] {
        Diff::new(entry!(0x00bb_41e0, tree_pass::update(Ptr,u32,u32,u32,u32,u32,u32) -> u32))
            .with(check)
            .setup(move |e, _| {
                e.map(0x011f_4000, 0x1000);
                e.map(0x011f_9000, 0x1000);
                for target in [
                    CHECK_CREATE_RENDER_PASS_ARRAY,
                    RENDER_PASS_ARRAY_ADD,
                    SET_ALPHA,
                ] {
                    e.register(target, |_, _| Ret::default());
                }
                e.register(INTERPOLATE_004B3AB0, |_, a| {
                    assert_eq!(&a[..4], &args![0.0f32, 1.0f32, 40.0f32, 20.0f32]);
                    let distance = f32::from_bits(a[4]);
                    assert!((20.0..40.0).contains(&distance));
                    ((40.0 - distance) / 20.0).into_ret()
                });
                e.register(CRT_SQRT_00EC6040, |_, a| Ret {
                    st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
                    ..Ret::default()
                });
                let camera = e.mem.alloc(0x200);
                e.set_global(CAMERA_011F91C8, camera);
                let bound = e.mem.alloc(0x10);
                e.mem.set_f32(bound, x);
                e.mem.set_f32(bound + 0xc, 5.31);
                let geometry = e.mem.alloc(0xc0);
                e.mem.set_u32(geometry + 0x20, bound);
                if has_property {
                    let property = e.mem.alloc(0x40);
                    e.mem.set_f32(property + 0x3c, 0.5);
                    e.mem.set_u32(geometry + 0xa4, property);
                }
                let this = e.mem.alloc(0x40);
                e.mem.set_f32(this + 0x34, old);
                e.mem.set_u32(this + 0x38, 1);
                let array = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x3c, array);
                e.set_global(FADE_END_011F9474, 20.0f32);
                e.set_global(FADE_LIMIT_011F9478, 40.0f32);
                e.mem.set_f32(bound + 4, 0.321);
                e.mem.set_f32(0x011f_9470, 55.0);
                e.mem.set_u32(geometry + 0xbc, high);
                vec![this, geometry, key, 0, high, 0, 0]
            })
            .run()
            .assert_same();
    }
}
