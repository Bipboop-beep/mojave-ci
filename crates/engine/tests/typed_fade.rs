//! The differential test of the fade node's `OnVisible` (`engine_typed::culling::fade`) against its
//! translation. The world: a fade node with its distances, fades, radius, type and frame counter; a
//! culling process whose camera has a position and a LOD adjust; the fade statics (on, the
//! multipliers, times, thresholds, distance multiplier, most increment), the frame time and the fade
//! counter; the most-alpha callback (none, or one answering the case's alpha).
//!
//! What stands in: the alpha set down the subtree, the accumulator's kind test, the alpha grouping,
//! the callback and the process's `Process` (slot 0x44, logged per child). `NiNode::OnVisible` runs
//! typed: with no world bound (the grouping's default bound), a bound of radius 0 or a real one, and a
//! child, so the call log shows where the grouping stops against the children's walk.
//! The float getters and `_CIsqrt` are left out of the translation's calls: the typed code does their
//! work in place.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::culling::{self, fade};

const LOG: u32 = 0x0300_0000;
const CALLBACK: u32 = 0x00ff_6000;
const PROCESS_STAND_IN: u32 = 0x00ff_7000;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const TWO: u32 = 0x4000_0000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x700 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, TAG, a.first().copied().unwrap_or(0));
    for w in a.iter().skip(1) {
        log(e, TAG | 0x1000_0000, *w);
    }
    ret(e.mem.u32(LOG + 0x3c00 + 4 * (TAG & 0xff)))
}

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn bits(case: &Case, i: usize) -> u32 {
    case.f32(i).to_bits()
}

/// The multipliers per type: positive ones, a zero (type 3) and a negative one (type 7).
const MULTIPLIERS: [u32; 11] = [
    ONE,
    HALF,
    TWO,
    0,
    0x4040_0000,
    ONE,
    ONE,
    0xbf80_0000,
    ONE,
    ONE,
    ONE,
];

#[test]
fn culling_fade_on_visible() {
    // Fading on; the flags (0x8000, 0x4000, 0x10000000 in turn); the type; the frame counter against
    // the node's (snap or not); the radius (under or over 600); the most alpha (no callback, 0, a half,
    // 1, just under 1); floats for the camera's distance, the current fade and the frame time; the
    // accumulator's answer; the node's bound and child; the distance multiplier; the LOD adjust; the
    // near and far distances (near below, equal to and above far).
    Diff::new(entry!(0x00b4_e490, fade::on_visible(Ptr<_>, Ptr<_>)))
        .goes_by_address(&[0x00b6_3090, 0x00b6_3500, 0x00b6_bb30])
        .fade(
            &[
                Input::Flag,
                Input::Of(&[0, 0x8000, 0x4000, 0x1000_0000, 0x1000_4000]),
                Input::Of(&[0, 1, 3, 6, 7, 8, 10]),
                Input::Flag,
                Input::Flag,
                Input::Of(&[0, 1, 2, 3, 4]),
                Input::F32,
                Input::F32Swept(HALF),
                Input::F32Swept(0x3c88_8889),
                Input::Flag,
                Input::Of(&[0, 1, 2]),
                Input::Of(&[ONE, 0x3fc0_0000, 0x3f40_0000]),
                Input::Of(&[ONE, TWO]),
                Input::Of(&[0, 1, 2]),
            ],
            1200,
        )
        .run()
        .assert_same();
}

/// The alpha grouping on every case: fading on, the node faded in (flag 0x4000, a positive type,
/// seen last frame: no snap), a most alpha strictly between 0 and 1 and the accumulator saying yes,
/// with no world bound (the default bound), one of radius 0, and a real one walking its child: the
/// grouping's start, the alpha and fades it sets, and its stop after the child's walk compared.
#[test]
fn culling_fade_on_visible_groups_alphas() {
    Diff::new(entry!(0x00b4_e490, fade::on_visible(Ptr<_>, Ptr<_>)))
        .goes_by_address(&[0x00b6_3090, 0x00b6_3500, 0x00b6_bb30])
        .fade(
            &[
                Input::Of(&[1]),
                Input::Of(&[0x4000, 0x1000_4000]),
                Input::Of(&[0, 1, 7]),
                Input::Of(&[0]),
                Input::Flag,
                Input::Of(&[2, 4]),
                Input::F32,
                Input::F32Swept(HALF),
                Input::F32Swept(0x3c88_8889),
                Input::Of(&[1]),
                Input::Of(&[0, 1, 2]),
                Input::Of(&[ONE, 0x3f40_0000]),
                Input::Of(&[ONE, TWO]),
                Input::Of(&[0, 1, 2]),
            ],
            400,
        )
        .run()
        .assert_same();
}

/// The fade node's comparison set up over `inputs` (each test runs it).
trait Fade {
    fn fade(self, inputs: &[Input], max_cases: usize) -> Diff;
}

impl Fade for Diff {
    fn fade(self, inputs: &[Input], max_cases: usize) -> Diff {
        self.family(&culling::CULLING)
            .family(&leaf::LEAVES)
            // `_CIsqrt` and the two float getters: the typed function does them in place.
            .ignore_calls(&[0x00ec_6040, 0x0040_ebd0, 0x0040_4010])
            .inputs(inputs)
            .max_cases(max_cases)
            .float_sweep(64)
            .setup(|e, case: &Case| {
                e.map(LOG, 0x4000);
                for page in [
                    0x011a_d000,
                    0x011f_6000,
                    0x011f_9000,
                    0x011f_4000,
                    0x011f_a000,
                    0x0101_d000,
                    0x0101_7000,
                ] {
                    e.map(page, 0x1000);
                }
                for (addr, f) in [
                    (
                        0x00b6_bb30u32,
                        logged::<0x01> as fn(&mut Engine, &[u32]) -> Ret,
                    ),
                    (0x0043_b300, logged::<0x02>),
                    (0x00b6_3500, logged::<0x03>),
                    (0x00b6_3090, logged::<0x04>),
                    (PROCESS_STAND_IN, logged::<0x06>),
                ] {
                    e.register(addr, f);
                }
                // `_CIsqrt`: the root of the double it is handed, in ST0 (the C runtime's own error
                // path on a NaN reaches statics this test does not lay out).
                e.register(0x00ec_6040, |_, a| Ret {
                    st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
                    ..Ret::default()
                });
                // The statics.
                e.mem.set_u8(0x011a_d7b4, case.word(0) as u8);
                words(e, 0x011a_d7b8, &MULTIPLIERS);
                words(
                    e,
                    0x011a_d7e4,
                    &[
                        ONE,
                        TWO,
                        0x3e80_0000,
                        0x3f40_0000,
                        case.word(11),
                        0x3e00_0000,
                    ],
                );
                e.mem.set_u32(0x011f_63a0, bits(case, 8));
                e.mem.set_u32(0x011f_9138, 100);
                e.mem.set_u32(0x0101_df44, 0x3e4c_cccd);
                e.mem.set_u32(0x0101_786c, 0x4416_0000);
                // The most-alpha callback: none, or one answering 0, a half or 1 (in ST0).
                fn most_alpha<const ALPHA: u32>(e: &mut Engine, a: &[u32]) -> Ret {
                    log(e, 0x05, a[0]);
                    Ret {
                        st0: f64::from(f32::from_bits(ALPHA)),
                        ..Ret::default()
                    }
                }
                let callback: Option<fn(&mut Engine, &[u32]) -> Ret> = match case.word(5) {
                    1 => Some(most_alpha::<0>),
                    2 => Some(most_alpha::<HALF>),
                    3 => Some(most_alpha::<ONE>),
                    4 => Some(most_alpha::<0x3f7f_0000>),
                    _ => None,
                };
                if let Some(callback) = callback {
                    e.register(CALLBACK, callback);
                    e.mem.set_u32(0x011f_9134, CALLBACK);
                }
                // The accumulator's kind test answers on its own input (the grouping needs a most alpha
                // strictly between 0 and 1 and a yes).
                e.mem.set_u32(LOG + 0x3c00 + 8, case.word(9));
                // The accumulator holder.
                let holder = e.mem.alloc(0x10);
                let accumulator = e.mem.alloc(0x40);
                e.mem.set_u32(holder + 8, accumulator);
                e.mem.set_u32(0x011f_4748, holder);
                // The camera and the process.
                let camera = e.mem.alloc(0x120);
                words(e, camera + 0x8c, &[bits(case, 6), ONE, 0]);
                e.mem.set_u32(camera + 0x110, case.word(12));
                let process = e.mem.alloc(0xc8);
                let process_vtable = e.mem.alloc(0x100);
                e.mem.set_u32(process_vtable + 0x44, PROCESS_STAND_IN);
                e.mem.set_u32(process, process_vtable);
                e.mem.set_u32(process + 0xc, camera);
                // The node: no world bound, one of radius 0 (walks nothing) or a real one; one child.
                let node = e.mem.alloc(0xe4);
                let vtable = e.mem.alloc(0x100);
                e.mem.set_u32(vtable + 0xd4, 0x00b4_e490);
                e.mem.set_u32(node, vtable);
                e.mem.set_u32(node + 0x30, case.word(1));
                words(e, node + 0x8c, &[0, 0, 0]);
                let (near, far) = [
                    (0x4120_0000, 0x42c8_0000),
                    (0x4248_0000, 0x4248_0000),
                    (0x42c8_0000, 0x4120_0000),
                ][case.word(13) as usize];
                words(e, node + 0xac, &[near, far]);
                if case.word(10) != 0 {
                    let bound = e.mem.alloc(0x10);
                    let radius = if case.word(10) == 2 { ONE } else { 0 };
                    words(e, bound, &[0, 0, 0, radius]);
                    e.mem.set_u32(node + 0x20, bound);
                }
                let child = e.mem.alloc(0xc8);
                let slots = e.mem.alloc(4);
                e.mem.set_u32(slots, child);
                e.mem.set_u32(node + 0xa0, slots);
                e.mem.set_u16(node + 0xa4, 1);
                e.mem.set_u16(node + 0xa6, 1);
                e.mem.set_u32(node + 0xb8, bits(case, 7));
                e.mem.set_u32(
                    node + 0xbc,
                    if case.word(4) == 1 {
                        0x4120_0000
                    } else {
                        0x4500_0000
                    },
                );
                e.mem.set_u32(node + 0xc4, case.word(2));
                e.mem
                    .set_u32(node + 0xc8, if case.word(3) == 1 { 50 } else { 99 });
                vec![node, process]
            })
    }
}

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn fade_node(e: &mut Engine) -> u32 {
    let node = e.mem.alloc(0xe4);
    e.mem.write(node, &[0x6b; 0xe4]);
    e.mem.set_u32(node + 0x30, 0xffff_ffff);
    words(
        e,
        node + 0xac,
        &[TWO, 0x4120_0000, ONE, HALF, 0x4040_0000, 0x3e90_0123, 8, 79],
    );
    e.mem.set_u32(node + 0x20, 0);
    node
}

fn camera_pair(e: &mut Engine, kind: u32) -> (u32, u32) {
    e.map(0x011a_d000, 4096);
    words(e, 0x011a_d7b8, &MULTIPLIERS);
    e.mem.set_u32(0x011a_d7f4, ONE);
    let node = fade_node(e);
    e.mem.set_u32(node + 0xc4, kind);
    let camera = e.mem.alloc(0x114);
    e.mem.set_u32(camera + 0x110, 0x3f80_0b03);
    words(e, camera + 0x8c, &[0xbf80_0001, 0x3fe1_8007, 0x3fa1_b291]);
    words(e, node + 0x8c, &[0x4010_0083, 0xbf73_91ab, 0x403b_1234]);
    (node, camera)
}

fn make_fade(e: &mut Engine, alloc: bool) {
    e.map(0x0101_6000, 4096);
    e.mem.set_u32(0x0101_6970, 0x7fa1_2345);
    e.register_double(0x00aa_13e0, move |e, a| {
        if !alloc {
            return ret(0);
        }
        let at = e.mem.alloc(a[0]);
        e.mem.write(at, &vec![0xac; a[0] as usize]);
        ret(at)
    });
    e.register(0x00a5_ecb0, |e, a| {
        e.mem.set_u32(a[0] + 0x30, u32::MAX);
        ret(a[0])
    });
    e.register(0x00a5_dc80, |e, a| {
        e.mem.set_u32(a[1] + 0x30, 0xcfff_4bcf);
        ret(0)
    });
}

fn parent_chain(e: &mut Engine, head: u32, count: u32) {
    let mut previous = head;
    for i in 0..count {
        let next = e.mem.alloc(8);
        words(e, previous, &[0x7070 + i, next]);
        previous = next;
    }
    words(e, previous, &[0xabcd, 0]);
    e.register(0x00aa_4060, |e, a| {
        assert_eq!(e.mem.u32(a[1]), 0);
        ret(0)
    });
}

fn fade_statics(e: &mut Engine, count: u32) -> u32 {
    e.map(0x011f_9000, 4096);
    e.map(0x0109_b000, 4096);
    let alpha = e.mem.alloc(0x1c);
    let vt = e.mem.alloc(8);
    e.mem.set_u32(vt + 4, CALLBACK);
    words(e, alpha, &[vt, count]);
    e.register(CALLBACK, |_, _| ret(0));
    if count != 0 {
        e.mem.set_u32(0x011f_9154, alpha);
    }
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    alpha
}

#[test]
fn node_stream_and_lod_type() {
    Diff::new(entry!(0x00b4_dec0, fade::set_lod_type(Ptr, u32)))
        .family(&culling::CULLING)
        .inputs(&[Input::Of(&[0, 9, u32::MAX])])
        .setup(|e, c| vec![fade_node(e), c.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_dee0, fade::load_binary(Ptr, u32)))
        .family(&culling::CULLING)
        .goes_by_address(&[0x00a5_dd40])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let value = c.word(0);
            e.register_double(0x00a5_dd40, move |_, _| ret(value));
            vec![fade_node(e), e.mem.alloc(12)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_def0,fade::register_streamables(Ptr,u32) -> bool))
        .family(&culling::CULLING)
        .goes_by_address(&[0x00a5_e5b0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let value = c.word(0);
            e.register_double(0x00a5_e5b0, move |_, _| ret(value));
            vec![fade_node(e), e.mem.alloc(12)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_df10, fade::save_binary(Ptr, u32)))
        .family(&culling::CULLING)
        .goes_by_address(&[0x00a5_e880])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let value = c.word(0);
            e.register_double(0x00a5_e880, move |_, _| ret(value));
            vec![fade_node(e), e.mem.alloc(12)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_df20,fade::is_equal(Ptr,u32) -> u32))
        .family(&culling::CULLING)
        .goes_by_address(&[0x00a5_e600])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let value = c.word(0);
            e.register_double(0x00a5_e600, move |_, _| ret(value));
            vec![fade_node(e), e.mem.alloc(12)]
        })
        .run()
        .assert_same();
}

#[test]
fn parent_lists_and_moving_sound() {
    Diff::new(entry!(0x00b4_df30, fade::clear_parents(Ptr)))
        .family(&culling::CULLING)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let head = e.mem.alloc(8);
            parent_chain(e, head, c.word(0));
            vec![head]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_e1e0, fade::destroy(Ptr)))
        .family(&culling::CULLING)
        .goes_by_address(&[0x00a5_e930])
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let node = fade_node(e);
            parent_chain(e, node + 0xd4, c.word(0));
            parent_chain(e, node + 0xdc, 2);
            e.register(0x00a5_e930, |_, _| ret(0));
            vec![node]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_dfb0, fade::mark_moving_sound(u32)))
        .family(&culling::CULLING)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let object = e.mem.alloc(4);
            let vt = e.mem.alloc(20);
            e.mem.set_u32(object, vt);
            e.mem.set_u32(vt + 16, CALLBACK);
            let node = if c.word(0) == 2 { fade_node(e) } else { 0 };
            if node != 0 {
                e.mem.set_u32(node + 0x30, 0x8153);
            }
            e.register_double(CALLBACK, move |_, _| ret(node));
            vec![if c.word(0) == 0 { 0 } else { object }]
        })
        .run()
        .assert_same();
}

#[test]
fn fade_construction_and_clone() {
    Diff::new(entry!(0x00b4_e150,fade::construct(Ptr) -> Ptr))
        .family(&culling::CULLING)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00aa_13e0, 0x00a5_ecb0, 0x00a5_dc80])
        .setup(|e, _| {
            make_fade(e, true);
            vec![fade_node(e)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_eaa0,fade::create() -> Ptr))
        .family(&culling::CULLING)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00aa_13e0, 0x00a5_ecb0, 0x00a5_dc80])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            make_fade(e, c.word(0) != 0);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_e3f0,fade::create_clone(Ptr,u32) -> Ptr))
        .family(&culling::CULLING)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00aa_13e0, 0x00a5_ecb0, 0x00a5_dc80])
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            make_fade(e, c.word(0) != 0);
            vec![fade_node(e), e.mem.alloc(32)]
        })
        .run()
        .assert_same();
}

#[test]
fn fade_alpha_and_anim_name() {
    Diff::new(entry!(0x00b4_df80,fade::most_alpha(u32) -> f32))
        .family(&culling::CULLING)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x011f_9000, 4096);
            if c.word(0) != 0 {
                e.mem.set_u32(0x011f_9134, CALLBACK);
                e.register(CALLBACK, |_, _| Ret {
                    st0: 0.723456789,
                    ..Ret::default()
                });
            }
            vec![fade_node(e)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_e270, fade::init_sdm()))
        .family(&culling::CULLING)
        .goes_by_address(&[0x00aa_13e0, 0x00a5_c200])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
        .expect_stops(|c| c.word(1) == 0)
        .setup(|e, c| {
            let alpha = fade_statics(e, c.word(0));
            let mode = c.word(1);
            e.register_double(0x00aa_13e0, move |e, a| {
                ret(match mode {
                    0 => 0,
                    1 => alpha,
                    _ => e.mem.alloc(a[0]),
                })
            });
            e.register(0x00a5_c200, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            let allocate = c.word(2) != 0;
            e.register_double(0x00aa_3e40, move |e, a| {
                ret(if allocate { e.mem.alloc(a[1]) } else { 0 })
            });
            e.register(0x00a5_b690, |_, _| ret(0x45fa));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_e380, fade::shutdown_sdm()))
        .family(&culling::CULLING)
        .inputs(&[Input::Of(&[0, 1, 2]); 2])
        .setup(|e, c| {
            fade_statics(e, c.word(0));
            e.register(0x00aa_4060, |_, _| ret(0));
            if c.word(1) != 0 {
                let name = e.mem.alloc(4);
                let handle = e.mem.alloc(16);
                e.mem.set_u32(handle, 2);
                e.mem.set_u32(name, handle + 8);
                e.mem.set_u32(0x011f_913c, name);
                if c.word(1) == 1 {
                    e.mem.set_u32(0x0109_b220, handle + 8);
                }
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn distance_clamps_and_camera_limits() {
    Diff::new(entry!(0x00b4_dfd0, fade::set_range(Ptr, f32, f32)))
        .goes_by_address(&[0x00b6_bb30])
        .family(&culling::CULLING)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0, 3, 0x0100_0001, u32::MAX]),
            Input::Of(&[0, 0x4040_0000, 0x7f81_2345]),
            Input::Of(&[ONE, 0x4120_0000, 0x7f83_1000]),
        ])
        .setup(|e, c| {
            e.map(0x011f_9000, 4096);
            e.mem.set_u32(0x011f_914c, c.word(0));
            vec![fade_node(e), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_e030,fade::within_limit(Ptr,Ptr,f32) -> bool))
        .family(&culling::CULLING)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00ec_6040, 0x00b6_bb30])
        .inputs(&[
            Input::Of(&[0, 1, 3, 7, 9, 10, 11, u32::MAX]),
            Input::Of(&[0xbf11_2345, 0x3f81_2345, 0x4120_0012, 0x7fc0_1234]),
        ])
        .setup(|e, c| {
            let (node, camera) = camera_pair(e, c.word(0));
            e.register(0x00ec_6040, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
                ..Ret::default()
            });
            vec![node, camera, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_eb10,fade::check_radius(Ptr,Ptr,u32) -> bool))
        .family(&culling::CULLING)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x0045_7990, 0x00b6_bb30])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 10, 11, u32::MAX]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        ])
        .setup(|e, c| {
            let (node, camera) = camera_pair(e, c.word(0));
            let mode = c.word(1);
            e.map(0x010a_9000, 4096);
            e.map(0x011f_9000, 4096);
            e.mem.set_u8(0x011a_d7b4, u8::from(mode != 0));
            e.mem.set_f32(0x011a_d7f0, 0.35);
            e.mem.set_u32(0x011f_9138, 100);
            e.mem.set_f32(0x010a_90a0, 1.0);
            e.mem
                .set_f32(0x010a_90a4, if mode < 3 { 8.0 } else { 15.0 });
            if mode == 2 {
                e.mem.set_u32(node + 0xc8, 80);
            }
            if mode & 1 != 0 {
                let bound = e.mem.alloc(16);
                e.mem.set_u32(node + 0x20, bound);
                e.mem.set_f32(bound + 12, 3.625);
            }
            let length = [0.0, 3.75, 6.25, -1.0, 0.25, 4.125, 8.51, 33.25][mode as usize];
            e.register_double(0x0045_7990, move |e, a| {
                assert_ne!(e.mem.u32(a[0]), e.mem.u32(a[0] + 8));
                Ret {
                    st0: length,
                    ..Ret::default()
                }
            });
            e.register(0x00b6_bb30, |_, _| ret(0));
            vec![node, camera, 0x487]
        })
        .run()
        .assert_same();
}

#[test]
fn viewer_distances_flags_and_extra_data() {
    Diff::new(entry!(0x00b4_ed70, fade::viewer_strings(Ptr, Ptr)))
        .family(&culling::CULLING)
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[
            0x00a5_ea70,
            0x00a7_d330,
            0x00a7_d550,
            0x00a7_d4d0,
            0x00a7_d370,
            0x0096_ae90,
            0x00a5_bdd0,
        ])
        .inputs(&[Input::Flag; 2])
        .setup(|e, c| {
            let node = fade_node(e);
            let strings = e.mem.alloc(16);
            let data = e.mem.alloc(64);
            e.mem.set_u32(strings + 4, data);
            e.mem
                .set_u16(strings + 8, if c.word(0) == 0 { 0 } else { 16 });
            e.mem.set_u16(strings + 14, 3);
            e.map(0x011f_9000, 4096);
            e.map(0x0102_3000, 4096);
            e.map(0x0120_2000, 4096);
            e.mem.set_u32(0x011f_9140, 0x09ca_1344);
            e.mem.set_u32(0x0120_2ddc, 0x0c23_7180);
            e.mem
                .set_f64(0x0102_31b0, if c.word(0) == 0 { 2.0 } else { 10.0 });
            e.mem.set_u32(node + 0x30, 0x0101_4000);
            e.register(0x00a5_ea70, |_, _| ret(0));
            e.register(0x0040_6d00, |_, _| ret(0));
            e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
            for address in [0x00a7_d330, 0x00a7_d550, 0x00a7_d4d0, 0x00a7_d370] {
                e.register(address, |e, _| ret(e.mem.alloc(8)));
            }
            e.register(0x0096_ad30, |e, a| {
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                ret(0)
            });
            e.register(0x0096_ae90, |e, a| {
                e.mem
                    .set_u32(e.mem.u32(a[0] + 4) + 4 * a[1], e.mem.u32(a[2]));
                e.mem.set_u16(a[0] + 10, (a[1] + 1) as u16);
                ret(0)
            });
            let extra = if c.word(1) == 0 {
                0
            } else {
                let obj = e.mem.alloc(4);
                let vt = e.mem.alloc(100);
                e.mem.set_u32(obj, vt);
                e.mem.set_u32(vt + 96, CALLBACK);
                e.register(CALLBACK, |_, _| ret(0));
                obj
            };
            e.register_double(0x00a5_bdd0, move |_, _| ret(extra));
            vec![node, strings]
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
}
