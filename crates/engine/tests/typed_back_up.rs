//! Direction, navmesh results and JIP's separate distance hooks for the two package paths.
use engine as _;
use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Case, Diff, Input},
    leaf,
};
use engine_typed::ai::back_up;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
fn reference(e: &mut Engine, x: f32, y: f32) -> u32 {
    let object = e.mem.alloc(0x80);
    let table = e.mem.alloc(0x1f8);
    e.mem.set_u32(object, table);
    e.mem.set_u32(table + 0x1f4, 0x00ff_11e0);
    e.mem.set_f32(object + 4, x);
    e.mem.set_f32(object + 8, y);
    object
}
fn setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    for page in [0x011f_4000, 0x0101_3000, 0x0101_7000, 0x0102_2000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(0x0101_3dc0, 300.0);
    e.mem.set_f64(0x0101_7cf8, 1e-6);
    e.mem.set_f32(0x0102_226c, 200.0);
    e.register(0x00ff_11e0, |_, a| (a[0] + 4).into_ret());
    if c.word(0) != 0 {
        e.set_jip_patches(jip_patches::INSTALLED);
    }
    if c.word(0) != 1 {
        e.on_site(SiteSlot::new(Owner::Jip, 0x009e_d3f8), |_, _| {
            Some(50.0f32.to_bits())
        });
        e.on_site(SiteSlot::new(Owner::Jip, 0x009e_d528), |_, _| {
            Some(75.0f32.to_bits())
        });
    }
    e.register_double(0x0057_5d70, |_, _| 17u32.into_ret());
    e.register_double(0x006d_7110, |e, a| {
        e.mem.set_f32(a[4] + 8, 123.0);
        1u32.into_ret()
    });
    e.register(0x0043_90c0, |e, a| {
        for off in [0, 4, 8] {
            e.mem.set_u32(a[0] + off, e.mem.u32(a[1] + off));
        }
        a[0].into_ret()
    });
    let actor = reference(e, 100.0, 0.0);
    let other = match c.word(1) {
        0 => 0,
        1 => reference(e, 0.0, 0.0),
        2 => actor,
        _ => reference(e, 13.2, 45.0),
    };
    vec![
        e.mem.alloc(12),
        if c.word(2) == 0 { 0 } else { actor },
        other,
    ]
}
#[test]
fn interior_point() {
    Diff::new(entry!(0x009e_d380, back_up::interior_point(u32, u32, u32) -> u32))
        .family(&leaf::LEAVES)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0043_9ef0, 0x0043_9e90, 0x0045_7990, 0x006d_7110])
        .goes_by_address(&[0x0057_5d70])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(setup)
        .run()
        .assert_same();
}
#[test]
fn exterior_point() {
    Diff::new(entry!(0x009e_d4b0, back_up::exterior_point(u32, u32, u32) -> u32))
        .family(&leaf::LEAVES)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0043_9ef0, 0x0043_9e90, 0x0045_7990, 0x006d_7110])
        .goes_by_address(&[0x0057_5d70])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(setup)
        .goes_by_address(&[0x0043_90c0])
        .run()
        .assert_same();
}
#[test]
fn initialize() {
    const SETTERS: &[u32] = &[
        0x0067_0fc0,
        0x0082_6b40,
        0x0082_6b90,
        0x0067_f3c0,
        0x0067_f410,
        0x0067_f1f0,
        0x0067_1d30,
        0x0067_0b30,
        0x0067_2fc0,
        0x007b_3fa0,
        0x0068_00b0,
        0x0068_0110,
        0x0067_4d70,
    ];
    Diff::new(entry!(0x009e_d0d0, back_up::initialize(Ptr, u32, u32, u32)))
        .family(&leaf::LEAVES)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x0043_9ef0, 0x0043_9e90, 0x0045_7990, 0x006d_7110])
        .goes_by_address(&[0x0057_5d70])
        .control_words(ROUNDING_BY_THREAD)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .goes_by_address(SETTERS)
        .goes_by_address(&[0x0040_1000, 0x0067_f030, 0x0067_ff70])
        .inputs(&[
            Input::Of(&[0, 2]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 12, 16]),
        ])
        .setup(|e, c| {
            let args = setup(e, c);
            let package = e.mem.alloc(0x90);
            let dest = e.mem.alloc(0x10);
            e.mem.set_u32(package + 0x30, dest);
            let cell = if c.word(3) == 0 {
                0
            } else {
                let p = e.mem.alloc(0x30);
                e.mem.set_u8(p + 0x24, u8::from(c.word(3) == 1));
                p
            };
            let fail_size = c.word(4);
            e.register_double(0x0040_1000, move |e, a| {
                if a[0] == fail_size {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            for addr in [0x0067_f030, 0x0067_ff70] {
                e.register_double(addr, |_, a| a[0].into_ret());
            }
            for &addr in SETTERS {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![package, args[1], cell, args[2]]
        })
        .goes_by_address(&[0x0043_90c0])
        .run()
        .assert_same();
}
