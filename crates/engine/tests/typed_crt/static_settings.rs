//! Both collection types, the renderer and the two float constructors, with a live exit table.
use super::{runtime::atexit_world, static_exit::map_page, *};
use engine_typed::{crt::static_settings, game_update, lockfree};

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

trait SettingDiff {
    fn with_setting(self, global: u32, source: Option<u32>) -> Self;
}

impl SettingDiff for Diff {
    fn with_setting(self, global: u32, source: Option<u32>) -> Self {
        let diff = self
            .common()
            .goes_by_address(&[0x0040_e130, 0x0044_f560, 0x0044_f570])
            .family(&game_update::GAME_UPDATE)
            .family(&lockfree::LOCKFREE);
        let diff = if source.is_some() {
            diff.inputs(&[Input::Of(VALUES)])
                .control_words(&ROUNDING_BY_THREAD)
        } else {
            diff.inputs(&[])
        };
        diff.setup(move |e, c| {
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
    }
}

#[test]
fn setting_from_00f40b10() {
    Diff::new(entry!(0x00f4_0b10, static_settings::renderer_setting_1()))
        .with_setting(0x011c_7740, Some(0x011c_744c + VALUE))
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_0c10, static_settings::renderer_setting_2()))
        .with_setting(0x011c_7568, Some(0x011c_7278 + VALUE))
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_0d10, static_settings::renderer_setting_3()))
        .with_setting(0x011c_7598, Some(0x011c_7494 + VALUE))
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_c2e0, static_settings::renderer_setting_4()))
        .with_setting(0x011c_a450, Some(0x011c_a4cc + VALUE))
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_bcb0, static_settings::renderer_setting_5()))
        .with_setting(0x011d_8724, Some(0x011d_870c + VALUE))
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_bd80, static_settings::renderer_setting_6()))
        .with_setting(0x011d_8788, Some(0x011d_8770 + VALUE))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3560, static_settings::add_setting_1()))
        .with_setting(0x011f_33bc, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3640, static_settings::add_setting_2()))
        .with_setting(0x011f_33c8, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_37f0, static_settings::font_filename_1()))
        .with_setting(0x011f_3414, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3890, static_settings::font_filename_2()))
        .with_setting(0x011f_3420, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3930, static_settings::font_filename_3()))
        .with_setting(0x011f_342c, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_39d0, static_settings::font_filename_4()))
        .with_setting(0x011f_3438, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3a70, static_settings::font_filename_5()))
        .with_setting(0x011f_3444, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3b10, static_settings::font_filename_6()))
        .with_setting(0x011f_3450, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3bb0, static_settings::font_filename_7()))
        .with_setting(0x011f_345c, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3c50, static_settings::font_filename_8()))
        .with_setting(0x011f_3468, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4390, static_settings::add_setting_3()))
        .with_setting(0x011f_35d0, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4430, static_settings::add_setting_4()))
        .with_setting(0x011f_35dc, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_44d0, static_settings::add_setting_5()))
        .with_setting(0x011f_35e8, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4570, static_settings::add_setting_6()))
        .with_setting(0x011f_35f4, Some(0x0101_e570))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4610, static_settings::add_setting_7()))
        .with_setting(0x011f_3600, Some(0x0101_df44))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_46b0, static_settings::add_setting_8()))
        .with_setting(0x011f_360c, Some(0x0101_b268))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4750, static_settings::add_setting_9()))
        .with_setting(0x011f_3618, Some(0x0101_df44))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_47f0, static_settings::add_setting_10()))
        .with_setting(0x011f_3624, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4890, static_settings::add_setting_11()))
        .with_setting(0x011f_3638, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4930, static_settings::add_setting_12()))
        .with_setting(0x011f_3644, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6c20, static_settings::add_setting_13()))
        .with_setting(0x011f_6d9c, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6cc0, static_settings::add_setting_14()))
        .with_setting(0x011f_6da8, Some(0x0105_c004))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6d60, static_settings::add_setting_15()))
        .with_setting(0x011f_6db4, Some(0x0103_d24c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6e00, static_settings::add_setting_16()))
        .with_setting(0x011f_6dc0, Some(0x0101_712c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6ea0, static_settings::add_setting_17()))
        .with_setting(0x011f_6dcc, Some(0x0102_918c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6f40, static_settings::add_setting_18()))
        .with_setting(0x011f_6dd8, Some(0x0104_7224))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6fe0, static_settings::add_setting_19()))
        .with_setting(0x011f_6de4, Some(0x0101_7868))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_70b0, static_settings::add_setting_20()))
        .with_setting(0x011f_6dfc, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7150, static_settings::add_setting_21()))
        .with_setting(0x011f_6e14, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_71f0, static_settings::add_setting_22()))
        .with_setting(0x011f_6e20, Some(0x0101_6248))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7290, static_settings::add_setting_23()))
        .with_setting(0x011f_6e2c, Some(0x0101_8180))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7330, static_settings::add_setting_24()))
        .with_setting(0x011f_6e38, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_73d0, static_settings::add_setting_25()))
        .with_setting(0x011f_6e44, Some(0x0101_8180))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7470, static_settings::add_setting_26()))
        .with_setting(0x011f_6e50, Some(0x0101_6248))
        .run()
        .assert_same();
}

#[test]
fn setting_from_00fb7510() {
    Diff::new(entry!(0x00fb_7510, static_settings::add_setting_27()))
        .with_setting(0x011f_6e5c, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_75b0, static_settings::add_setting_28()))
        .with_setting(0x011f_6e68, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7650, static_settings::add_setting_29()))
        .with_setting(0x011f_6e74, Some(0x0102_2004))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_76f0, static_settings::add_setting_30()))
        .with_setting(0x011f_6e80, Some(0x0105_0c48))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7790, static_settings::add_setting_31()))
        .with_setting(0x011f_6e8c, Some(0x0101_62c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7830, static_settings::add_setting_32()))
        .with_setting(0x011f_6e98, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_78d0, static_settings::add_setting_33()))
        .with_setting(0x011f_6ea4, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7970, static_settings::add_setting_34()))
        .with_setting(0x011f_6eb0, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7a10, static_settings::add_setting_35()))
        .with_setting(0x011f_6ebc, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7ab0, static_settings::add_setting_36()))
        .with_setting(0x011f_6ec8, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7b50, static_settings::add_setting_37()))
        .with_setting(0x011f_6ed4, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7bf0, static_settings::add_setting_38()))
        .with_setting(0x011f_6ee0, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7c90, static_settings::add_setting_39()))
        .with_setting(0x011f_7130, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7d30, static_settings::add_setting_40()))
        .with_setting(0x011f_713c, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7dd0, static_settings::add_setting_41()))
        .with_setting(0x011f_7148, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7e70, static_settings::add_setting_42()))
        .with_setting(0x011f_7154, Some(0x010a_41f0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7f10, static_settings::add_setting_43()))
        .with_setting(0x011f_7160, Some(0x0105_3114))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_7fb0, static_settings::add_setting_44()))
        .with_setting(0x011f_716c, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9520, static_settings::float_setting_1()))
        .with_setting(0x011f_9158, Some(0x0101_8204))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ae00, static_settings::float_setting_2()))
        .with_setting(0x0120_23dc, Some(0x0102_2958))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_b7e0, static_settings::add_setting_45()))
        .with_setting(0x0120_2da8, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_b880, static_settings::add_setting_46()))
        .with_setting(0x0120_2db4, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_b920, static_settings::add_setting_47()))
        .with_setting(0x0120_2dc0, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_b9c0, static_settings::add_setting_48()))
        .with_setting(0x0120_2dcc, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_bda0, static_settings::add_setting_49()))
        .with_setting(0x0120_3120, Some(0x010c_281c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_be40, static_settings::add_setting_50()))
        .with_setting(0x0120_312c, Some(0x010c_2840))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_bee0, static_settings::add_setting_51()))
        .with_setting(0x0120_3138, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_bf80, static_settings::add_setting_52()))
        .with_setting(0x0120_3144, Some(0x0101_712c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_c020, static_settings::add_setting_53()))
        .with_setting(0x0120_3150, Some(0x0102_f0f8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_c0c0, static_settings::add_setting_54()))
        .with_setting(0x0120_315c, Some(0x0102_f0f8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_c160, static_settings::add_setting_55()))
        .with_setting(0x0120_3168, Some(0x0102_f0f8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_c200, static_settings::add_setting_56()))
        .with_setting(0x0120_3174, Some(0x010c_28ec))
        .run()
        .assert_same();
}

#[test]
fn setting_from_00fbc2c0() {
    Diff::new(entry!(0x00fb_c2c0, static_settings::add_setting_57()))
        .with_setting(0x0120_3188, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_c360, static_settings::add_setting_58()))
        .with_setting(0x0120_3194, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_c400, static_settings::add_setting_59()))
        .with_setting(0x0120_31a0, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_c4a0, static_settings::add_setting_60()))
        .with_setting(0x0120_31ac, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cba0, static_settings::float_setting_3()))
        .with_setting(0x0126_7b10, Some(0x010c_42a8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cc10, static_settings::float_setting_4()))
        .with_setting(0x0126_7b34, Some(0x010c_42e8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cd10, static_settings::float_setting_5()))
        .with_setting(0x0126_7bd4, Some(0x010c_4b18))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ce30, static_settings::float_setting_6()))
        .with_setting(0x0126_7c6c, Some(0x0101_3974))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ce60, static_settings::float_setting_7()))
        .with_setting(0x0126_7c78, Some(0x0104_722c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ce90, static_settings::float_setting_8()))
        .with_setting(0x0126_7c84, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cec0, static_settings::float_setting_9()))
        .with_setting(0x0126_7c90, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cef0, static_settings::float_setting_10()))
        .with_setting(0x0126_7c9c, Some(0x0101_8180))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cf20, static_settings::float_setting_11()))
        .with_setting(0x0126_7ca8, Some(0x0101_81bc))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cf50, static_settings::float_setting_12()))
        .with_setting(0x0126_7cb4, Some(0x0104_7228))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cf80, static_settings::float_setting_13()))
        .with_setting(0x0126_7cc0, Some(0x0104_7224))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cfb0, static_settings::float_setting_14()))
        .with_setting(0x0126_7ccc, Some(0x0101_e2bc))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cfe0, static_settings::float_setting_15()))
        .with_setting(0x0126_7cd8, Some(0x0101_7718))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d010, static_settings::float_setting_16()))
        .with_setting(0x0126_7ce4, Some(0x0101_7870))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d040, static_settings::float_setting_17()))
        .with_setting(0x0126_7cf0, Some(0x0101_7870))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d070, static_settings::float_setting_18()))
        .with_setting(0x0126_7cfc, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d0a0, static_settings::float_setting_19()))
        .with_setting(0x0126_7d08, Some(0x0102_23ec))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d0d0, static_settings::float_setting_20()))
        .with_setting(0x0126_7d14, Some(0x0101_8f7c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d100, static_settings::float_setting_21()))
        .with_setting(0x0126_7d20, Some(0x0105_86fc))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d130, static_settings::float_setting_22()))
        .with_setting(0x0126_7d2c, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d160, static_settings::float_setting_23()))
        .with_setting(0x0126_7d38, Some(0x0101_6248))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d190, static_settings::float_setting_24()))
        .with_setting(0x0126_7d44, Some(0x0101_3ea4))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d1c0, static_settings::float_setting_25()))
        .with_setting(0x0126_7d50, Some(0x0102_1f44))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d1f0, static_settings::float_setting_26()))
        .with_setting(0x0126_7d5c, Some(0x0101_7870))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d220, static_settings::float_setting_27()))
        .with_setting(0x0126_7d68, Some(0x0101_df44))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d250, static_settings::float_setting_28()))
        .with_setting(0x0126_7d74, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d2a0, static_settings::float_setting_29()))
        .with_setting(0x0126_7d8c, Some(0x010c_5164))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d2d0, static_settings::float_setting_30()))
        .with_setting(0x0126_7d98, Some(0x0101_df44))
        .run()
        .assert_same();
}

#[test]
fn setting_from_00fbd300() {
    Diff::new(entry!(0x00fb_d300, static_settings::float_setting_31()))
        .with_setting(0x0126_7da4, Some(0x0101_6264))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d330, static_settings::float_setting_32()))
        .with_setting(0x0126_7db0, Some(0x0101_df44))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d360, static_settings::float_setting_33()))
        .with_setting(0x0126_7dbc, Some(0x0101_6248))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d3b0, static_settings::float_setting_34()))
        .with_setting(0x0126_7dd4, Some(0x0105_0c48))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d3e0, static_settings::float_setting_35()))
        .with_setting(0x0126_7de0, Some(0x0105_86fc))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d410, static_settings::float_setting_36()))
        .with_setting(0x0126_7dec, Some(0x0101_8180))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d440, static_settings::float_setting_37()))
        .with_setting(0x0126_7df8, Some(0x0101_622c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d490, static_settings::float_setting_38()))
        .with_setting(0x0126_7e10, Some(0x0101_77e8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_db20, static_settings::float_setting_39()))
        .with_setting(0x0126_8298, Some(0x0101_e580))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_db50, static_settings::float_setting_40()))
        .with_setting(0x0126_82a4, Some(0x0102_23ec))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_db80, static_settings::float_setting_41()))
        .with_setting(0x0126_82b0, Some(0x0101_712c))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_76d0, static_settings::add_setting_61()))
        .with_setting(0x0126_fac8, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_7770, static_settings::add_setting_62()))
        .with_setting(0x0126_fad4, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_7810, static_settings::add_setting_63()))
        .with_setting(0x0126_fae0, None)
        .run()
        .assert_same();
}
