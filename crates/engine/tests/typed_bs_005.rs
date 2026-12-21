//! Differential fixtures adapted from the corresponding engine-bs unit tests.
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::bs_audio::BSAudio;
mod bsgamesound_cases {
    use super::*;
    use engine_typed::bs_audio::{bsgamesound, BS_AUDIO};
    const AUDIO_INSTANCE: u32 = 0x011f_6d98;
    const AUDIO_MANAGER_INSTANCE: u32 = 0x00ad_9060;
    const DEFAULT_MAX_DISTANCE: u32 = 0x0102_23ec;
    const DEFAULT_MIN_DISTANCE: u32 = 0x0101_b268;
    const DEFAULT_DISTANCE_TO_LISTENER: u32 = 0x0101_6970;
    const ZERO: u32 = 0x0101_2060;
    const MINUS_ONE: u32 = 0x0101_a6b0;
    const SHORTEST_WINDOW: u32 = 0x0103_4200;
    const BS_RANDOM_CONSTRUCT: u32 = 0x00aa_5140;
    const BS_RANDOM_UNSIGNED_INT: u32 = 0x00aa_5230;
    const BS_GAME_SOUND_DESTRUCTOR: u32 = 0x00ae_93f0;
    const HEAP_FREE: u32 = 0x00aa_4060;
    const PRIORITY: u32 = 0x188;
    use bsgamesound::BSGameSound;
    mod tests {
        use super::*;
        use std::cell::RefCell;
        use std::rc::Rc;
        fn audio_engine(e: &mut Engine, with_callback: bool) {
            e.map(0x011f_6000, 0x1000);
            let audio = e.mem.alloc(0x38);
            e.put_vtable(0x0090_0000, &[0, 0, 0, 0, 0, 0, 0x0090_1000, 0]);
            e.mem.set_u32(audio, 0x0090_0000);
            e.register(0x0090_1000, |_, _| Ret::default());
            if with_callback {
                e.mem.set_u32(audio + 0x28, 0x0090_2000);
                e.register(0x0090_2000, |e, a| {
                    let end = a[0] + e.mem.cstr(a[0]).len() as u32;
                    e.mem.set_cstr(end, b"x.wav");
                    Ret::default()
                });
            }
            e.set_global(AUDIO_INSTANCE, audio);
        }
        fn window_engine(e: &mut Engine) {
            for page in [0x0101_2000, 0x0101_a000, 0x0103_4000] {
                e.map(page, 0x1000);
            }
            e.set_global(ZERO, 0.0f64);
            e.set_global(MINUS_ONE, -1.0f64);
            e.set_global(SHORTEST_WINDOW, 0.09375f64);
        }
        type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

        #[test]
        fn bs_game_sound_set_filename_matches() {
            Diff::new(entry!(
                0x00ae_9460,
                bsgamesound::bs_game_sound_set_filename(Ptr<BSGameSound>, Ptr, u8) -> bool
            ))
            .family(&BS_AUDIO)
            .inputs(&[
                engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5]),
                engine_core::typed::diff::Input::Flag,
            ])
            .setup(|e, c| {
                let mode = c.word(0);
                audio_engine(e, mode == 2 || mode == 5);
                let sound = e.new_object::<BSGameSound>();
                let name = match mode {
                    3 => 0,
                    4 => sound.addr() + 0x36,
                    _ => e.mem.alloc(16),
                };
                if name != 0 {
                    let bytes: &[u8] = match mode {
                        1 | 5 => b"fx/",
                        2 => b"fx\\",
                        _ => b"a\\b.wav",
                    };
                    e.mem.set_cstr(name, bytes);
                }
                if mode == 5 {
                    e.set(sound, BSGameSound::iDirectoryHash, 0x7654);
                }
                vec![sound.addr(), name, c.word(1)]
            })
            .goes_by_address(&[0x00ec_65a6, 0x00ec_6130])
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae95e0_matches() {
            Diff::new(entry!(
                0x00ae_95e0,
                bsgamesound::fn_00ae95e0(Ptr<BSGameSound>)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                for page in [0x0101_6000, 0x0101_b000, 0x0102_2000] {
                    e.map(page, 0x1000);
                }
                e.set_global(DEFAULT_MAX_DISTANCE, 1500.0f32);
                e.set_global(DEFAULT_MIN_DISTANCE, 50.0f32);
                e.set_global(DEFAULT_DISTANCE_TO_LISTENER, f32::MAX);
                let sound = e.new_object::<BSGameSound>();
                e.mem.write(sound.addr(), &[0xffu8; 0x198]);
                args![sound].to_vec()
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_copy_matches() {
            Diff::new(entry!(
                0x00ae_97a0,
                bsgamesound::bs_game_sound_copy(Ptr<BSGameSound>, Ptr<BSGameSound>, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                audio_engine(e, false);
                let manager = e.mem.alloc(0x200);
                e.mem.set_u32(manager + 0x180, 41);
                e.register_double(AUDIO_MANAGER_INSTANCE, move |_, _| Ret {
                    eax: manager,
                    ..Ret::default()
                });
                let source = e.new_object::<BSGameSound>();
                e.mem.set_cstr(source.addr() + 0x36, b"s.wav");
                e.set(source, BSGameSound::iSoundHash, 5);
                e.set(source, BSGameSound::iDirectoryHash, 6);
                e.set(source, BSGameSound::iStateFlags, 0x20);
                e.set(source, BSGameSound::iFaderAttenuation, 9);
                e.set(source, BSGameSound::fBeginTime, 0.8125f32.to_bits());
                e.set(source, BSGameSound::fMaxDist, 0xff80_1234);
                e.set(source, BSGameSound::fEndTime, 0x7f80_0001);
                e.set(source, BSGameSound::pSoundPlayContext, 0x1234);
                let sound = e.new_object::<BSGameSound>();
                args![sound, source, 0u32].to_vec()
            })
            .goes_by_address(&[0x00ec_65a6, 0x00ec_6130, 0x00ad_9060])
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9af0_matches() {
            Diff::new(entry!(
                0x00ae_9af0,
                bsgamesound::fn_00ae9af0(Ptr<BSGameSound>)
            ))
            .family(&BS_AUDIO)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, c| {
                let log: Log = Rc::new(RefCell::new(vec![]));
                let l = log.clone();
                e.register_double(0x0090_3000, move |_, a| {
                    l.borrow_mut().push((0x0090_3000, a.to_vec()));
                    Ret::default()
                });
                let sound = e.new_object::<BSGameSound>();
                e.set(
                    sound,
                    BSGameSound::fnPlayedCallback,
                    c.word(0) * 0x0090_3000,
                );
                e.set(sound, BSGameSound::pSoundPlayContext, 0x77);
                e.set(sound, BSGameSound::iDurationInMS, 500);
                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9b50_matches() {
            Diff::new(entry!(
                0x00ae_9b50,
                bsgamesound::fn_00ae9b50(Ptr<BSGameSound>, u32, f32) -> bool
            ))
            .family(&BS_AUDIO)
            .inputs(&[
                engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4]),
                engine_core::typed::diff::Input::Of(&[0, 1, 2]),
                engine_core::typed::diff::Input::F32,
            ])
            .setup(|e, c| {
                window_engine(e);
                let sound = e.new_object::<BSGameSound>();
                let (begin, end) = [
                    (0f32, 0f32),
                    (6., 18.),
                    (18., 6.),
                    (0.031_250_004, 0.125),
                    (0.125, 0.031_250_004),
                ][c.word(0) as usize];
                e.set(sound, BSGameSound::iWeatherFlags, 2);
                e.set(sound, BSGameSound::fBeginTime, begin.to_bits());
                e.set(sound, BSGameSound::fEndTime, end.to_bits());
                vec![sound.addr(), c.word(1), c.f32(2).to_bits()]
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9c50_matches() {
            Diff::new(entry!(
                0x00ae_9c50,
                bsgamesound::fn_00ae9c50(Ptr<BSGameSound>, u8) -> u8
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x1000);
                args![sound, 1u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9cf0_matches() {
            Diff::new(entry!(
                0x00ae_9cf0,
                bsgamesound::fn_00ae9cf0(Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iSoundTypeFlags, 0x2);
                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9d10_matches() {
            Diff::new(entry!(
                0x00ae_9d10,
                bsgamesound::fn_00ae9d10(Ptr<BSGameSound>) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iSoundTypeFlags, 0x2);

                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_calculate_hashes_matches() {
            Diff::new(entry!(
                0x00ae_9d50,
                bsgamesound::bs_game_sound_calculate_hashes(Ptr<BSGameSound>, u8) -> bool
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                audio_engine(e, false);
                let sound = e.new_object::<BSGameSound>();
                e.mem.set_cstr(sound.addr() + 0x36, b"ab");
                args![sound, 0u32].to_vec()
            })
            .goes_by_address(&[0x00ec_6130])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_get_name_hash_matches() {
            Diff::new(entry!(0x00ae_9d80,bsgamesound::bs_game_sound_get_name_hash(Ptr) -> u32))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Flag])
                .setup(|e, c| {
                    if c.word(0) == 0 {
                        return vec![0];
                    }
                    let name = e.mem.alloc(8);
                    e.mem.set_cstr(name, b"a\x80z");
                    vec![name]
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_game_sound_prepare_matches() {
            Diff::new(entry!(
                0x00ae_9de0,
                bsgamesound::bs_game_sound_prepare(Ptr<BSGameSound>) -> bool
            ))
            .family(&BS_AUDIO)
            .inputs(&[
                engine_core::typed::diff::Input::Flag,
                engine_core::typed::diff::Input::Flag,
            ])
            .setup(|e, c| {
                e.map(0x011c_4000, 0x1000);
                e.mem.set_u32(0x011c_4b4c, c.word(1));
                e.register(BS_RANDOM_CONSTRUCT, |_, _| Ret::default());
                e.register(BS_RANDOM_UNSIGNED_INT, |_, a| Ret {
                    eax: a[1] / 2,
                    ..Ret::default()
                });
                e.register(0x0090_4000, |_, _| Ret::default());
                let mut slots = vec![0u32; 28];
                slots[0x6c / 4] = 0x0090_4000;
                e.put_vtable(0x0090_5000, &slots);
                let sound = e.new_object::<BSGameSound>();
                e.mem.set_u32(sound.addr(), 0x0090_5000);
                e.set(sound, BSGameSound::iModifierFlags, 2 * c.word(0));
                e.set(sound, BSGameSound::iDurationInMS, 1000);

                args![sound].to_vec()
            })
            .goes_by_address(&[0x00aa_5140, 0x00aa_5230])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_is_playing_matches() {
            Diff::new(entry!(
                0x00ae_9ef0,
                bsgamesound::bs_game_sound_is_playing(Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);
                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_is_in_decay_matches() {
            Diff::new(entry!(
                0x00ae_9f10,
                bsgamesound::bs_game_sound_is_in_decay(Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);

                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_is_paused_matches() {
            Diff::new(entry!(
                0x00ae_9f30,
                bsgamesound::bs_game_sound_is_paused(Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);

                args![sound].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_get_volume_matches() {
            Diff::new(entry!(
                0x00ae_9f50,
                bsgamesound::bs_game_sound_get_volume(Ptr<BSGameSound>) -> f64
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);

                e.set(sound, BSGameSound::iStateFlags, 0x8_0040);

                e.set(sound, BSGameSound::fCurrentVolume, 0.25f32.to_bits());
                args![sound].to_vec()
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_set_environment_type_matches() {
            Diff::new(entry!(
                0x00ae_9fb0,
                bsgamesound::bs_game_sound_set_environment_type(Ptr<BSGameSound>, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x20);

                e.set(sound, BSGameSound::iStateFlags, 0x8_0040);

                e.set(sound, BSGameSound::fCurrentVolume, 0.25f32.to_bits());

                args![sound, 3u32].to_vec()
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn bs_game_sound_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00ae_9ec0,
                bsgamesound::bs_game_sound_scalar_deleting_destructor(
                    Ptr<BSGameSound>,
                    u32,
                )
                    -> Ptr<BSGameSound>
            ))
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, c| {
                e.register(BS_GAME_SOUND_DESTRUCTOR, |_, _| Ret::default());
                e.register(HEAP_FREE, |_, _| Ret::default());
                let sound = 0x5000u32;

                args![sound, 0xfeu32 | c.word(0)].to_vec()
            })
            .goes_by_address(&[0x00ae_93f0])
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_set_inaudible_matches() {
            Diff::new(entry!(
                0x00ae_9f70,
                bsgamesound::bs_game_sound_set_inaudible(Ptr<BSGameSound>, u8)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let sound = e.new_object::<BSGameSound>();
                e.set(sound, BSGameSound::iStateFlags, 0x101);
                args![sound, 0x101u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_priority_test_matches() {
            Diff::new(entry!(
                0x00ae_9fd0,
                bsgamesound::bs_game_sound_priority_test(Ptr<BSGameSound>, Ptr<BSGameSound>) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let a = e.new_object::<BSGameSound>();
                let b = e.new_object::<BSGameSound>();
                e.mem.set_u32(a.addr() + PRIORITY, 3);
                e.mem.set_u32(b.addr() + PRIORITY, 0xffff_fff0);
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn bs_game_sound_priority_test_ov2_matches() {
            Diff::new(entry!(
                0x00ae_a000,
                bsgamesound::bs_game_sound_priority_test_ov2(Ptr<BSGameSound>, u32) -> u32
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let a = e.new_object::<BSGameSound>();
                let b = e.new_object::<BSGameSound>();
                e.mem.set_u32(a.addr() + PRIORITY, 3);
                e.mem.set_u32(b.addr() + PRIORITY, 0xffff_fff0);

                args![a, 4u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod bsxenonaudio_cases {
    use super::*;
    use engine_typed::bs_audio::{bsxenonaudio, BS_AUDIO};
    const ERROR: u32 = 0x0040_fbe0;
    const MSG_CREATE: u32 = 0x010a_3b10;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aea590_matches() {
            Diff::new(entry!(0x00ae_a590,bsxenonaudio::fn_00aea590(Ptr, i32, u32) -> bool))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 0x8000_4005])])
                .setup(|e, c| {
                    e.register(ERROR, |_, _| Ret::default());

                    args![0x100u32, c.word(0), MSG_CREATE].to_vec()
                })
                .goes_by_address(&[ERROR])
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea730_matches() {
            Diff::new(entry!(0x00ae_a730,bsxenonaudio::fn_00aea730(Ptr, u32) -> Ptr))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let this = e.mem.alloc(100);
                    e.mem.write(this, &[0xcd; 100]);
                    args![this, 0x4444u32].to_vec()
                })
                .control_words(crate::ROUNDING_BY_THREAD)
                .run()
                .assert_same();
        }
    }
}
mod bsxenonaudiolistener_cases {
    use super::*;
    use engine_typed::bs_audio::{bsxenonaudiolistener, BS_AUDIO};
    const HEAP_FREE: u32 = 0x00aa_4060;
    mod tests {
        use super::*;

        #[test]
        fn bs_audio_listener_set_environment_type_matches() {
            Diff::new(entry!(
                0x00ae_ab50,
                bsxenonaudiolistener::bs_audio_listener_set_environment_type(Ptr, u32)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let listener = e.mem.alloc(0x7c);
                args![listener, 6u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aeab70_matches() {
            Diff::new(entry!(0x00ae_ab70,bsxenonaudiolistener::fn_00aeab70(Ptr) -> u32))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let listener = e.mem.alloc(0x7c);
                    e.call(0x00ae_ab50, &args![listener, 6u32]);

                    e.mem.set_u32(listener + 0x44, 9);
                    args![listener].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn bs_audio_listener_get_position_matches() {
            Diff::new(entry!(0x00ae_aad0,bsxenonaudiolistener::bs_audio_listener_get_position(Ptr) -> Ptr)).family(&BS_AUDIO).setup(|_e,_|{


args![0x5000u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn bs_audio_listener_get_front_orientation_matches() {
            Diff::new(entry!(0x00ae_aaf0,bsxenonaudiolistener::bs_audio_listener_get_front_orientation(Ptr) -> Ptr)).family(&BS_AUDIO).setup(|_e,_|{

args![0x5000u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn fn_00aeab10_matches() {
            Diff::new(entry!(0x00ae_ab10,bsxenonaudiolistener::fn_00aeab10(Ptr) -> Ptr))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0x5000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn bs_audio_listener_set_gain_matches() {
            Diff::new(entry!(
                0x00ae_ab30,
                bsxenonaudiolistener::bs_audio_listener_set_gain(Ptr, f32)
            ))
            .family(&BS_AUDIO)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0x3f41_23ab,
                0xc023_1783,
                0x7f80_1313,
                0xff80_6543,
                0x8000_0000,
            ])])
            .setup(|e, c| {
                let listener = e.mem.alloc(0x48);
                args![listener, f32::from_bits(c.word(0))].to_vec()
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn bs_audio_listener_set_rolloff_factor_matches() {
            Diff::new(entry!(
                0x00ae_ab90,
                bsxenonaudiolistener::bs_audio_listener_set_rolloff_factor(Ptr, f32)
            ))
            .family(&BS_AUDIO)
            .inputs(&[engine_core::typed::diff::Input::Of(&[
                0x3f41_23ab,
                0xc023_1783,
                0x7f80_1313,
                0xff80_6543,
                0x8000_0000,
            ])])
            .setup(|e, c| {
                let listener = e.mem.alloc(0x48);
                args![listener, f32::from_bits(c.word(0))].to_vec()
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
        }

        #[test]
        fn bs_audio_listener_scalar_deleting_destructor_matches() {
            Diff::new(entry!(
                0x00ae_abb0,
                bsxenonaudiolistener::bs_audio_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr
            ))
            .family(&BS_AUDIO)
            .inputs(&[engine_core::typed::diff::Input::Of(&[2, 3])])
            .setup(|e, c| {
                e.register(HEAP_FREE, |e, a| {
                    assert_eq!(e.mem.u32(a[1]), 0x010a_3bb4);
                    assert_eq!(e.mem.u32(a[1] + 0x44), 0);
                    Ret::default()
                });
                let listener = e.mem.alloc(0x48);
                e.mem.set_u32(listener, 0x1234);
                e.mem.set_u32(listener + 0x44, 7);
                vec![listener, c.word(0)]
            })
            .run()
            .assert_same();
        }
    }
}
mod audio_defaults_cases {
    use super::*;
    use engine_typed::bs_audio::{audio_defaults, BS_AUDIO};
    const BS_AUDIO_DESTRUCTOR: u32 = 0x00ad_7000;
    const HEAP_FREE: u32 = 0x00aa_4060;
    mod tests {
        use super::*;

        #[test]
        fn fn_00ad87c0_matches() {
            Diff::new(entry!(0x00ad_87c0,audio_defaults::fn_00ad87c0(Ptr) -> u32))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0x5000u32].to_vec())
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00ad8790_matches() {
            Diff::new(entry!(0x00ad_8790,audio_defaults::fn_00ad8790(Ptr, u32) -> Ptr))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Of(&[2, 3])])
                .setup(|e, c| {
                    e.register(BS_AUDIO_DESTRUCTOR, |_, _| Ret::default());
                    e.register(HEAP_FREE, |_, _| Ret::default());
                    args![0x5000u32, c.word(0)].to_vec()
                })
                .goes_by_address(&[0x00ad_7000])
                .run()
                .assert_same();
        }
    }
}
mod audio_maps_cases {
    use super::*;
    use engine_typed::bs_audio::{audio_maps, BS_AUDIO};
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const BS_GAME_SOUND_RESET: u32 = 0x00ae_95e0;
    const QUEUED_MESSAGES_REMOVE_ALL: u32 = 0x00ae_8370;
    use engine_core::types::NiTPointerMap;
    mod tests {
        use super::*;

        #[test]
        fn fn_00ae91f0_matches() {
            Diff::new(entry!(
                0x00ae_91f0,
                audio_maps::fn_00ae91f0(Ptr<NiTPointerMap>)
            ))
            .family(&BS_AUDIO)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                e.register(0x0091_0010, |_, _| Ret::default());
                e.register(0x0091_0018, |_, _| Ret::default());
                e.put_vtable(0x0091_1000, &[0, 0, 0, 0, 0x0091_0010, 0, 0x0091_0018]);
                let map = e.new_object::<NiTPointerMap>();
                e.mem.set_u32(map.addr(), 0x0091_1000);
                let table = e.mem.alloc(12);
                let a = e.mem.alloc(12);
                let b = e.mem.alloc(12);
                let mode = c.word(0);
                let c = e.mem.alloc(12);
                e.mem.set_u32(a, b);
                e.mem.set_u32(table, a);
                e.mem.set_u32(table + 8, c);
                e.set(
                    map,
                    NiTPointerMap::m_uiHashSize,
                    if mode == 0 { 0 } else { 3 },
                );
                e.set(map, NiTPointerMap::m_ppkHashTable, table);
                e.set(map, NiTPointerMap::m_uiCount, 3);

                if mode == 2 {
                    let replacement = e.mem.alloc(4);
                    e.mem.set_u32(replacement, b);
                    e.register_double(0x0091_0010, move |e, words| {
                        if words[1] == a {
                            assert_eq!(e.mem.u32(table), b);
                            e.set(map, NiTPointerMap::m_ppkHashTable, replacement);
                            e.set(map, NiTPointerMap::m_uiHashSize, 1);
                        }
                        Ret::default()
                    });
                }
                args![map].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00ae9290_matches() {
            Diff::new(entry!(0x00ae_9290, audio_maps::fn_00ae9290(Ptr)))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
                .setup(|e, c| {
                    // The import slot is filled from the exe's import table at run
                    // time; here a double decrements.
                    e.register(INTERLOCKED_DECREMENT, |e, a| {
                        let v = e.mem.u32(a[0]).wrapping_sub(1);
                        e.mem.set_u32(a[0], v);
                        Ret {
                            eax: v,
                            ..Ret::default()
                        }
                    });
                    e.register(0x0091_2004, |_, _| Ret::default());
                    e.put_vtable(0x0091_3000, &[0, 0x0091_2004]);
                    let object = e.mem.alloc(8);
                    e.mem.set_u32(object, 0x0091_3000);
                    e.mem.set_u32(object + 4, c.word(0));
                    let slot = e.mem.alloc(4);
                    e.mem.set_u32(slot, if c.word(0) == 0 { 0 } else { object });

                    args![slot].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00ae9360_matches() {
            Diff::new(entry!(0x00ae_9360,audio_maps::fn_00ae9360(Ptr) -> Ptr))
                .setup(|e, _| {
                    e.register(BS_GAME_SOUND_RESET, |_, _| Ret::default());
                    e.register(QUEUED_MESSAGES_REMOVE_ALL, |_, _| Ret::default());
                    let sound = e.mem.alloc(0x198);
                    e.mem.write(sound + 0x18c, &[0xffu8; 12]);

                    args![sound].to_vec()
                })
                .goes_by_address(&[0x00ae_95e0])
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00ae93f0_matches() {
            Diff::new(entry!(0x00ae_93f0, audio_maps::fn_00ae93f0(Ptr)))
                .setup(|e, _| {
                    e.register(BS_GAME_SOUND_RESET, |_, _| Ret::default());
                    e.register(QUEUED_MESSAGES_REMOVE_ALL, |_, _| Ret::default());
                    let sound = e.mem.alloc(0x198);
                    e.mem.write(sound + 0x18c, &[0xffu8; 12]);

                    e.mem.set_u32(sound, 0);
                    args![sound].to_vec()
                })
                .goes_by_address(&[0x00ae_8370])
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00ae92d0_matches() {
            Diff::new(entry!(0x00ae_92d0,audio_maps::fn_00ae92d0(Ptr, u32) -> Ptr))
                .setup(|e, _| {
                    e.register(BS_GAME_SOUND_RESET, |_, _| Ret::default());
                    let sound = e.mem.alloc(0x198);
                    e.mem.write(sound + 0x18c, &[0xffu8; 12]);

                    args![sound, 0x77u32].to_vec()
                })
                .goes_by_address(&[0x00ae_95e0])
                .run()
                .assert_same();
        }
    }
}
mod win_audio_cases {
    use super::*;
    use engine_typed::bs_audio::{win_audio, BS_AUDIO};
    const GET_TICK_COUNT: u32 = 0x00fd_f060;
    const ATEXIT: u32 = 0x00ec_658f;
    const AUDIO_BASE_CONSTRUCTOR: u32 = 0x00ad_6f40;
    const MEMSET: u32 = 0x00ec_61c0;
    const FSEEK: u32 = 0x00ec_b65a;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aea210_matches() {
            Diff::new(entry!(0x00ae_a210, win_audio::fn_00aea210(Ptr)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let this = e.mem.alloc(8);
                    e.mem.write(this, &[0xcd; 8]);
                    // The double copies the vtable word it finds when it runs to `+4`.
                    e.register(0x00ad_7000, |e, a| {
                        let seen = e.mem.u32(a[0]);
                        e.mem.set_u32(a[0] + 4, seen);
                        Ret::default()
                    });

                    args![Ptr::<()>::new(this)].to_vec()
                })
                .goes_by_address(&[0x00ad_7000])
                .run()
                .assert_same();
        }
    }
    mod b049_tests {
        use super::*;

        #[test]
        fn fn_00aea020_matches() {
            Diff::new(entry!(0x00ae_a020, win_audio::fn_00aea020()))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
                .setup(|e, c| {
                    e.map(0x011f_6000, 0x2000);
                    e.mem.set_u32(0x011f_7124, c.word(0));
                    e.register(AUDIO_BASE_CONSTRUCTOR, |_, _| Ret::default());
                    e.register(MEMSET, |_, _| Ret::default());
                    e.register(ATEXIT, |_, _| Ret::default());

                    args![].to_vec()
                })
                .goes_by_address(&[AUDIO_BASE_CONSTRUCTOR, 0x00ec_61c0, 0x00ec_658f])
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea100_matches() {
            Diff::new(entry!(0x00ae_a100, win_audio::fn_00aea100(Ptr)))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
                .setup(|e, c| {
                    e.register(GET_TICK_COUNT, |_, _| 1500u32.into_ret());
                    let timer = e.mem.alloc(12);
                    e.mem.set_u32(timer, 100);
                    e.mem.set_u32(timer + 4, 1000);
                    e.mem.set_u32(timer + 8, c.word(0));
                    args![timer].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea1b0_matches() {
            Diff::new(entry!(0x00ae_a1b0,win_audio::fn_00aea1b0(Ptr) -> Ptr))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    e.register(AUDIO_BASE_CONSTRUCTOR, |_, _| Ret::default());
                    e.register(MEMSET, |_, _| Ret::default());
                    let this = e.mem.alloc(0xa4);
                    e.mem.write(this, &[0xcd; 0xa4]);

                    args![this].to_vec()
                })
                .goes_by_address(&[AUDIO_BASE_CONSTRUCTOR, 0x00ec_61c0])
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aea180_matches() {
            Diff::new(entry!(0x00ae_a180,win_audio::fn_00aea180(Ptr, u32, u32, u32) -> i32))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 0x2100])])
                .setup(|e, c| {
                    e.register(FSEEK, |_, _| 5u32.into_ret());

                    args![c.word(0), 1u32, 2u32, 0u32].to_vec()
                })
                .goes_by_address(&[FSEEK])
                .run()
                .assert_same();
        }
    }
}
mod audio_shutdown_cases {
    use super::*;
    use engine_typed::bs_audio::{audio_shutdown, BS_AUDIO};
    const AUDIO_SHUTDOWN: u32 = 0x00ad_7150;
    const IMPORT_CO_UNINITIALIZE: u32 = 0x00fd_f464;
    mod tests {
        use super::*;
        const LISTENER_DELETE: u32 = 0x0e10_0000;
        const RELEASE_3C: u32 = 0x0e10_0010;
        const RELEASE_38: u32 = 0x0e10_0020;

        #[test]
        fn fn_00aea4d0_matches() {
            Diff::new(entry!(
                0x00ae_a4d0,
                audio_shutdown::fn_00aea4d0(Ptr<BSAudio>)
            ))
            .family(&BS_AUDIO)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                for callee in [
                    AUDIO_SHUTDOWN,
                    IMPORT_CO_UNINITIALIZE,
                    LISTENER_DELETE,
                    RELEASE_3C,
                    RELEASE_38,
                ] {
                    e.register(callee, |_, _| Ret::default());
                }
                let this = Ptr::<BSAudio>::new(e.mem.alloc(0x40));
                e.set(this, BSAudio::bInitialized, 1);
                let mut objects = vec![];
                for (offset, slot, target) in [
                    (0x10u32, 0u32, LISTENER_DELETE),
                    (0x3c, 8, RELEASE_3C),
                    (0x38, 8, RELEASE_38),
                ] {
                    let vtable = e.mem.alloc(0x10);
                    e.mem.set_u32(vtable + slot, target);
                    let object = e.mem.alloc(8);
                    e.mem.set_u32(object, vtable);
                    e.mem.set_u32(this.addr() + offset, object);
                    objects.push(object);
                }

                if c.word(0) == 0 {
                    for offset in [0x10, 0x3c, 0x38] {
                        e.mem.set_u32(this.addr() + offset, 0);
                    }
                } else if c.word(0) == 2 {
                    e.register_double(LISTENER_DELETE, move |e, _| {
                        e.mem.set_u32(this.addr() + 0x3c, 0);
                        Ret::default()
                    });
                }
                args![this].to_vec()
            })
            .goes_by_address(&[0x00ad_7150])
            .run()
            .assert_same();
        }
    }
}
mod audio_buffers_cases {
    use super::*;
    use engine_typed::bs_audio::{audio_buffers, BS_AUDIO};
    const ALLOCATE: u32 = 0x00aa_3e40;
    const GAME_SOUND_CONSTRUCT: u32 = 0x00ae_ac20;
    const SOUND_FOLDER: u32 = 0x0107_ce20;
    const WIN32_AUDIO_DESTRUCTOR: u32 = 0x00ae_a210;
    const HEAP_FREE: u32 = 0x00aa_4060;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aea5c0_matches() {
            Diff::new(entry!(0x00ae_a5c0,audio_buffers::fn_00aea5c0(Ptr, u32) -> Ptr))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
                .setup(|e, c| {
                    e.register(ALLOCATE, |_, a| Ret {
                        eax: if a[1] == 0x230 { 0x0092_0000 } else { 1 },
                        ..Ret::default()
                    });
                    e.register(GAME_SOUND_CONSTRUCT, |_, a| Ret {
                        eax: a[0],
                        ..Ret::default()
                    });

                    if c.word(0) == 0 {
                        e.register(ALLOCATE, |_, _| Ret::default());
                    }
                    args![0u32, 7u32].to_vec()
                })
                .goes_by_address(&[0x00ae_ac20])
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea640_matches() {
            Diff::new(entry!(0x00ae_a640, audio_buffers::fn_00aea640(Ptr, Ptr)))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Of(&[
                    0, 1, 2, 3, 4, 5, 6, 7, 8,
                ])])
                .setup(|e, c| {
                    e.map(0x0107_c000, 0x1000);
                    e.mem.set_cstr(SOUND_FOLDER, b"data\\sound\\");
                    let path = e.mem.alloc(0x104);

                    let paths: &[&[u8]] = &[
                        b"fx\\a.wav",
                        b"song\\b.mp3",
                        b"sonx",
                        b"voice",
                        b"fo",
                        b"st",
                        b"sou",
                        b"FX",
                    ];
                    let argument = if let Some(input) = paths.get(c.word(0) as usize) {
                        e.mem.set_cstr(path, input);
                        path
                    } else {
                        0
                    };
                    vec![0, argument]
                })
                .goes_by_address(&[0x00ec_65a6, 0x00ec_6bd2])
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aea700_matches() {
            Diff::new(entry!(0x00ae_a700,audio_buffers::fn_00aea700(Ptr, u32) -> Ptr))
                .inputs(&[engine_core::typed::diff::Input::Of(&[2, 3])])
                .setup(|e, c| {
                    e.register(WIN32_AUDIO_DESTRUCTOR, |_, _| Ret::default());
                    e.register(HEAP_FREE, |_, _| Ret::default());
                    args![0x5000u32, c.word(0)].to_vec()
                })
                .goes_by_address(&[0x00ae_a210])
                .run()
                .assert_same();
        }
    }
}
mod win_listener_cases {
    use super::*;
    use engine_typed::bs_audio::{win_listener, BS_AUDIO};
    const WIN32_LISTENER_VTABLE: u32 = 0x010a_3b7c;
    mod b049_tests {
        use super::*;

        #[test]
        fn fn_00aea890_matches() {
            Diff::new(entry!(0x00ae_a890,win_listener::fn_00aea890(Ptr) -> u32))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aea990_matches() {
            Diff::new(entry!(
                0x00ae_a990,
                win_listener::fn_00aea990(Ptr, Ptr, Ptr)
            ))
            .family(&BS_AUDIO)
            .setup(|e, _| {
                let this = e.mem.alloc(0x64);
                let front = e.mem.alloc(12);
                let up = e.mem.alloc(12);
                for i in 0..3 {
                    e.mem.set_u32(front + 4 * i, 10 + i);
                    e.mem.set_u32(up + 4 * i, 20 + i);
                }
                args![this, front, up].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aea800_matches() {
            Diff::new(entry!(0x00ae_a800, win_listener::fn_00aea800(Ptr)))
                .family(&BS_AUDIO)
                .setup(|_e, _| args![0u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aeaa10_matches() {
            Diff::new(entry!(0x00ae_aa10, win_listener::fn_00aeaa10(Ptr, Ptr)))
                .family(&BS_AUDIO)
                .inputs(&[engine_core::typed::diff::Input::Flag])
                .setup(|e, c| {
                    let slots: Vec<u32> = (0..0x20).map(|i| 0x8000 + 4 * i).collect();
                    e.put_vtable(0x7000, &slots);
                    e.register(0x8040, |_, a| {
                        assert_eq!(a[3], 0x7fc0_0001);
                        Ret::default()
                    });
                    let sound = e.mem.alloc(4);
                    e.mem.set_u32(sound, 0x7000);
                    let this = e.mem.alloc(0x64);
                    let velocity = e.mem.alloc(12);
                    e.mem.set_f32(velocity, 1.0);
                    e.mem.set_f32(velocity + 4, -2.0);
                    e.mem.set_u32(velocity + 8, 0x7f80_0001);
                    if c.word(0) != 0 {
                        e.mem.set_u32(this + 0x48, sound);
                        e.mem.set_f32(velocity, 1.213_91);
                        e.mem.set_f32(velocity + 4, -2.617_5);
                    }

                    args![this, velocity].to_vec()
                })
                .control_words(crate::ROUNDING_BY_THREAD)
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aeaab0_matches() {
            Diff::new(entry!(0x00ae_aab0, win_listener::fn_00aeaab0(Ptr)))
                .family(&BS_AUDIO)
                .setup(|e, _| {
                    let this = e.mem.alloc(0x64);
                    e.mem.set_u32(this, WIN32_LISTENER_VTABLE);
                    e.mem.set_u32(this + 0x44, 5);
                    e.mem.set_u32(this + 0x48, 9);
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod lifecycle {
    use super::*;
    use bsgamesound::BSGameSound;
    use engine_core::typed::diff::{Case, Input};
    use engine_typed::bs_audio::{bsgamesound, bsxenonaudio, win_audio, win_listener, BS_AUDIO};
    fn listener(e: &mut Engine) -> u32 {
        let slots: Vec<u32> = (0..0x20).map(|i| 0x8000 + 4 * i).collect();
        e.put_vtable(0x7000, &slots);
        for slot in [8, 0x34, 0x38, 0x3c, 0x44] {
            e.register(0x8000 + slot, |_, _| Ret::default());
        }
        let sound = e.mem.alloc(4);
        e.mem.set_u32(sound, 0x7000);
        let this = e.mem.alloc(0x64);
        e.mem.set_u32(this + 0x48, sound);
        e.map(0x010a_3000, 0x1000);
        e.set_global(0x010a_3be8, 0.5f64);
        this
    }
    fn timer(e: &mut Engine, _: &Case) -> Vec<u32> {
        e.register(0x00fd_f060, |_, _| 1234u32.into_ret());
        let t = e.mem.alloc(12);
        e.mem.set_u32(t + 8, 7);
        vec![t]
    }

    #[test]
    fn reset_timers() {
        Diff::new(entry!(0x00ae_a0a0,win_audio::fn_00aea0a0(Ptr)-> Ptr))
            .family(&BS_AUDIO)
            .setup(timer)
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_a0d0, win_audio::fn_00aea0d0(Ptr)))
            .family(&BS_AUDIO)
            .setup(timer)
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_a150, win_audio::fn_00aea150(Ptr)))
            .family(&BS_AUDIO)
            .setup(timer)
            .run()
            .assert_same();
    }
    #[test]
    fn listener_state() {
        Diff::new(entry!(0x00ae_a770, win_listener::fn_00aea770(Ptr)))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                let p = listener(e);
                if c.word(0) != 0 {
                    e.mem.set_u32(p + 0x48, 0);
                }
                vec![p]
            })
            .run()
            .assert_same();
        Diff::new(entry!(0x00ae_a8b0, win_listener::fn_00aea8b0(Ptr)))
            .family(&BS_AUDIO)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let p = listener(e);
                if c.word(0) == 1 {
                    e.mem.set_f64(0x010a_3be8, 0.014287755824625492);
                    e.mem.set_f32(p + 4, 0.784_251);
                    e.mem.set_f32(p + 8, -5.314_159);
                    e.mem.set_f32(p + 12, 12.521_75);
                    e.mem.set_u32(p + 0x58, 0x7f80_1234);
                } else if c.word(0) == 2 {
                    e.mem.set_u32(p + 0x48, 0);
                }
                vec![p]
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
    }
    #[test]
    fn listener_position() {
        Diff::new(entry!(0x00ae_a810, win_listener::fn_00aea810(Ptr, Ptr)))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                let p = listener(e);
                for a in [0x00fd_f334, 0x0043_9ef0, 0x0045_7990] {
                    e.register_double(a, |_, _| Ret::default());
                }
                let position = e.mem.alloc(12);
                if c.word(0) != 0 {
                    e.mem.set_u32(p + 0x34, 13);
                    e.mem.set_f32(position, 2.25);
                    e.mem.set_f32(position + 4, -3.0);
                    e.register_double(0x00fd_f334, |_, _| 20u32.into_ret());
                    e.register_double(0x0043_9ef0, |e, a| {
                        for i in [0, 4, 8] {
                            e.mem.set_u32(a[1] + i, e.mem.u32(a[0] + i));
                        }
                        a[1].into_ret()
                    });
                    e.register_double(0x0045_7990, |_, _| 3.75f32.into_ret());
                }
                vec![p, position]
            })
            .goes_by_address(&[0x0043_9ef0, 0x0045_7990])
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
    }
    #[test]
    fn listener_factor() {
        const FACTORS: &[u32] = &[0.75f32.to_bits(), 0x7f80_0001];
        Diff::new(entry!(0x00ae_a9d0, win_listener::fn_00aea9d0(Ptr, f32)))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag, Input::Of(FACTORS)])
            .setup(|e, c| {
                let p = listener(e);
                if c.word(0) != 0 {
                    e.mem.set_u32(p + 0x48, 0);
                }
                vec![p, c.word(1)]
            })
            .control_words(crate::ROUNDING_BY_THREAD)
            .run()
            .assert_same();
    }
    #[test]
    fn listener_delete() {
        Diff::new(entry!(0x00ae_aa80,win_listener::fn_00aeaa80(Ptr, u32)-> Ptr))
            .family(&BS_AUDIO)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                e.register_double(0x00aa_4060, |_, _| Ret::default());
                vec![listener(e), c.word(0)]
            })
            .run()
            .assert_same();
    }
    #[test]
    fn sound_update() {
        Diff::new(entry!(
            0x00ae_9960,
            bsgamesound::bs_game_sound_update(Ptr<BSGameSound>, u32) -> bool
        ))
        .family(&BS_AUDIO)
        .inputs(&[
            Input::Of(&[0x100, 0x102, 2, 0x12, 0x0400_0002, 0x0200_0002, 0x0800_0011]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        ])
        .control_words(crate::ROUNDING_BY_THREAD)
        .setup(|e, c| {
            let p = e.new_object::<BSGameSound>();
            let case = c.word(1);
            let mut table = vec![0; 15];
            for slot in [4u32, 0xc, 0x14, 0x30, 0x38] {
                table[slot as usize / 4] = 0x9000 + slot;
                e.register_double(0x9000 + slot, move |e, a| match slot {
                    4 => {
                        if case == 5 {
                            e.set(p, BSGameSound::iSoundTypeFlags, 0x12);
                            e.set(p, BSGameSound::fDistanceToListener, 2.875f32.to_bits());
                        }
                        (case != 1).into_ret()
                    }
                    0xc => (case == 4).into_ret(),
                    0x14 => {
                        e.mem.set_u32(a[0] + 0x10, a[1] << 17);
                        Ret::default()
                    }
                    _ => Ret::default(),
                });
            }
            e.put_vtable(0x7000, &table);
            e.mem.set_u32(p.addr(), 0x7000);
            e.set(p, BSGameSound::iSoundTypeFlags, c.word(0));
            if (2..=4).contains(&case) {
                e.set(p, BSGameSound::iStateFlags, 0x2_0000);
            }
            let distance = match case {
                0 | 3 => 2.875f32.to_bits(),
                6 => 0x7f80_1234,
                _ => 0.6875f32.to_bits(),
            };
            e.set(p, BSGameSound::fDistanceToListener, distance);
            e.set(p, BSGameSound::fMaxDist, 1.375f32.to_bits());
            vec![p.addr(), 0]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn audio_init() {
        Diff::new(entry!(
            0x00ae_a230,
            bsxenonaudio::bs_xenon_audio_init(Ptr<BSAudio>, u32)
        ))
        .family(&BS_AUDIO)
        .control_words(crate::ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
        .setup(|e, c| {
            let mode = c.word(0);
            let p = e.mem.alloc(0xa4);
            e.mem.set_u8(p + 5, u8::from(mode == 1));
            e.map(0x011f_6da0, 4);
            e.mem.set_u8(0x011f_6da0, u8::from(mode >= 2));
            // Failures at device creation, primary buffer creation and listener query abort startup.
            // Cooperative-level and caps errors only report the error.
            let result = move |step: u32| if mode == step { 0x8000_4005u32 } else { 0 };
            let sound = e.mem.alloc(4);
            let next = e.mem.alloc(4);
            let buffer = e.mem.alloc(4);
            let replacement = e.mem.alloc(100);
            let device_table = e.mem.alloc(0x1c);
            e.mem.set_u32(sound, device_table);
            e.mem.set_u32(next, device_table);
            e.mem.set_u32(device_table + 0x18, 0x00ff_4018);
            e.mem.set_u32(device_table + 0x10, 0x00ff_4010);
            e.mem.set_u32(device_table + 0x0c, 0x00ff_400c);
            let buffer_table = e.mem.alloc(4);
            e.mem.set_u32(buffer, buffer_table);
            e.mem.set_u32(buffer_table, 0x00ff_4100);
            let listener_table = 0x010a_3b7c;
            e.map(listener_table, 0x34);
            e.mem.set_u32(listener_table + 8, 0x00ff_4208);
            e.mem.set_u32(listener_table + 0x30, 0x00ff_4230);
            e.mem.set_u32(replacement, listener_table);
            e.register(0x00fd_f454, |_, _| Ret::default());
            e.register_double(0x00ee_81e0, move |e, a| {
                assert_eq!(a, [0, p + 0x38, 0]);
                e.mem.set_u32(a[1], sound);
                e.mem.set_u32(p + 0xa0, 0x7171);
                result(2).into_ret()
            });
            e.register_double(0x00ff_4018, move |e, a| {
                assert_eq!(a, [sound, 0x7171, 2]);
                e.mem.set_u32(p + 0x38, next);
                result(3).into_ret()
            });
            e.register_double(0x00ff_4010, move |e, a| {
                assert_eq!(a, [next, p + 0x40]);
                assert_eq!(e.mem.u32(a[1]), 0x60);
                e.mem.set_u32(p + 0x38, sound);
                result(4).into_ret()
            });
            e.register(0x00ec_61c0, |e, a| {
                assert_eq!(&a[1..], &[0, 0x24]);
                e.mem.write(a[0], &[0; 0x24]);
                a[0].into_ret()
            });
            e.register_double(0x00ff_400c, move |e, a| {
                assert_eq!(a[0], sound);
                assert_eq!(e.mem.u32(a[1]), 0x24);
                assert_eq!(e.mem.u32(a[1] + 4), 0x91);
                assert_eq!(&a[2..], &[p + 0x3c, 0]);
                e.mem.set_u32(a[2], buffer);
                result(5).into_ret()
            });
            e.register_double(0x00ff_4100, move |e, a| {
                assert_eq!(&a[..2], &[buffer, 0x0110_0fa4]);
                e.mem.set_u32(a[2], 0x1234);
                result(6).into_ret()
            });
            e.register_double(0x00aa_3e40, move |e, a| {
                assert_eq!(a, [0x011f6238, 100]);
                if mode == 7 {
                    Ret::default()
                } else {
                    e.mem.alloc(a[1]).into_ret()
                }
            });
            e.register(0x0040_fbe0, |_, a| {
                assert_eq!(a, [0x010a_3b50]);
                Ret::default()
            });
            let far = match mode {
                9 => 0x7f80_1234,
                10 => 0x3f41_23ab,
                _ => f32::MAX.to_bits(),
            };
            e.map(0x0101_6970, 4);
            e.mem.set_u32(0x0101_6970, far);
            e.register_double(0x00ff_4208, move |e, a| {
                assert_eq!(e.mem.u32(a[0] + 0x48), 0x1234);
                assert_eq!(e.mem.u32(a[1] + 0x14), 0x1234);
                for off in [0, 4, 8] {
                    assert_eq!(
                        e.mem.u32(a[1] + off),
                        if mode == 9 { 0x7fc0_1234 } else { far }
                    );
                }
                e.mem.set_u32(p + 0x10, replacement);
                Ret::default()
            });
            e.register_double(0x00ff_4230, move |_, a| {
                assert_eq!(a, [replacement, 1.0f32.to_bits()]);
                Ret::default()
            });
            e.register_double(0x00ad_9060, move |e, _| {
                assert!(!matches!(mode, 1 | 2 | 5 | 6));
                assert_eq!(e.mem.u16(p + 4), 0x0101);
                0x4567u32.into_ret()
            });
            e.register(0x00ad_9640, |_, a| {
                assert_eq!(a, [0x4567]);
                Ret::default()
            });
            e.register_double(0x00ad_7020, move |_, a| {
                assert_eq!(a, [p, 0]);
                Ret::default()
            });
            vec![p, 7]
        })
        .goes_by_address(&[
            0x00ee_81e0,
            0x0040_fbe0,
            0x00ec_61c0,
            0x00ad_9060,
            0x00ad_9640,
            0x00ad_7020,
        ])
        .run()
        .assert_same();
    }
}
