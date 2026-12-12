//! Both collection types, the renderer and the two float constructors, with a live exit table.
use super::{runtime::atexit_world, static_exit::map_page, *};
use engine_typed::{crt::static_settings, game_update, lockfree};

const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const VALUES: &[u32] = &[0x8000_0000, 0x4010_0001, 0x7f80_1234, 0xffc0_1234];
const ADD: u32 = 0x0400_0240;
const INI: u32 = 0x011f_96a0;
const PREFS: u32 = 0x011f_35a0;
const RENDERER: u32 = 0x011f_35a4;
const ADD_SLOT: u32 = 4;
const VALUE: u32 = 4;
const NAME: u32 = 8;

fn collection(e: &mut Engine, at: u32) {
    let object = e.mem.alloc(4);
    let table = e.mem.alloc(8);
    e.mem.set_u32(table + ADD_SLOT, ADD);
    e.mem.set_u32(object, table);
    e.mem.set_u32(at, object);
}

fn check_setting(d: Diff, global: u32, source: Option<u32>) {
    let d = d
        .common()
        .family(&game_update::GAME_UPDATE)
        .family(&lockfree::LOCKFREE);
    let d = if source.is_some() {
        d.inputs(&[Input::Of(VALUES)])
            .control_words(&ROUNDING_BY_THREAD)
    } else {
        d.inputs(&[])
    };
    d.setup(move |e, c| {
        atexit_world(e, 0);
        map_page(e, global);
        map_page(e, PREFS);
        map_page(e, INI);
        if let Some(address) = source {
            map_page(e, address);
            e.mem.set_u32(address, c.word(0));
        }
        e.mem.set_u32(global + VALUE, 0x55aa_3322);
        collection(e, RENDERER);
        e.register(0x0044_f570, |e, _| {
            collection(e, INI);
            ret(0)
        });
        e.register(0x004d_e4a0, |e, _| {
            collection(e, PREFS);
            ret(0)
        });
        e.register(0x0044_f560, |e, _| {
            collection(e, INI);
            ret(e.mem.u32(INI))
        });
        e.register(0x0040_e130, |e, a| {
            e.mem.set_u32(a[0] + NAME, a[1]);
            e.mem.set_u32(a[0] + VALUE, a[2]);
            ret(a[0])
        });
        e.register(ADD, |e, a| {
            for at in [0, VALUE, NAME] {
                log(e, a[1] + at, e.mem.u32(a[1] + at));
            }
            ret(0)
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn setting_from_00f40b10() {
    check_setting(
        Diff::new(entry!(
            0x00f4_0b10,
            static_settings::renderer_setting_00f40b10()
        )),
        0x011c_7740,
        Some(0x011c_744c + VALUE),
    );
    check_setting(
        Diff::new(entry!(
            0x00f4_0c10,
            static_settings::renderer_setting_00f40c10()
        )),
        0x011c_7568,
        Some(0x011c_7278 + VALUE),
    );
    check_setting(
        Diff::new(entry!(
            0x00f4_0d10,
            static_settings::renderer_setting_00f40d10()
        )),
        0x011c_7598,
        Some(0x011c_7494 + VALUE),
    );
    check_setting(
        Diff::new(entry!(
            0x00f4_c2e0,
            static_settings::renderer_setting_00f4c2e0()
        )),
        0x011c_a450,
        Some(0x011c_a4cc + VALUE),
    );
    check_setting(
        Diff::new(entry!(
            0x00f8_bcb0,
            static_settings::renderer_setting_00f8bcb0()
        )),
        0x011d_8724,
        Some(0x011d_870c + VALUE),
    );
    check_setting(
        Diff::new(entry!(
            0x00f8_bd80,
            static_settings::renderer_setting_00f8bd80()
        )),
        0x011d_8788,
        Some(0x011d_8770 + VALUE),
    );
    check_setting(
        Diff::new(entry!(0x00fb_3560, static_settings::add_setting_00fb3560())),
        0x011f_33bc,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_3640, static_settings::add_setting_00fb3640())),
        0x011f_33c8,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_4390, static_settings::add_setting_00fb4390())),
        0x011f_35d0,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_4430, static_settings::add_setting_00fb4430())),
        0x011f_35dc,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_44d0, static_settings::add_setting_00fb44d0())),
        0x011f_35e8,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_4570, static_settings::add_setting_00fb4570())),
        0x011f_35f4,
        Some(0x0101_e570),
    );
    check_setting(
        Diff::new(entry!(0x00fb_4610, static_settings::add_setting_00fb4610())),
        0x011f_3600,
        Some(0x0101_df44),
    );
    check_setting(
        Diff::new(entry!(0x00fb_46b0, static_settings::add_setting_00fb46b0())),
        0x011f_360c,
        Some(0x0101_b268),
    );
    check_setting(
        Diff::new(entry!(0x00fb_4750, static_settings::add_setting_00fb4750())),
        0x011f_3618,
        Some(0x0101_df44),
    );
    check_setting(
        Diff::new(entry!(0x00fb_47f0, static_settings::add_setting_00fb47f0())),
        0x011f_3624,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_4890, static_settings::add_setting_00fb4890())),
        0x011f_3638,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_4930, static_settings::add_setting_00fb4930())),
        0x011f_3644,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_6c20, static_settings::add_setting_00fb6c20())),
        0x011f_6d9c,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_6cc0, static_settings::add_setting_00fb6cc0())),
        0x011f_6da8,
        Some(0x0105_c004),
    );
    check_setting(
        Diff::new(entry!(0x00fb_6d60, static_settings::add_setting_00fb6d60())),
        0x011f_6db4,
        Some(0x0103_d24c),
    );
    check_setting(
        Diff::new(entry!(0x00fb_6e00, static_settings::add_setting_00fb6e00())),
        0x011f_6dc0,
        Some(0x0101_712c),
    );
    check_setting(
        Diff::new(entry!(0x00fb_6ea0, static_settings::add_setting_00fb6ea0())),
        0x011f_6dcc,
        Some(0x0102_918c),
    );
    check_setting(
        Diff::new(entry!(0x00fb_6f40, static_settings::add_setting_00fb6f40())),
        0x011f_6dd8,
        Some(0x0104_7224),
    );
    check_setting(
        Diff::new(entry!(0x00fb_6fe0, static_settings::add_setting_00fb6fe0())),
        0x011f_6de4,
        Some(0x0101_7868),
    );
    check_setting(
        Diff::new(entry!(0x00fb_70b0, static_settings::add_setting_00fb70b0())),
        0x011f_6dfc,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7150, static_settings::add_setting_00fb7150())),
        0x011f_6e14,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_71f0, static_settings::add_setting_00fb71f0())),
        0x011f_6e20,
        Some(0x0101_6248),
    );
    check_setting(
        Diff::new(entry!(0x00fb_7290, static_settings::add_setting_00fb7290())),
        0x011f_6e2c,
        Some(0x0101_8180),
    );
    check_setting(
        Diff::new(entry!(0x00fb_7330, static_settings::add_setting_00fb7330())),
        0x011f_6e38,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_73d0, static_settings::add_setting_00fb73d0())),
        0x011f_6e44,
        Some(0x0101_8180),
    );
    check_setting(
        Diff::new(entry!(0x00fb_7470, static_settings::add_setting_00fb7470())),
        0x011f_6e50,
        Some(0x0101_6248),
    );
}

#[test]
fn setting_from_00fb7510() {
    check_setting(
        Diff::new(entry!(0x00fb_7510, static_settings::add_setting_00fb7510())),
        0x011f_6e5c,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_75b0, static_settings::add_setting_00fb75b0())),
        0x011f_6e68,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7650, static_settings::add_setting_00fb7650())),
        0x011f_6e74,
        Some(0x0102_2004),
    );
    check_setting(
        Diff::new(entry!(0x00fb_76f0, static_settings::add_setting_00fb76f0())),
        0x011f_6e80,
        Some(0x0105_0c48),
    );
    check_setting(
        Diff::new(entry!(0x00fb_7790, static_settings::add_setting_00fb7790())),
        0x011f_6e8c,
        Some(0x0101_62c0),
    );
    check_setting(
        Diff::new(entry!(0x00fb_7830, static_settings::add_setting_00fb7830())),
        0x011f_6e98,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_78d0, static_settings::add_setting_00fb78d0())),
        0x011f_6ea4,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7970, static_settings::add_setting_00fb7970())),
        0x011f_6eb0,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7a10, static_settings::add_setting_00fb7a10())),
        0x011f_6ebc,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7ab0, static_settings::add_setting_00fb7ab0())),
        0x011f_6ec8,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7b50, static_settings::add_setting_00fb7b50())),
        0x011f_6ed4,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7bf0, static_settings::add_setting_00fb7bf0())),
        0x011f_6ee0,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7c90, static_settings::add_setting_00fb7c90())),
        0x011f_7130,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7d30, static_settings::add_setting_00fb7d30())),
        0x011f_713c,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7dd0, static_settings::add_setting_00fb7dd0())),
        0x011f_7148,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_7e70, static_settings::add_setting_00fb7e70())),
        0x011f_7154,
        Some(0x010a_41f0),
    );
    check_setting(
        Diff::new(entry!(0x00fb_7f10, static_settings::add_setting_00fb7f10())),
        0x011f_7160,
        Some(0x0105_3114),
    );
    check_setting(
        Diff::new(entry!(0x00fb_7fb0, static_settings::add_setting_00fb7fb0())),
        0x011f_716c,
        None,
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_9520,
            static_settings::float_setting_00fb9520()
        )),
        0x011f_9158,
        Some(0x0101_8204),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_ae00,
            static_settings::float_setting_00fbae00()
        )),
        0x0120_23dc,
        Some(0x0102_2958),
    );
    check_setting(
        Diff::new(entry!(0x00fb_b7e0, static_settings::add_setting_00fbb7e0())),
        0x0120_2da8,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_b880, static_settings::add_setting_00fbb880())),
        0x0120_2db4,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_b920, static_settings::add_setting_00fbb920())),
        0x0120_2dc0,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_b9c0, static_settings::add_setting_00fbb9c0())),
        0x0120_2dcc,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_bda0, static_settings::add_setting_00fbbda0())),
        0x0120_3120,
        Some(0x010c_281c),
    );
    check_setting(
        Diff::new(entry!(0x00fb_be40, static_settings::add_setting_00fbbe40())),
        0x0120_312c,
        Some(0x010c_2840),
    );
    check_setting(
        Diff::new(entry!(0x00fb_bee0, static_settings::add_setting_00fbbee0())),
        0x0120_3138,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_bf80, static_settings::add_setting_00fbbf80())),
        0x0120_3144,
        Some(0x0101_712c),
    );
    check_setting(
        Diff::new(entry!(0x00fb_c020, static_settings::add_setting_00fbc020())),
        0x0120_3150,
        Some(0x0102_f0f8),
    );
    check_setting(
        Diff::new(entry!(0x00fb_c0c0, static_settings::add_setting_00fbc0c0())),
        0x0120_315c,
        Some(0x0102_f0f8),
    );
    check_setting(
        Diff::new(entry!(0x00fb_c160, static_settings::add_setting_00fbc160())),
        0x0120_3168,
        Some(0x0102_f0f8),
    );
    check_setting(
        Diff::new(entry!(0x00fb_c200, static_settings::add_setting_00fbc200())),
        0x0120_3174,
        Some(0x010c_28ec),
    );
}

#[test]
fn setting_from_00fbc2c0() {
    check_setting(
        Diff::new(entry!(0x00fb_c2c0, static_settings::add_setting_00fbc2c0())),
        0x0120_3188,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_c360, static_settings::add_setting_00fbc360())),
        0x0120_3194,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_c400, static_settings::add_setting_00fbc400())),
        0x0120_31a0,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fb_c4a0, static_settings::add_setting_00fbc4a0())),
        0x0120_31ac,
        None,
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cba0,
            static_settings::float_setting_00fbcba0()
        )),
        0x0126_7b10,
        Some(0x010c_42a8),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cc10,
            static_settings::float_setting_00fbcc10()
        )),
        0x0126_7b34,
        Some(0x010c_42e8),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cd10,
            static_settings::float_setting_00fbcd10()
        )),
        0x0126_7bd4,
        Some(0x010c_4b18),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_ce30,
            static_settings::float_setting_00fbce30()
        )),
        0x0126_7c6c,
        Some(0x0101_3974),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_ce60,
            static_settings::float_setting_00fbce60()
        )),
        0x0126_7c78,
        Some(0x0104_722c),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_ce90,
            static_settings::float_setting_00fbce90()
        )),
        0x0126_7c84,
        None,
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cec0,
            static_settings::float_setting_00fbcec0()
        )),
        0x0126_7c90,
        None,
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cef0,
            static_settings::float_setting_00fbcef0()
        )),
        0x0126_7c9c,
        Some(0x0101_8180),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cf20,
            static_settings::float_setting_00fbcf20()
        )),
        0x0126_7ca8,
        Some(0x0101_81bc),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cf50,
            static_settings::float_setting_00fbcf50()
        )),
        0x0126_7cb4,
        Some(0x0104_7228),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cf80,
            static_settings::float_setting_00fbcf80()
        )),
        0x0126_7cc0,
        Some(0x0104_7224),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cfb0,
            static_settings::float_setting_00fbcfb0()
        )),
        0x0126_7ccc,
        Some(0x0101_e2bc),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_cfe0,
            static_settings::float_setting_00fbcfe0()
        )),
        0x0126_7cd8,
        Some(0x0101_7718),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d010,
            static_settings::float_setting_00fbd010()
        )),
        0x0126_7ce4,
        Some(0x0101_7870),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d040,
            static_settings::float_setting_00fbd040()
        )),
        0x0126_7cf0,
        Some(0x0101_7870),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d070,
            static_settings::float_setting_00fbd070()
        )),
        0x0126_7cfc,
        None,
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d0a0,
            static_settings::float_setting_00fbd0a0()
        )),
        0x0126_7d08,
        Some(0x0102_23ec),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d0d0,
            static_settings::float_setting_00fbd0d0()
        )),
        0x0126_7d14,
        Some(0x0101_8f7c),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d100,
            static_settings::float_setting_00fbd100()
        )),
        0x0126_7d20,
        Some(0x0105_86fc),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d130,
            static_settings::float_setting_00fbd130()
        )),
        0x0126_7d2c,
        None,
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d160,
            static_settings::float_setting_00fbd160()
        )),
        0x0126_7d38,
        Some(0x0101_6248),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d190,
            static_settings::float_setting_00fbd190()
        )),
        0x0126_7d44,
        Some(0x0101_3ea4),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d1c0,
            static_settings::float_setting_00fbd1c0()
        )),
        0x0126_7d50,
        Some(0x0102_1f44),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d1f0,
            static_settings::float_setting_00fbd1f0()
        )),
        0x0126_7d5c,
        Some(0x0101_7870),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d220,
            static_settings::float_setting_00fbd220()
        )),
        0x0126_7d68,
        Some(0x0101_df44),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d250,
            static_settings::float_setting_00fbd250()
        )),
        0x0126_7d74,
        None,
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d2a0,
            static_settings::float_setting_00fbd2a0()
        )),
        0x0126_7d8c,
        Some(0x010c_5164),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d2d0,
            static_settings::float_setting_00fbd2d0()
        )),
        0x0126_7d98,
        Some(0x0101_df44),
    );
}

#[test]
fn setting_from_00fbd300() {
    check_setting(
        Diff::new(entry!(
            0x00fb_d300,
            static_settings::float_setting_00fbd300()
        )),
        0x0126_7da4,
        Some(0x0101_6264),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d330,
            static_settings::float_setting_00fbd330()
        )),
        0x0126_7db0,
        Some(0x0101_df44),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d360,
            static_settings::float_setting_00fbd360()
        )),
        0x0126_7dbc,
        Some(0x0101_6248),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d3b0,
            static_settings::float_setting_00fbd3b0()
        )),
        0x0126_7dd4,
        Some(0x0105_0c48),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d3e0,
            static_settings::float_setting_00fbd3e0()
        )),
        0x0126_7de0,
        Some(0x0105_86fc),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d410,
            static_settings::float_setting_00fbd410()
        )),
        0x0126_7dec,
        Some(0x0101_8180),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d440,
            static_settings::float_setting_00fbd440()
        )),
        0x0126_7df8,
        Some(0x0101_622c),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_d490,
            static_settings::float_setting_00fbd490()
        )),
        0x0126_7e10,
        Some(0x0101_77e8),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_db20,
            static_settings::float_setting_00fbdb20()
        )),
        0x0126_8298,
        Some(0x0101_e580),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_db50,
            static_settings::float_setting_00fbdb50()
        )),
        0x0126_82a4,
        Some(0x0102_23ec),
    );
    check_setting(
        Diff::new(entry!(
            0x00fb_db80,
            static_settings::float_setting_00fbdb80()
        )),
        0x0126_82b0,
        Some(0x0101_712c),
    );
    check_setting(
        Diff::new(entry!(0x00fc_76d0, static_settings::add_setting_00fc76d0())),
        0x0126_fac8,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fc_7770, static_settings::add_setting_00fc7770())),
        0x0126_fad4,
        None,
    );
    check_setting(
        Diff::new(entry!(0x00fc_7810, static_settings::add_setting_00fc7810())),
        0x0126_fae0,
        None,
    );
}
