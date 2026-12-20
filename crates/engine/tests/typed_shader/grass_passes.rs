use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{grass_passes, SHADER};

const TLS_CONTEXT: u32 = 0x2b4;

const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const RENDER_PASS_SET_LIGHTS: u32 = 0x00ba_8c50;

const ACTIVE_NON_SHADOW_LIGHT_COUNT: u32 = 0x00b7_07d0;

const FIRST_ACTIVE_NON_SHADOW_LIGHT: u32 = 0x00b7_0600;

const FIRST_ACTIVE_LIGHT: u32 = 0x00b7_0590;

const NEXT_ACTIVE_LIGHT: u32 = 0x00b7_0680;

const LIGHTS_ENABLED: u32 = 0x011f_9ef0;

const SETTING_011F95E4: u32 = 0x011f_95e4;

const SETTING_FLAGS_011F91D8: u32 = 0x011f_91d8;

const SHADER_LEVEL: u32 = 0x011f_91c0;

const SETTING_011FD890: u32 = 0x011f_d890;

const SETTING_011F941E: u32 = 0x011f_941e;
fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::draw::DRAW)
}
#[test]
fn passes() {
    check(entry!(0x00b6_0790, grass_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .setup(|e, _| {
            e.map(0x011f_9000, 0x5000);
            e.set_global(LIGHTS_ENABLED, 1u8);
            e.set_global(SETTING_011F941E, 1u8);
            e.set_global(SHADER_LEVEL, 3u32);
            e.set_global(SETTING_FLAGS_011F91D8, 0x30u8);
            e.set_global(SETTING_011F95E4, 1u32);
            e.set_global(SETTING_011FD890, 1.5f32);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 9);
            e.register(CHECK_CREATE_RENDER_PASS_ARRAY, |_, _| Ret::default());
            e.register(ACTIVE_NON_SHADOW_LIGHT_COUNT, |_, _| Ret {
                eax: 0x1_0002,
                ..Ret::default()
            });
            let first = e.mem.alloc(0xf0);
            e.mem.set_u8(first + 0xec, 1);
            let second = e.mem.alloc(0xf0);
            e.register_double(FIRST_ACTIVE_NON_SHADOW_LIGHT, move |_, _| Ret {
                eax: first,
                ..Ret::default()
            });
            e.register_double(FIRST_ACTIVE_LIGHT, move |_, _| Ret {
                eax: first,
                ..Ret::default()
            });
            let mut handed_out = false;
            e.register_double(NEXT_ACTIVE_LIGHT, move |_, _| {
                let eax = if handed_out { 0 } else { second };
                handed_out = true;
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
            e.register(RENDER_PASS_SET_LIGHTS, |_, _| Ret::default());
            let passes = e.mem.alloc(0x40);
            let list = e.mem.alloc(0x14);
            e.mem.set_u32(list + 4, passes);
            e.register_double(RENDER_PASS_ARRAY_ADD, move |e, a| {
                let count = e.mem.u32(a[0] + 0x10);
                e.mem.set_u32(passes + 4 * count, 0x7000 + a[2]);
                e.mem.set_u32(a[0] + 0x10, count + 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x3c, list);
            e.mem.set_u32(this + 0x24, 0x1400);
            e.mem.set_u32(this + 0x38, 0x99);
            let words = args![this, 0x5000u32, 3u32, 0u32, 2u32, 0u32, 0u32];
            words.to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_0790, grass_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .setup(|e, _| {
            e.map(0x011f_9000, 0x5000);
            e.set_global(LIGHTS_ENABLED, 1u8);
            e.set_global(SETTING_011F941E, 1u8);
            e.set_global(SHADER_LEVEL, 3u32);
            e.set_global(SETTING_FLAGS_011F91D8, 0x30u8);
            e.set_global(SETTING_011F95E4, 1u32);
            e.set_global(SETTING_011FD890, 1.5f32);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 9);
            e.register(CHECK_CREATE_RENDER_PASS_ARRAY, |_, _| Ret::default());
            e.register(ACTIVE_NON_SHADOW_LIGHT_COUNT, |_, _| Ret {
                eax: 0x1_0002,
                ..Ret::default()
            });
            let first = e.mem.alloc(0xf0);
            e.mem.set_u8(first + 0xec, 1);
            let second = e.mem.alloc(0xf0);
            e.register_double(FIRST_ACTIVE_NON_SHADOW_LIGHT, move |_, _| Ret {
                eax: first,
                ..Ret::default()
            });
            e.register_double(FIRST_ACTIVE_LIGHT, move |_, _| Ret {
                eax: first,
                ..Ret::default()
            });
            let mut handed_out = false;
            e.register_double(NEXT_ACTIVE_LIGHT, move |_, _| {
                let eax = if handed_out { 0 } else { second };
                handed_out = true;
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
            e.register(RENDER_PASS_SET_LIGHTS, |_, _| Ret::default());
            let passes = e.mem.alloc(0x40);
            let list = e.mem.alloc(0x14);
            e.mem.set_u32(list + 4, passes);
            e.register_double(RENDER_PASS_ARRAY_ADD, move |e, a| {
                let count = e.mem.u32(a[0] + 0x10);
                e.mem.set_u32(passes + 4 * count, 0x7000 + a[2]);
                e.mem.set_u32(a[0] + 0x10, count + 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x3c, list);
            e.mem.set_u32(this + 0x24, 0x1400);
            e.mem.set_u32(this + 0x38, 0x99);
            let words = args![this, 0x5000u32, 3u32, 0u32, 2u32, 0u32, 0u32];
            let words = args![this, 0x5000u32, 0x203u32, 0u32, 2u32, 0u32, 0u32];
            words.to_vec()
        })
        .run()
        .assert_same();
}
