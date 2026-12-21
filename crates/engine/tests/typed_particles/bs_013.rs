//! Bethesda particle controllers and modifiers from bs-013.
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
use super::cp9_support::{
    make_stream, make_viewer_strings, setup_cp9_world, CP9_BY_ADDRESS, CP9_SCRATCH,
};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
#[path = "../bs_test_support/mod.rs"]
mod bs_support;
use bs_support::{copy_fields_input, logged, Log};
mod bspsysmultitargetemitterctlr_cases {
    use super::*;
    use engine_typed::particles::{bspsysmultitargetemitterctlr, PARTICLES};
    const NI_NEW: u32 = 0x00aa_13e0;
    const NI_DELETE: u32 = 0x00aa_1460;
    const NI_ALLOC: u32 = 0x00aa_1070;
    const NI_FREE: u32 = 0x00aa_10f0;
    const STREAM_LOAD_SHORT_00A30370: u32 = 0x00a3_0370;
    const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
    const FLOAT_MAX: u32 = 0x010c_2d4c;
    const DOUBLE_ZERO: u32 = 0x0101_2060;
    const MATH_00EC9130: u32 = 0x00ec_9130;
    const AGES_ADD_00C1C240: u32 = 0x00c1_c240;
    const MAX_PER_TARGET: u32 = 0x011a_fa9c;
    const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
    const STREAM_SAVE_SHORT: u32 = 0x00a3_03a0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
    const NI_GET_VIEWER_STRING_SHORT: u32 = 0x00a7_d490;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    const RTTI: u32 = 0x0120_3340;
    use bspsysmultitargetemitterctlr::BSPSysMultiTargetEmitterCtlr;
    mod tests {
        use super::*;

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_link_object_matches() {
            Diff::new(entry!(
                0x00c5_cc90,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_link_object(
                    Ptr, Ptr
                )
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                vec![e.mem.alloc(0x100), make_stream(e, 0x1402_0007, &[])]
            })
            .run()
            .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c5cea0_matches() {
            Diff::new(entry!(0x00c5_cea0,bspsysmultitargetemitterctlr::fn_00c5cea0(Ptr) -> u32))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod emitter_tests {
        use super::*;
        fn word(value: u32) -> Ret {
            Ret {
                eax: value,
                ..Ret::default()
            }
        }
        fn controller(e: &mut Engine) -> (Ptr<C>, u32, u32) {
            globals(e);
            let this = e.new_object::<C>();
            let master = e.mem.alloc(0xe0);
            e.mem.set_u16(master + 0xb8, 1);
            let particles = e.mem.alloc(0x70);
            e.mem.set_f32(particles + 0x64, 7.0);
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(node + 8, particles);
            e.mem.set_u32(master + 0xac, node);
            e.mem.set_u32(master + 0xc0, node);
            e.set(this, C::pMasterParticleSystem, master);
            let target = e.mem.alloc(0xe0);
            e.mem.set_f32(target + 0xd4, 0.5);
            e.set(this, C::m_pkTarget, target);
            let emitter = e.mem.alloc(0x60);
            let mut slots = vec![0u32; 0xb0 / 4];
            slots[0xa4 / 4] = EMITTER_EMIT;
            slots[0xac / 4] = EMITTER_SET_SYSTEM;
            e.put_vtable(0x0002_0000, &slots);
            e.mem.set_u32(emitter, 0x0002_0000);
            e.mem.set_f32(emitter + 0x50, 3.0);
            e.mem.set_u32(emitter + 0x54, 0x4444);
            e.set(this, C::m_pkModifier, emitter);
            e.set(this, C::m_uFlags, 8);
            e.set(this, C::usMaxFullEmitters, 3);
            let interpolator = e.mem.alloc(0x10);
            let mut slots = vec![0u32; 0xa0 / 4];
            slots[0x9c / 4] = INTERPOLATOR_RATE;
            e.put_vtable(0x0002_1000, &slots);
            e.mem.set_u32(interpolator, 0x0002_1000);
            e.mem.set_u32(this.addr() + 0x34, interpolator);
            e.mem.set_u32(0x0002_1008, 0x0001_0040);
            e.register(0x0001_0040, |_, _| word(0x011f_3738));
            e.register(INTERPOLATOR_RATE, |e, a| {
                assert_eq!(a[1], 0);
                e.mem.set_f32(a[3], 10.0);
                word(1)
            });
            e.register(MATH_00EC9130, |_, a| {
                let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                let y = f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32);
                st0(x % y)
            });
            e.register(EMITTER_SET_SYSTEM, |_, _| Ret::default());
            e.register(EMITTER_EMIT, |e, a| {
                assert_eq!(e.mem.f32(a[0] + 0x50), 7.0);
                Ret::default()
            });
            (this, emitter, particles)
        }
        type C = BSPSysMultiTargetEmitterCtlr;
        const INTERPOLATOR_RATE: u32 = 0x0001_0010;
        const EMITTER_SET_SYSTEM: u32 = 0x0001_0020;
        const EMITTER_EMIT: u32 = 0x0001_0030;

        fn st0(value: f64) -> Ret {
            Ret {
                st0: value,
                ..Ret::default()
            }
        }
        fn globals(e: &mut Engine) {
            e.map(0x010c_2000, 0x1000);
            e.set_global(FLOAT_MAX, f32::MAX);
            e.map(0x0101_2000, 0x100);
            e.set_global(DOUBLE_ZERO, 0.0f64);
            e.map(0x011a_f000, 0x1000);
            e.set_global(MAX_PER_TARGET, 100u16);
        }

        #[test]
        fn fn_00c5c400_matches() {
            Diff::new(entry!(
                0x00c5_c400,
                bspsysmultitargetemitterctlr::fn_00c5c400(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                )
                    -> Ptr<BSPSysMultiTargetEmitterCtlr>
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let this = e.new_object::<C>();
                e.mem.write(this.addr() + 0x5c, &[0xcd; 8]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5c440_matches() {
            Diff::new(entry!(
                0x00c5_c440,
                bspsysmultitargetemitterctlr::fn_00c5c440(Ptr<BSPSysMultiTargetEmitterCtlr>)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let this = e.new_object::<C>();
                e.mem.write(this.addr() + 0x5c, &[0xcd; 8]);

                e.set(this, C::pMasterParticleSystem, 5);
                e.mem.set_u32(this.addr(), 0);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_update_matches() {
            Diff::new(entry!(
                0x00c5_c470,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_update(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
            ))
            .goes_by_address(&[0x00c5_c790])
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
            ])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let (this, _, _) = controller(e);
                let master = e.get(this, C::pMasterParticleSystem);
                let time = e.mem.alloc(4);
                e.mem.set_f32(time, 2.0);
                e.set(this, C::m_fStartTime, (-f32::MAX).to_bits());
                e.set(this, C::m_fLastTime, 1.0f32.to_bits());
                e.set(this, C::m_fFrequency, 1.0f32.to_bits());
                e.set(this, C::m_fHiKeyTime, 4.0f32.to_bits());
                e.set(this, C::m_fLastScaledTime, 0.25f32.to_bits());
                match c.word(0) {
                    0 => {
                        e.mem.set_u16(master + 0xb8, 0);
                        e.mem.set_u32(time, 0x7f80_1234);
                    }
                    1 => {}
                    2 => {
                        e.mem.set_f32(time, 2.103_567);
                        e.set(this, C::m_fFrequency, 0.731_255f32.to_bits());
                    }
                    3 => e.set(this, C::m_pkTarget, 0),
                    4 => e.set(this, C::m_pkModifier, 0),
                    5 => e.set(this, C::m_uFlags, 0x80),
                    6 | 7 => {
                        e.mem.set_f32(time, 1.0);
                        if c.word(0) == 7 {
                            e.set(this, C::m_uFlags, 0x88);
                        }
                    }
                    8 => {
                        e.set(this, C::m_fLastTime, (-f32::MAX).to_bits());
                        e.set(this, C::m_fHiKeyTime, 0);
                        e.set(this, C::m_fLastScaledTime, (-f32::MAX).to_bits());
                    }
                    9 => {
                        // Reverse time resets the previous scaled time before wrapping into range.
                        e.mem.set_f32(time, 0.125);
                        e.set(this, C::m_fStartTime, 0);
                    }
                    10 => e.mem.set_u32(this.addr() + 0x34, 0),
                    11 => e.register(INTERPOLATOR_RATE, |_, _| word(0x100)),
                    12 | 13 => {
                        let wrapped = c.word(0) == 12;
                        if wrapped {
                            e.set(this, C::m_fLastScaledTime, 2.75f32.to_bits());
                        }
                        e.register_double(INTERPOLATOR_RATE, move |e, a| {
                            e.set(this, C::m_fHiKeyTime, 2.5f32.to_bits());
                            e.set(this, C::m_fLastScaledTime, 0.625f32.to_bits());
                            e.set(this, C::m_fScaledTime, 1.375f32.to_bits());
                            e.mem.set_f32(a[3], 3.125);
                            word(1)
                        });
                        e.register_double(0x00c5_c790, move |e, a| {
                            let expected = if wrapped { 2.5f32 } else { 1.375f32 };
                            assert_eq!(a[2], expected.to_bits());
                            assert_eq!(
                                &a[3..],
                                &[0.625f32.to_bits(), 0, 2.5f32.to_bits(), 3.125f32.to_bits()]
                            );
                            e.set(this, C::m_fScaledTime, 0x7f80_1234);
                            Ret::default()
                        });
                    }
                    _ => {
                        // The remainder call separates two reads of the comparison constant.
                        e.register(MATH_00EC9130, |e, _| {
                            e.set_global(DOUBLE_ZERO, 1.5f64);
                            st0(1.0)
                        });
                        e.register(0x00c5_c790, |_, a| {
                            assert_eq!(a[2], 5.0f32.to_bits());
                            Ret::default()
                        });
                    }
                }
                args![this, time].to_vec()
            })
            .goes_by_address(&[0x00ec_9130, 0x0063_9b60, 0x0055_9450])
            .control_words(super::super::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_emit_particles_matches() {
            Diff::new(entry!(
                0x00c5_c790,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_emit_particles(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    f32,
                    f32,
                    f32,
                    f32,
                    f32,
                    f32,
                )
            ))
            .goes_by_address(&[0x00c5_ce40])
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13,
            ])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let (this, emitter, particles) = controller(e);
                let master = e.get(this, C::pMasterParticleSystem);
                e.register(AGES_ADD_00C1C240, |e, a| {
                    let value = e.mem.u32(a[1]);
                    let used = e.mem.u32(a[0] + 8);
                    e.mem.set_u32(0x0003_0000 + 4 * used, value);
                    e.mem.set_u32(a[0] + 8, used + 1);
                    Ret::default()
                });
                e.map(0x0003_0000, 0x100);
                let mut args = [1.25f32, 1.0, 0.25, 0.0, 4.0, 10.0];
                match c.word(0) {
                    0 => {}
                    1 => args = [1.347, 1.0753, 0.351, 0.111, 3.1, 7.135],
                    2 => e.set(this, C::pMasterParticleSystem, 0),
                    3 => args[5] = 0.0,
                    4 => args[4] = 0.0,
                    5 => args[1] = 0.0,
                    6 => args[2] = 4.0,
                    7 => e.mem.set_u16(master + 0xb8, 0),
                    8 => args[1] = 0.25,
                    9 => {
                        args[1] = 5.0;
                        args[2] = -0.5;
                        e.set_global(MAX_PER_TARGET, 3u16);
                    }
                    10 => {
                        e.set(this, C::usMaxFullEmitters, 1);
                        e.mem.set_u16(master + 0xb8, 3);
                        args[5] = 1.25;
                    }
                    11 => e.set(this, C::usMaxFullEmitters, 0),
                    12 => {
                        // Skip empty and disabled nodes. Only the two live visits consume the quota.
                        let first = e.mem.u32(master + 0xc0);
                        let empty = e.mem.alloc(0xc);
                        let disabled = e.mem.alloc(0xc);
                        let inactive = e.mem.alloc(0x70);
                        e.mem.set_u32(inactive + 0x30, 1);
                        e.mem.set_u32(empty, disabled);
                        e.mem.set_u32(disabled, first);
                        e.mem.set_u32(disabled + 8, inactive);
                        e.mem.set_u32(master + 0xc0, empty);
                        e.mem.set_u16(master + 0xb8, 2);
                        e.mem.set_u32(emitter + 0x50, 0x7f80_3456);
                        e.register_double(EMITTER_SET_SYSTEM, move |e, a| {
                            e.mem.set_u32(a[0] + 0x54, a[1]);
                            if a[1] == particles {
                                e.mem.set_f32(particles + 0x64, 3.75);
                                e.set(this, C::m_kParticleAges, 0x0003_0000);
                            }
                            Ret::default()
                        });
                        e.register(EMITTER_EMIT, |e, a| {
                            assert_eq!(e.mem.f32(a[0] + 0x50), 3.75);
                            assert_eq!(a[3], 0x0003_0000);
                            Ret::default()
                        });
                    }
                    _ => args[5] = f32::from_bits(0x7f80_4321),
                }
                let [age, end, last, low, span, rate] = args;
                args![this, age, end, last, low, span, rate].to_vec()
            })
            .goes_by_address(&[0x00c1_c240])
            .control_words(super::super::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5cbb0_matches() {
            Diff::new(entry!(0x00c5_cbb0, bspsysmultitargetemitterctlr::fn_00c5cbb0() -> Ptr<C>))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
                .setup(|e, c| {
                    setup_cp9_world(e);
                    let block = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x64) };
                    e.register_double(NI_NEW, move |_, _a| word(block));
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_load_binary_matches() {
            Diff::new(entry!(
                0x00c5_cc30,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_load_binary(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 0x8002])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let this = e.new_object::<C>();
                let most = c.word(0) as u16;
                e.register_double(STREAM_LOAD_SHORT_00A30370, move |e, a| {
                    e.mem.set_u16(a[1], most);
                    Ret::default()
                });
                e.register(STREAM_RESOLVE_LINK_ID, |_, _| word(0x9000));
                args![this, make_stream(e, 0x1402_0007, &[])].to_vec()
            })
            .goes_by_address(&[0x00a3_0370])
            .goes_by_address(&[STREAM_RESOLVE_LINK_ID])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c5_ce10,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_scalar_deleting_destructor(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    u32,
                )
                    -> Ptr<
                    BSPSysMultiTargetEmitterCtlr,
                >
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Of(&[2, 3])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let this = e.new_object::<C>();
                e.register(NI_DELETE, |_, _| Ret::default());

                args![this, c.word(0)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5ce40_matches() {
            Diff::new(entry!(0x00c5_ce40,bspsysmultitargetemitterctlr::fn_00c5ce40(Ptr) -> u32))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
                .setup(|e, c| {
                    setup_cp9_world(e);
                    let master = e.mem.alloc(0xe0);
                    let second = e.mem.alloc(0xc);
                    e.mem.set_u32(second + 8, 0x22);
                    let first = e.mem.alloc(0xc);
                    e.mem.set_u32(first, second);
                    e.mem.set_u32(first + 8, 0x11);
                    e.mem.set_u32(master + 0xac, first);
                    e.mem
                        .set_u32(master + 0xc0, if c.word(0) == 0 { first } else { second });
                    args![master].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c1beb0_matches() {
            Diff::new(entry!(
                0x00c1_beb0,
                bspsysmultitargetemitterctlr::fn_00c1beb0(Ptr, u32)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 2, 3, 4])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let set = e.mem.alloc(0xc);
                let old = e.mem.alloc(8);
                e.mem.set_f32(old, 1.5);
                e.mem.set_u32(old + 4, 0x7f80_0001);
                e.mem.set_u32(set, old);
                e.mem.set_u32(set + 4, 2);
                e.mem.set_u32(set + 8, 2);
                e.register(NI_ALLOC, |e, a| word(e.mem.alloc(a[0])));
                e.register(NI_FREE, |_, _| Ret::default());

                if c.word(0) == 3 {
                    e.mem.set_u32(set + 8, 0);
                }
                args![set, c.word(0)].to_vec()
            })
            .goes_by_address(&[0x00aa_1070, 0x00aa_10f0])
            .control_words(super::super::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }
    }
    mod n068_tests {
        use super::*;
        fn controller(e: &mut Engine, master: u32, most: u16) -> Controller {
            let this = e.new_object::<BSPSysMultiTargetEmitterCtlr>();
            e.set(
                this,
                BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem,
                master,
            );
            e.set(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters, most);
            this
        }
        type Controller = Ptr<BSPSysMultiTargetEmitterCtlr>;

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_create_clone_matches() {
            Diff::new(entry!(
                0x00c5_ca90,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_create_clone(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    u32,
                )
                    -> Ptr<
                    BSPSysMultiTargetEmitterCtlr,
                >
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let log = Log::default();
                let block = e.mem.alloc(0x64);
                e.mem.write(block, &[0xab; 0x64]);
                logged(e, &log, NI_NEW, block);
                let this = controller(e, 0x7000, 12);
                args![this, e.mem.alloc(0x100)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn failed_emitter_clone_still_copies_into_null() {
            Diff::new(entry!(
                0x00c5_ca90,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_create_clone(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    u32,
                )
                    -> Ptr<
                    BSPSysMultiTargetEmitterCtlr,
                >
            ))
            .setup(|e, _| {
                e.register(NI_NEW, |_, _| Ret::default());
                e.register(0x00c5_cb20, |_, a| {
                    assert_eq!(&a[1..], &[0, 0x5555]);
                    Ret::default()
                });
                args![controller(e, 0x7000, 12), 0x5555u32].to_vec()
            })
            .goes_by_address(&[NI_NEW, 0x00c5_cb20])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_process_clone_matches() {
            Diff::new(entry!(
                0x00c5_cb50,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_process_clone(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    u32,
                )
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let this = controller(e, 0x7000, 1);
                let clone = controller(e, 0x7000, 1);
                let cloning = e.mem.alloc(8);
                e.register_double(CLONE_MAP_LOOKUP, move |e, a| {
                    if a[1] == this.addr() {
                        e.mem.set_u32(a[2], clone.addr());
                        let next = a[0] + 0x10;
                        e.mem.set_u32(cloning, next);
                        e.set(
                            this,
                            BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem,
                            0x7001,
                        );
                        return 1u32.into_ret();
                    }
                    if a[1] == 0x7001 {
                        assert_eq!(a[0], e.mem.u32(cloning));
                        e.mem.set_u32(a[2], 0x7100);
                        return 1u32.into_ret();
                    }
                    0u32.into_ret()
                });

                e.mem.set_u32(cloning, 0x9900);
                args![this, cloning].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_register_streamables_matches() {
            Diff::new(entry!(
                0x00c5_ccb0,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_register_streamables(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
                    -> bool
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0x100, 0x101])])
            .setup(|e, c| {
                setup_cp9_world(e);
                e.mem.set_u32(CP9_SCRATCH + 8, c.word(0));
                vec![e.mem.alloc(0x100), make_stream(e, 0x1402_0007, &[])]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_save_binary_matches() {
            Diff::new(entry!(
                0x00c5_cce0,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_save_binary(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let log = Log::default();
                logged(e, &log, STREAM_SAVE_SHORT, 0);
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0x30, 0x0040_6500);
                logged(e, &log, 0x0040_6500, 0);
                let stream = e.mem.alloc(4);
                e.mem.set_u32(stream, vtable);
                let this = controller(e, 0x7000, 3);
                args![this, stream].to_vec()
            })
            .goes_by_address(&[0x00a3_03a0])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_is_equal_matches() {
            Diff::new(entry!(
                0x00c5_cd20,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_is_equal(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                )
                    -> bool
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let this = controller(e, 0x7000, 3);
                e.mem.set_u32(CP9_SCRATCH + 8, u32::from(c.word(0) != 0));
                let other = match c.word(0) {
                    1 => controller(e, 0x7001, 3),
                    2 => controller(e, 0x7000, 4),
                    _ => controller(e, 0x7000, 3),
                };
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_multi_target_emitter_ctlr_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c5_cd80,
                bspsysmultitargetemitterctlr::bs_psys_multi_target_emitter_ctlr_get_viewer_strings(
                    Ptr<BSPSysMultiTargetEmitterCtlr>,
                    Ptr,
                )
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                e.map(RTTI, 4);
                e.set_global::<u32>(RTTI, 0x0101_0000);
                e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
                e.register(NI_GET_VIEWER_STRING_POINTER, |_, a| {
                    (a[0] + a[1]).into_ret()
                });
                e.register(NI_GET_VIEWER_STRING_SHORT, |_, a| (a[0] + a[1]).into_ret());
                let log = Log::default();
                let l = log.clone();
                e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                    l.borrow_mut().push((0, vec![a[0], e.mem.u32(a[1])]));
                    Ret::default()
                });
                let this = controller(e, 0x7000, 3);
                args![this, make_viewer_strings(e, 32, 0, 4)].to_vec()
            })
            .goes_by_address(&[0x0096_a610])
            .run()
            .assert_same();
        }
    }
}
mod bspsyssimplecolormodifier_cases {
    use super::*;
    use engine_typed::particles::{bspsyssimplecolormodifier, PARTICLES};
    const FADE_IN: u32 = 0x48;
    const STREAM_READ_FLOAT: u32 = 0x00a2_6df0;
    const COLOR_A_LOAD_BINARY: u32 = 0x00a6_9800;
    const NI_ALLOCATE: u32 = 0x00aa_13e0;
    const NI_SIZED_DELETE: u32 = 0x00aa_1460;
    const STREAM_SAVE_FLOAT: u32 = 0x00a3_da50;
    const COLOR_A_SAVE_BINARY: u32 = 0x00a6_98a0;
    const COLOR_A_EQUAL: u32 = 0x004a_4cc0;
    const COLOR_A_GET_VIEWER_STRING: u32 = 0x00a6_9720;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    const RTTI: u32 = 0x0120_4390;
    const PERCENT_SCALE: u32 = 0x0101_7a40;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c60910_matches() {
            Diff::new(entry!(
                0x00c6_0910,
                bspsyssimplecolormodifier::fn_00c60910(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                vec![e.mem.alloc(0x100), make_stream(e, 0x1402_0007, &[])]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c60930_matches() {
            Diff::new(entry!(0x00c6_0930,bspsyssimplecolormodifier::fn_00c60930(Ptr, Ptr) -> u8))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .setup(|e, _| {
                    setup_cp9_world(e);
                    // The double sets bit 8 too: only the low byte (AL) is the result.
                    let argument = make_stream(e, 0x1402_0007, &[]);
                    args![e.mem.alloc(0x100), argument].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c60d40_matches() {
            Diff::new(entry!(0x00c6_0d40,bspsyssimplecolormodifier::fn_00c60d40(Ptr) -> u32))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c60240_matches() {
            Diff::new(entry!(0x00c6_0240,bspsyssimplecolormodifier::fn_00c60240(Ptr) -> Ptr))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .setup(|e, _| {
                    setup_cp9_world(e);
                    let this = e.mem.alloc(0x60);
                    e.mem.write(this, &[0xaa; 0x60]);
                    args![this].to_vec()
                })
                .control_words(super::super::ROUNDING_BY_THREAD)
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00c60700_matches() {
            Diff::new(entry!(
                0x00c6_0700,
                bspsyssimplecolormodifier::fn_00c60700(Ptr, Ptr, u32)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .control_words(super::super::ROUNDING_BY_THREAD)
            .setup(|e, _| {
                setup_cp9_world(e);
                let this = e.mem.alloc(0x60);
                for b in 0x18..0x60 {
                    e.mem.set_u8(this + b, b as u8);
                }
                e.mem.set_u32(this + FADE_IN, 0x7f80_0001);
                let destination = e.mem.alloc(0x60);
                args![this, destination, e.mem.alloc(0x100)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c607d0_matches() {
            Diff::new(entry!(0x00c6_07d0,bspsyssimplecolormodifier::fn_00c607d0() -> Ptr))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .inputs(&[engine_core::typed::diff::Input::Flag])
                .setup(|e, c| {
                    setup_cp9_world(e);
                    let log = Log::default();
                    let block = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x60) };
                    logged(e, &log, NI_ALLOCATE, block);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_create_clone_matches() {
            Diff::new(entry!(
                0x00c6_0670,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_create_clone(
                    Ptr,
                    u32,
                ) -> Ptr
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, c| {
                setup_cp9_world(e);
                let log = Log::default();
                let block = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x60) };
                logged(e, &log, NI_ALLOCATE, block);
                let this = e.mem.alloc(0x60);
                args![this, e.mem.alloc(0x100)].to_vec()
            })
            .expect_stops(|c| c.word(0) == 0)
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_load_binary_matches() {
            Diff::new(entry!(
                0x00c6_0850,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_load_binary(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let log = Log::default();
                for address in [STREAM_READ_FLOAT, COLOR_A_LOAD_BINARY] {
                    logged(e, &log, address, 0);
                }
                let this = e.mem.alloc(0x60);
                args![this, make_stream(e, 0x1402_0007, &[])].to_vec()
            })
            .goes_by_address(&[0x00a2_6df0])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c6_0d10,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_scalar_deleting_destructor(
                    Ptr,
                    u32,
                ) -> Ptr
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, c| {
                setup_cp9_world(e);
                let log = Log::default();
                logged(e, &log, NI_SIZED_DELETE, 0);
                args![e.mem.alloc(0x100), c.word(0)].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n068_tests {
        use super::*;
        fn modifier(e: &mut Engine) -> u32 {
            let this = e.mem.alloc(0x60);
            for (i, field) in (1u32..).zip([0x48, 0x4c, 0x50, 0x54, 0x58, 0x5c]) {
                e.mem.set_f32(this + field, i as f32 * 0.125);
            }
            this
        }

        #[test]
        fn bs_psys_simple_color_modifier_save_binary_matches() {
            Diff::new(entry!(
                0x00c6_0950,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_save_binary(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let log = Log::default();
                logged(e, &log, STREAM_SAVE_FLOAT, 0);
                logged(e, &log, COLOR_A_SAVE_BINARY, 0);
                vec![e.mem.alloc(0x100), make_stream(e, 0x1402_0007, &[])]
            })
            .goes_by_address(&[0x00a3_da50])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_is_equal_matches() {
            Diff::new(entry!(
                0x00c6_0a10,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_is_equal(Ptr, u32) -> bool
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .control_words(super::super::ROUNDING_BY_THREAD)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
            ])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let this = modifier(e);
                let other = modifier(e);
                let case = c.word(0);
                if (1..=6).contains(&case) {
                    e.mem.set_u32(
                        other + FADE_IN + 4 * (case - 1),
                        if case == 3 {
                            0x7f80_0001
                        } else {
                            (-0.371_f32).to_bits()
                        },
                    );
                }
                if case == 10 {
                    e.mem.set_u32(other + 0x10, 1);
                }
                let mut color = 6;
                e.register_double(COLOR_A_EQUAL, move |_, _| {
                    color += 1;
                    u32::from(case != color).into_ret()
                });
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_simple_color_modifier_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c6_0b20,
                bspsyssimplecolormodifier::bs_psys_simple_color_modifier_get_viewer_strings(
                    Ptr, Ptr
                )
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, c| {
                setup_cp9_world(e);
                let log = Log::default();
                e.map(RTTI, 4);
                e.set_global::<u32>(RTTI, 0x0101_0000);
                e.map(PERCENT_SCALE, 8);
                e.mem.set_f64(PERCENT_SCALE, 100.0);
                e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
                logged(e, &log, NI_GET_VIEWER_STRING_FLOAT, 0x7000);
                e.register(COLOR_A_GET_VIEWER_STRING, |_, a| (a[0] + a[1]).into_ret());
                let change_scale = c.word(0) != 0;
                let l = log.clone();
                e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                    l.borrow_mut().push((0, vec![a[0], e.mem.u32(a[1])]));
                    if change_scale {
                        let current = e.mem.f64(PERCENT_SCALE);
                        e.mem.set_f64(PERCENT_SCALE, current - 0.125);
                    }
                    Ret::default()
                });
                let this = modifier(e);
                if c.word(0) != 0 {
                    e.mem.set_f32(this + 0x48, 0.127_931);
                    e.mem.set_f32(this + 0x5c, -0.378_341);
                }
                args![this, make_viewer_strings(e, 32, 0, 4)].to_vec()
            })
            .goes_by_address(&[0x0096_a610])
            .control_words(super::super::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }
    }
}
mod bspsysstripupdatemodifier_cases {
    use super::*;
    use engine_typed::particles::{bspsysstripupdatemodifier, PARTICLES};
    const UPDATE_DELTA_TIME: u32 = 0x18;
    const NI_ALLOCATE: u32 = 0x00aa_13e0;
    const NI_SIZED_DELETE: u32 = 0x00aa_1460;
    const STREAM_READ_WORD: u32 = 0x00a2_6df0;
    const STREAM_SAVE_WORD: u32 = 0x00a3_da50;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
    const RTTI: u32 = 0x0120_4388;
    mod tests {
        use super::*;

        #[test]
        fn fn_00c5ff90_matches() {
            Diff::new(entry!(
                0x00c5_ff90,
                bspsysstripupdatemodifier::fn_00c5ff90(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                vec![e.mem.alloc(0x100), make_stream(e, 0x1402_0007, &[])]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5ffb0_matches() {
            Diff::new(entry!(0x00c5_ffb0,bspsysstripupdatemodifier::fn_00c5ffb0(Ptr, Ptr) -> u8))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .setup(|e, _| {
                    setup_cp9_world(e);
                    // The double sets bit 8 too: only the low byte (AL) is the result.
                    let argument = make_stream(e, 0x1402_0007, &[]);
                    args![e.mem.alloc(0x100), argument].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod constant_getter_tests {
        use super::*;

        #[test]
        fn fn_00c600f0_matches() {
            Diff::new(entry!(0x00c6_00f0,bspsysstripupdatemodifier::fn_00c600f0(Ptr) -> u32))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod n068_tests {
        use super::*;

        #[test]
        fn fn_00c5fee0_matches() {
            Diff::new(entry!(0x00c5_fee0,bspsysstripupdatemodifier::fn_00c5fee0() -> Ptr))
                .family(&PARTICLES)
                .goes_by_address(CP9_BY_ADDRESS)
                .inputs(&[engine_core::typed::diff::Input::Flag])
                .setup(|e, c| {
                    setup_cp9_world(e);
                    let log = Log::default();
                    logged(e, &log, NI_SIZED_DELETE, 0);
                    let block = e.mem.alloc(0x1c);
                    logged(e, &log, NI_ALLOCATE, if c.word(0) == 0 { 0 } else { block });
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00c6_00c0,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_scalar_deleting_destructor(
                    Ptr,
                    u32,
                ) -> Ptr
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, c| {
                setup_cp9_world(e);
                let log = Log::default();
                logged(e, &log, NI_SIZED_DELETE, 0);
                let block = e.mem.alloc(0x1c);
                logged(e, &log, NI_ALLOCATE, block);
                e.mem.set_u32(block, 0);
                vec![block, c.word(0)]
            })
            .run()
            .assert_same();
        }

        #[test]
        fn failed_strip_clone_still_copies_into_null() {
            Diff::new(entry!(
                0x00c5_fe30,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_create_clone(
                    Ptr,
                    u32,
                ) -> Ptr
            ))
            .setup(|e, _| {
                e.register(NI_ALLOCATE, |_, _| Ret::default());
                e.register(0x00c5_fec0, |_, a| {
                    assert_eq!(&a[1..], &[0, 0x5555]);
                    Ret::default()
                });
                vec![e.mem.alloc(0x1c), 0x5555]
            })
            .goes_by_address(&[NI_ALLOCATE, 0x00c5_fec0])
            .run()
            .assert_same();
        }
        #[test]
        fn bs_psys_strip_update_modifier_create_clone_matches() {
            Diff::new(entry!(
                0x00c5_fe30,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_create_clone(
                    Ptr,
                    u32,
                ) -> Ptr
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let log = Log::default();
                let block = e.mem.alloc(0x1c);
                logged(e, &log, NI_ALLOCATE, block);
                let this = e.mem.alloc(0x1c);
                e.mem.set_f32(this + UPDATE_DELTA_TIME, 0.5);
                args![this, e.mem.alloc(0x100)].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_initialize_matches() {
            Diff::new(entry!(
                0x00c5_fd70,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_initialize(Ptr, u32, u16)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let data = crate::strip_and_mesh::make_strip_data(e, 8, 4, 8, true);
                args![e.mem.alloc(0x1c), data, 0x0005_0007u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_update_matches() {
            Diff::new(entry!(
                0x00c5_fda0,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_update(Ptr, f32, u32)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let data = crate::strip_and_mesh::make_strip_data(e, 3, 4, 3, true);
                let this = e.mem.alloc(0x1c);
                e.mem.set_f32(this + UPDATE_DELTA_TIME, 0.5);
                if c.word(0) == 2 {
                    e.mem.set_u16(data + 0x50, 0);
                }
                if c.word(0) != 1 {
                    return args![this, 3.0f32, data].to_vec();
                }
                // The first point passes the strict half-second threshold only when rounded up.
                let strips = e.mem.u32(data + 0x7c);
                e.mem.set_f32(strips + 0x1c, 0.249_999_99);
                e.mem.set_f32(strips + 0x3c, 0.375);
                e.mem.set_f32(strips + 0x5c, 0.0625);
                args![this, 0.75f32, data].to_vec()
            })
            .control_words(super::super::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5ff60_matches() {
            Diff::new(entry!(
                0x00c5_ff60,
                bspsysstripupdatemodifier::fn_00c5ff60(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let log = Log::default();
                logged(e, &log, STREAM_READ_WORD, 0);
                logged(e, &log, STREAM_SAVE_WORD, 0);
                vec![e.mem.alloc(0x100), make_stream(e, 0x1402_0007, &[])]
            })
            .goes_by_address(&[0x00a2_6df0])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00c5ffd0_matches() {
            Diff::new(entry!(
                0x00c5_ffd0,
                bspsysstripupdatemodifier::fn_00c5ffd0(Ptr, Ptr)
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                let log = Log::default();
                logged(e, &log, STREAM_READ_WORD, 0);
                logged(e, &log, STREAM_SAVE_WORD, 0);
                let pair = vec![e.mem.alloc(0x100), make_stream(e, 0x1402_0007, &[])];
                e.call(0x00c5_ff60, &pair);
                pair
            })
            .goes_by_address(&[0x00a3_da50])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_is_equal_matches() {
            Diff::new(entry!(
                0x00c6_0000,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_is_equal(
                    Ptr,
                    u32,
                ) -> bool
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .control_words(super::super::ROUNDING_BY_THREAD)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let this = e.mem.alloc(0x1c);
                let other = e.mem.alloc(0x1c);
                e.mem.set_f32(this + UPDATE_DELTA_TIME, 0.25);
                let case = c.word(0);
                e.register_double(0x00a5_d470, move |_, _| (case != 3).into_ret());
                e.mem.set_f32(
                    other + UPDATE_DELTA_TIME,
                    match case {
                        1 => 0.375,
                        2 => f32::from_bits(0x7f80_1234),
                        _ => 0.25,
                    },
                );
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_psys_strip_update_modifier_get_viewer_strings_matches() {
            Diff::new(entry!(
                0x00c6_0050,
                bspsysstripupdatemodifier::bs_psys_strip_update_modifier_get_viewer_strings(
                    Ptr, Ptr
                )
            ))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .control_words(super::super::ROUNDING_BY_THREAD)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0x7f80_0001,
                0x3eaa_aaab,
            ])])
            .setup(|e, c| {
                setup_cp9_world(e);
                let log = Log::default();
                e.map(RTTI, 4);
                e.set_global::<u32>(RTTI, 0x0101_0000);
                e.register(NI_GET_VIEWER_STRING, |_, a| (a[0] + 1).into_ret());
                logged(e, &log, NI_GET_VIEWER_STRING_FLOAT, 0x7000);
                let l = log.clone();
                e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                    l.borrow_mut().push((0, vec![a[0], e.mem.u32(a[1])]));
                    Ret::default()
                });
                let this = e.mem.alloc(0x1c);
                e.mem.set_u32(this + UPDATE_DELTA_TIME, c.word(0));
                args![this, make_viewer_strings(e, 32, 0, 4)].to_vec()
            })
            .goes_by_address(&[0x0096_a610])
            .run()
            .assert_same();
        }
    }
}
mod edges {
    use super::*;
    use engine_typed::particles::{
        bspsysmultitargetemitterctlr as multi, bspsysstripupdatemodifier as strip, PARTICLES,
    };
    use multi::BSPSysMultiTargetEmitterCtlr;
    #[test]
    fn copy_fields() {
        Diff::new(entry!(
            0x00c5_cb20,
            multi::fn_00c5cb20(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                u32,
            )
        ))
        .family(&PARTICLES)
        .goes_by_address(CP9_BY_ADDRESS)
        .setup(|e, _| {
            setup_cp9_world(e);
            copy_fields_input(e)
        })
        .run()
        .assert_same();
        Diff::new(entry!(0x00c5_fec0, strip::fn_00c5fec0(Ptr, Ptr, u32)))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                copy_fields_input(e)
            })
            .run()
            .assert_same();
    }
    #[test]
    fn strip_lifetime() {
        Diff::new(entry!(0x00c5_fd30,strip::fn_00c5fd30(Ptr)->Ptr))
            .family(&PARTICLES)
            .goes_by_address(CP9_BY_ADDRESS)
            .setup(|e, _| {
                setup_cp9_world(e);
                vec![e.mem.alloc(28)]
            })
            .run()
            .assert_same();
        Diff::new(entry!(
            0x00c5_fd50,
            strip::bs_psys_strip_update_modifier_destructor(Ptr)
        ))
        .family(&PARTICLES)
        .goes_by_address(CP9_BY_ADDRESS)
        .setup(|e, _| {
            setup_cp9_world(e);
            vec![e.mem.alloc(28)]
        })
        .run()
        .assert_same();
    }
}
