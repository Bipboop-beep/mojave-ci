//! Game, preference and renderer settings built by the CRT at startup.

use super::static_init::register_exit;
use crate::{game_update, lockfree};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

#[derive(Clone, Copy)]
pub(super) struct Collection {
    vtable: u32,
    ensure: u32,
    singleton: u32,
}
pub(super) const INI: Collection = Collection {
    vtable: 0x0101_7720,
    ensure: 0x0044_f570,
    singleton: 0x011f_96a0,
};
pub(super) const PREFS: Collection = Collection {
    vtable: 0x0102_2738,
    ensure: 0x004d_e4a0,
    singleton: 0x011f_35a0,
};

impl Collection {
    pub(super) fn visit(self, e: &mut Engine, setting: u32, slot: u32) {
        e.mem.set_u32(setting, self.vtable);
        e.call(self.ensure, &[]);
        let instance = e.mem.u32(self.singleton);
        e.vcall(instance, slot, &args![setting]);
    }
}

enum Initial {
    Byte(u8),
    Word(u32),
    FloatAt(u32),
}
use Initial::*;

const VALUE: u32 = 4;
const NAME: u32 = 8;

fn add(e: &mut Engine, collection: Collection, global: u32, name: u32, value: Initial, exit: u32) {
    const SETTING_VTABLE: u32 = 0x0101_2120;
    const ADD_SLOT: u32 = 4;
    e.mem.set_u32(global, SETTING_VTABLE);
    e.mem.set_u32(global + NAME, name);
    match value {
        Byte(b) => e.mem.set_u8(global + VALUE, b),
        Word(w) => e.mem.set_u32(global + VALUE, w),
        FloatAt(source) => e
            .mem
            .set_u32(global + VALUE, x87_quiet_bits(e.mem.u32(source))),
    }
    collection.visit(e, global, ADD_SLOT);
    register_exit(e, exit);
}

fn ini_float(e: &mut Engine, setting: u32, name: u32, value: u32, exit: u32) {
    typed_call!(
        lockfree::FAMILY,
        0x0044_f440,
        lockfree::library::construct_float_ini_setting(e, Ptr::new(setting), name, value)
    );
    register_exit(e, exit);
}
fn copy_ini_float(e: &mut Engine, setting: u32, name: u32, source: u32, exit: u32) {
    let bits = x87_quiet_bits(e.mem.u32(source));
    ini_float(e, setting, name, bits, exit);
}

fn renderer_float(e: &mut Engine, source: u32, setting: u32, name: u32, exit: u32) {
    let slot = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, source)
    );
    let value = f32::from_bits(x87_quiet_bits(e.mem.u32(slot)));
    typed_call!(
        game_update::FAMILY,
        0x0045_d060,
        game_update::tes_settings::renderer_setting_float(
            e,
            Ptr::new(setting),
            Ptr::new(name),
            value
        )
    );
    register_exit(e, exit);
}

// Typed from 00f40b10
pub fn renderer_setting_00f40b10(e: &mut Engine) {
    renderer_float(e, 0x011c_744c, 0x011c_7740, 0x0102_2218, 0x00fc_9680);
}

// Typed from 00f40c10
pub fn renderer_setting_00f40c10(e: &mut Engine) {
    renderer_float(e, 0x011c_7278, 0x011c_7568, 0x0102_22b8, 0x00fc_96d0);
}

// Typed from 00f40d10
pub fn renderer_setting_00f40d10(e: &mut Engine) {
    renderer_float(e, 0x011c_7494, 0x011c_7598, 0x0102_2354, 0x00fc_9720);
}

// Typed from 00f4c2e0
pub fn renderer_setting_00f4c2e0(e: &mut Engine) {
    renderer_float(e, 0x011c_a4cc, 0x011c_a450, 0x0103_1218, 0x00fc_b040);
}

// Typed from 00f8bcb0
pub fn renderer_setting_00f8bcb0(e: &mut Engine) {
    renderer_float(e, 0x011d_870c, 0x011d_8724, 0x0106_e660, 0x00fd_7a30);
}

// Typed from 00f8bd80
pub fn renderer_setting_00f8bd80(e: &mut Engine) {
    renderer_float(e, 0x011d_8770, 0x011d_8788, 0x0106_e700, 0x00fd_7a70);
}

// Typed from 00fb3560
pub fn add_setting_00fb3560(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_33bc,
        0x0109_505c,
        Word(0xfffb_e9ff),
        0x00fd_a2b0,
    );
}

// Typed from 00fb3640
pub fn add_setting_00fb3640(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_33c8,
        0x0109_5074,
        Word(0x0000_0003),
        0x00fd_a330,
    );
}

// Typed from 00fb4390
pub fn add_setting_00fb4390(e: &mut Engine) {
    add(e, INI, 0x011f_35d0, 0x0109_589c, Byte(1), 0x00fd_a830);
}

// Typed from 00fb4430
pub fn add_setting_00fb4430(e: &mut Engine) {
    add(e, INI, 0x011f_35dc, 0x0109_58b4, Byte(1), 0x00fd_a8b0);
}

// Typed from 00fb44d0
pub fn add_setting_00fb44d0(e: &mut Engine) {
    add(e, INI, 0x011f_35e8, 0x0109_58d4, Byte(0), 0x00fd_a930);
}

// Typed from 00fb4570
pub fn add_setting_00fb4570(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_35f4,
        0x0109_58f0,
        FloatAt(0x0101_e570),
        0x00fd_a9b0,
    );
}

// Typed from 00fb4610
pub fn add_setting_00fb4610(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_3600,
        0x0109_5910,
        FloatAt(0x0101_df44),
        0x00fd_aa30,
    );
}

// Typed from 00fb46b0
pub fn add_setting_00fb46b0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_360c,
        0x0109_5930,
        FloatAt(0x0101_b268),
        0x00fd_aab0,
    );
}

// Typed from 00fb4750
pub fn add_setting_00fb4750(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_3618,
        0x0109_5954,
        FloatAt(0x0101_df44),
        0x00fd_ab30,
    );
}

// Typed from 00fb47f0
pub fn add_setting_00fb47f0(e: &mut Engine) {
    add(e, INI, 0x011f_3624, 0x0109_5978, Word(0), 0x00fd_abb0);
}

// Typed from 00fb4890
pub fn add_setting_00fb4890(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_3638,
        0x0109_59a4,
        Word(0x0009_27c0),
        0x00fd_ac30,
    );
}

// Typed from 00fb4930
pub fn add_setting_00fb4930(e: &mut Engine) {
    add(e, INI, 0x011f_3644, 0x0109_59c8, Byte(1), 0x00fd_acb0);
}

// Typed from 00fb6c20
pub fn add_setting_00fb6c20(e: &mut Engine) {
    add(e, INI, 0x011f_6d9c, 0x010a_325c, Byte(1), 0x00fd_b2c0);
}

// Typed from 00fb6cc0
pub fn add_setting_00fb6cc0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6da8,
        0x010a_3270,
        FloatAt(0x0105_c004),
        0x00fd_b340,
    );
}

// Typed from 00fb6d60
pub fn add_setting_00fb6d60(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6db4,
        0x010a_328c,
        FloatAt(0x0103_d24c),
        0x00fd_b3c0,
    );
}

// Typed from 00fb6e00
pub fn add_setting_00fb6e00(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6dc0,
        0x010a_32a8,
        FloatAt(0x0101_712c),
        0x00fd_b440,
    );
}

// Typed from 00fb6ea0
pub fn add_setting_00fb6ea0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6dcc,
        0x010a_32b8,
        FloatAt(0x0102_918c),
        0x00fd_b4c0,
    );
}

// Typed from 00fb6f40
pub fn add_setting_00fb6f40(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6dd8,
        0x010a_32c8,
        FloatAt(0x0104_7224),
        0x00fd_b540,
    );
}

// Typed from 00fb6fe0
pub fn add_setting_00fb6fe0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6de4,
        0x010a_32d8,
        FloatAt(0x0101_7868),
        0x00fd_b5c0,
    );
}

// Typed from 00fb70b0
pub fn add_setting_00fb70b0(e: &mut Engine) {
    add(e, INI, 0x011f_6dfc, 0x010a_32ec, Byte(0), 0x00fd_b650);
}

// Typed from 00fb7150
pub fn add_setting_00fb7150(e: &mut Engine) {
    add(
        e,
        PREFS,
        0x011f_6e14,
        0x010a_3758,
        Word(0x3f80_0000),
        0x00fd_b6d0,
    );
}

// Typed from 00fb71f0
pub fn add_setting_00fb71f0(e: &mut Engine) {
    add(
        e,
        PREFS,
        0x011f_6e20,
        0x010a_3774,
        FloatAt(0x0101_6248),
        0x00fd_b750,
    );
}

// Typed from 00fb7290
pub fn add_setting_00fb7290(e: &mut Engine) {
    add(
        e,
        PREFS,
        0x011f_6e2c,
        0x010a_3790,
        FloatAt(0x0101_8180),
        0x00fd_b7d0,
    );
}

// Typed from 00fb7330
pub fn add_setting_00fb7330(e: &mut Engine) {
    add(
        e,
        PREFS,
        0x011f_6e38,
        0x010a_37ac,
        Word(0x3f80_0000),
        0x00fd_b850,
    );
}

// Typed from 00fb73d0
pub fn add_setting_00fb73d0(e: &mut Engine) {
    add(
        e,
        PREFS,
        0x011f_6e44,
        0x010a_37c8,
        FloatAt(0x0101_8180),
        0x00fd_b8d0,
    );
}

// Typed from 00fb7470
pub fn add_setting_00fb7470(e: &mut Engine) {
    add(
        e,
        PREFS,
        0x011f_6e50,
        0x010a_37e4,
        FloatAt(0x0101_6248),
        0x00fd_b950,
    );
}

// Typed from 00fb7510
pub fn add_setting_00fb7510(e: &mut Engine) {
    add(e, INI, 0x011f_6e5c, 0x010a_3800, Byte(1), 0x00fd_b9d0);
}

// Typed from 00fb75b0
pub fn add_setting_00fb75b0(e: &mut Engine) {
    add(e, INI, 0x011f_6e68, 0x010a_3820, Word(0), 0x00fd_ba50);
}

// Typed from 00fb7650
pub fn add_setting_00fb7650(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6e74,
        0x010a_3838,
        FloatAt(0x0102_2004),
        0x00fd_bad0,
    );
}

// Typed from 00fb76f0
pub fn add_setting_00fb76f0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6e80,
        0x010a_3850,
        FloatAt(0x0105_0c48),
        0x00fd_bb50,
    );
}

// Typed from 00fb7790
pub fn add_setting_00fb7790(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6e8c,
        0x010a_386c,
        FloatAt(0x0101_62c0),
        0x00fd_bbd0,
    );
}

// Typed from 00fb7830
pub fn add_setting_00fb7830(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6e98,
        0x010a_388c,
        Word(0x3f80_0000),
        0x00fd_bc50,
    );
}

// Typed from 00fb78d0
pub fn add_setting_00fb78d0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6ea4,
        0x010a_38ac,
        Word(0x0000_2328),
        0x00fd_bcd0,
    );
}

// Typed from 00fb7970
pub fn add_setting_00fb7970(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6eb0,
        0x010a_38d0,
        Word(0x0000_0bb8),
        0x00fd_bd50,
    );
}

// Typed from 00fb7a10
pub fn add_setting_00fb7a10(e: &mut Engine) {
    add(e, INI, 0x011f_6ebc, 0x010a_38f4, Byte(1), 0x00fd_bdd0);
}

// Typed from 00fb7ab0
pub fn add_setting_00fb7ab0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6ec8,
        0x010a_390c,
        Word(0x0000_0800),
        0x00fd_be50,
    );
}

// Typed from 00fb7b50
pub fn add_setting_00fb7b50(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6ed4,
        0x010a_3924,
        Word(0x0000_0100),
        0x00fd_bed0,
    );
}

// Typed from 00fb7bf0
pub fn add_setting_00fb7bf0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_6ee0,
        0x010a_3944,
        Word(0x0000_0002),
        0x00fd_bf50,
    );
}

// Typed from 00fb7c90
pub fn add_setting_00fb7c90(e: &mut Engine) {
    add(e, INI, 0x011f_7130, 0x010a_41a0, Byte(0), 0x00fd_bff0);
}

// Typed from 00fb7d30
pub fn add_setting_00fb7d30(e: &mut Engine) {
    add(e, INI, 0x011f_713c, 0x010a_41c0, Word(0x80), 0x00fd_c070);
}

// Typed from 00fb7dd0
pub fn add_setting_00fb7dd0(e: &mut Engine) {
    add(e, INI, 0x011f_7148, 0x010a_41d0, Word(0x8000), 0x00fd_c0f0);
}

// Typed from 00fb7e70
pub fn add_setting_00fb7e70(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_7154,
        0x010a_41f4,
        FloatAt(0x010a_41f0),
        0x00fd_c170,
    );
}

// Typed from 00fb7f10
pub fn add_setting_00fb7f10(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_7160,
        0x010a_4210,
        FloatAt(0x0105_3114),
        0x00fd_c1f0,
    );
}

// Typed from 00fb7fb0
pub fn add_setting_00fb7fb0(e: &mut Engine) {
    add(
        e,
        INI,
        0x011f_716c,
        0x010a_4228,
        Word(0x3f80_0000),
        0x00fd_c270,
    );
}

// Typed from 00fb9520
pub fn float_setting_00fb9520(e: &mut Engine) {
    copy_ini_float(e, 0x011f_9158, 0x010a_91c0, 0x0101_8204, 0x00fd_c790);
}

// Typed from 00fbae00
pub fn float_setting_00fbae00(e: &mut Engine) {
    copy_ini_float(e, 0x0120_23dc, 0x010b_c44c, 0x0102_2958, 0x00fd_d370);
}

// Typed from 00fbb7e0
pub fn add_setting_00fbb7e0(e: &mut Engine) {
    add(e, INI, 0x0120_2da8, 0x010c_1774, Word(5), 0x00fd_d440);
}

// Typed from 00fbb880
pub fn add_setting_00fbb880(e: &mut Engine) {
    add(e, INI, 0x0120_2db4, 0x010c_179c, Word(0x14), 0x00fd_d4c0);
}

// Typed from 00fbb920
pub fn add_setting_00fbb920(e: &mut Engine) {
    add(e, INI, 0x0120_2dc0, 0x010c_17dc, Word(0x32), 0x00fd_d540);
}

// Typed from 00fbb9c0
pub fn add_setting_00fbb9c0(e: &mut Engine) {
    add(e, INI, 0x0120_2dcc, 0x010c_180c, Word(0x14), 0x00fd_d5c0);
}

// Typed from 00fbbda0
pub fn add_setting_00fbbda0(e: &mut Engine) {
    add(
        e,
        INI,
        0x0120_3120,
        0x010c_2820,
        FloatAt(0x010c_281c),
        0x00fd_d6d0,
    );
}

// Typed from 00fbbe40
pub fn add_setting_00fbbe40(e: &mut Engine) {
    add(
        e,
        INI,
        0x0120_312c,
        0x010c_2844,
        FloatAt(0x010c_2840),
        0x00fd_d750,
    );
}

// Typed from 00fbbee0
pub fn add_setting_00fbbee0(e: &mut Engine) {
    add(
        e,
        INI,
        0x0120_3138,
        0x010c_2864,
        Word(1.0f32.to_bits()),
        0x00fd_d7d0,
    );
}

// Typed from 00fbbf80
pub fn add_setting_00fbbf80(e: &mut Engine) {
    add(
        e,
        INI,
        0x0120_3144,
        0x010c_2884,
        FloatAt(0x0101_712c),
        0x00fd_d850,
    );
}

// Typed from 00fbc020
pub fn add_setting_00fbc020(e: &mut Engine) {
    add(
        e,
        INI,
        0x0120_3150,
        0x010c_289c,
        FloatAt(0x0102_f0f8),
        0x00fd_d8d0,
    );
}

// Typed from 00fbc0c0
pub fn add_setting_00fbc0c0(e: &mut Engine) {
    add(
        e,
        INI,
        0x0120_315c,
        0x010c_28b0,
        FloatAt(0x0102_f0f8),
        0x00fd_d950,
    );
}

// Typed from 00fbc160
pub fn add_setting_00fbc160(e: &mut Engine) {
    add(
        e,
        INI,
        0x0120_3168,
        0x010c_28cc,
        FloatAt(0x0102_f0f8),
        0x00fd_d9d0,
    );
}

// Typed from 00fbc200
pub fn add_setting_00fbc200(e: &mut Engine) {
    add(
        e,
        INI,
        0x0120_3174,
        0x010c_28f0,
        FloatAt(0x010c_28ec),
        0x00fd_da50,
    );
}

// Typed from 00fbc2c0
pub fn add_setting_00fbc2c0(e: &mut Engine) {
    add(e, INI, 0x0120_3188, 0x010c_291c, Byte(0), 0x00fd_dad0);
}

// Typed from 00fbc360
pub fn add_setting_00fbc360(e: &mut Engine) {
    add(e, INI, 0x0120_3194, 0x010c_2938, Word(0x14), 0x00fd_db50);
}

// Typed from 00fbc400
pub fn add_setting_00fbc400(e: &mut Engine) {
    add(e, INI, 0x0120_31a0, 0x010c_2958, Word(0x28), 0x00fd_dbd0);
}

// Typed from 00fbc4a0
pub fn add_setting_00fbc4a0(e: &mut Engine) {
    add(e, INI, 0x0120_31ac, 0x010c_2978, Word(0x7d0), 0x00fd_dc50);
}

// Typed from 00fbcba0
pub fn float_setting_00fbcba0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7b10, 0x010c_4290, 0x010c_42a8, 0x00fd_ddd0);
}

// Typed from 00fbcc10
pub fn float_setting_00fbcc10(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7b34, 0x010c_42d8, 0x010c_42e8, 0x00fd_de00);
}

// Typed from 00fbcd10
pub fn float_setting_00fbcd10(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7bd4, 0x010c_4af4, 0x010c_4b18, 0x00fd_de60);
}

// Typed from 00fbce30
pub fn float_setting_00fbce30(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7c6c, 0x010c_4e90, 0x0101_3974, 0x00fd_def0);
}

// Typed from 00fbce60
pub fn float_setting_00fbce60(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7c78, 0x010c_4ea8, 0x0104_722c, 0x00fd_df00);
}

// Typed from 00fbce90
pub fn float_setting_00fbce90(e: &mut Engine) {
    ini_float(e, 0x0126_7c84, 0x010c_4ec4, 0, 0x00fd_df10);
}

// Typed from 00fbcec0
pub fn float_setting_00fbcec0(e: &mut Engine) {
    ini_float(e, 0x0126_7c90, 0x010c_4ee4, 0x3f80_0000, 0x00fd_df20);
}

// Typed from 00fbcef0
pub fn float_setting_00fbcef0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7c9c, 0x010c_4f04, 0x0101_8180, 0x00fd_df30);
}

// Typed from 00fbcf20
pub fn float_setting_00fbcf20(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7ca8, 0x010c_4f20, 0x0101_81bc, 0x00fd_df40);
}

// Typed from 00fbcf50
pub fn float_setting_00fbcf50(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7cb4, 0x010c_4f3c, 0x0104_7228, 0x00fd_df50);
}

// Typed from 00fbcf80
pub fn float_setting_00fbcf80(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7cc0, 0x010c_4f64, 0x0104_7224, 0x00fd_df60);
}

// Typed from 00fbcfb0
pub fn float_setting_00fbcfb0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7ccc, 0x010c_4f8c, 0x0101_e2bc, 0x00fd_df70);
}

// Typed from 00fbcfe0
pub fn float_setting_00fbcfe0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7cd8, 0x010c_4fa4, 0x0101_7718, 0x00fd_df80);
}

// Typed from 00fbd010
pub fn float_setting_00fbd010(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7ce4, 0x010c_4fc8, 0x0101_7870, 0x00fd_df90);
}

// Typed from 00fbd040
pub fn float_setting_00fbd040(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7cf0, 0x010c_4fec, 0x0101_7870, 0x00fd_dfa0);
}

// Typed from 00fbd070
pub fn float_setting_00fbd070(e: &mut Engine) {
    ini_float(e, 0x0126_7cfc, 0x010c_5010, 0x3f80_0000, 0x00fd_dfb0);
}

// Typed from 00fbd0a0
pub fn float_setting_00fbd0a0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d08, 0x010c_5034, 0x0102_23ec, 0x00fd_dfc0);
}

// Typed from 00fbd0d0
pub fn float_setting_00fbd0d0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d14, 0x010c_504c, 0x0101_8f7c, 0x00fd_dfd0);
}

// Typed from 00fbd100
pub fn float_setting_00fbd100(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d20, 0x010c_5064, 0x0105_86fc, 0x00fd_dfe0);
}

// Typed from 00fbd130
pub fn float_setting_00fbd130(e: &mut Engine) {
    ini_float(e, 0x0126_7d2c, 0x010c_5078, 0x3f80_0000, 0x00fd_dff0);
}

// Typed from 00fbd160
pub fn float_setting_00fbd160(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d38, 0x010c_5090, 0x0101_6248, 0x00fd_e000);
}

// Typed from 00fbd190
pub fn float_setting_00fbd190(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d44, 0x010c_50ac, 0x0101_3ea4, 0x00fd_e010);
}

// Typed from 00fbd1c0
pub fn float_setting_00fbd1c0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d50, 0x010c_50c0, 0x0102_1f44, 0x00fd_e020);
}

// Typed from 00fbd1f0
pub fn float_setting_00fbd1f0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d5c, 0x010c_50dc, 0x0101_7870, 0x00fd_e030);
}

// Typed from 00fbd220
pub fn float_setting_00fbd220(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d68, 0x010c_50fc, 0x0101_df44, 0x00fd_e040);
}

// Typed from 00fbd250
pub fn float_setting_00fbd250(e: &mut Engine) {
    ini_float(e, 0x0126_7d74, 0x010c_5114, 0x3f80_0000, 0x00fd_e050);
}

// Typed from 00fbd2a0
pub fn float_setting_00fbd2a0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d8c, 0x010c_5144, 0x010c_5164, 0x00fd_e070);
}

// Typed from 00fbd2d0
pub fn float_setting_00fbd2d0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7d98, 0x010c_5168, 0x0101_df44, 0x00fd_e080);
}

// Typed from 00fbd300
pub fn float_setting_00fbd300(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7da4, 0x010c_517c, 0x0101_6264, 0x00fd_e090);
}

// Typed from 00fbd330
pub fn float_setting_00fbd330(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7db0, 0x010c_5198, 0x0101_df44, 0x00fd_e0a0);
}

// Typed from 00fbd360
pub fn float_setting_00fbd360(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7dbc, 0x010c_51b4, 0x0101_6248, 0x00fd_e0b0);
}

// Typed from 00fbd3b0
pub fn float_setting_00fbd3b0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7dd4, 0x010c_51ec, 0x0105_0c48, 0x00fd_e0d0);
}

// Typed from 00fbd3e0
pub fn float_setting_00fbd3e0(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7de0, 0x010c_5208, 0x0105_86fc, 0x00fd_e0e0);
}

// Typed from 00fbd410
pub fn float_setting_00fbd410(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7dec, 0x010c_5224, 0x0101_8180, 0x00fd_e0f0);
}

// Typed from 00fbd440
pub fn float_setting_00fbd440(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7df8, 0x010c_5240, 0x0101_622c, 0x00fd_e100);
}

// Typed from 00fbd490
pub fn float_setting_00fbd490(e: &mut Engine) {
    copy_ini_float(e, 0x0126_7e10, 0x010c_5278, 0x0101_77e8, 0x00fd_e120);
}

// Typed from 00fbdb20
pub fn float_setting_00fbdb20(e: &mut Engine) {
    copy_ini_float(e, 0x0126_8298, 0x010c_73a8, 0x0101_e580, 0x00fd_e1f0);
}

// Typed from 00fbdb50
pub fn float_setting_00fbdb50(e: &mut Engine) {
    copy_ini_float(e, 0x0126_82a4, 0x010c_73c0, 0x0102_23ec, 0x00fd_e200);
}

// Typed from 00fbdb80
pub fn float_setting_00fbdb80(e: &mut Engine) {
    copy_ini_float(e, 0x0126_82b0, 0x010c_73dc, 0x0101_712c, 0x00fd_e210);
}

// Typed from 00fc76d0
pub fn add_setting_00fc76d0(e: &mut Engine) {
    add(e, INI, 0x0126_fac8, 0x010f_1dbc, Byte(1), 0x00fd_e3d0);
}

// Typed from 00fc7770
pub fn add_setting_00fc7770(e: &mut Engine) {
    add(
        e,
        INI,
        0x0126_fad4,
        0x010f_1ddc,
        Word(0x0190_0000),
        0x00fd_e450,
    );
}

// Typed from 00fc7810
pub fn add_setting_00fc7810(e: &mut Engine) {
    add(e, INI, 0x0126_fae0, 0x010f_1df8, Word(3), 0x00fd_e4d0);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00f4_0b10, renderer_setting_00f40b10()),
        entry!(0x00f4_0c10, renderer_setting_00f40c10()),
        entry!(0x00f4_0d10, renderer_setting_00f40d10()),
        entry!(0x00f4_c2e0, renderer_setting_00f4c2e0()),
        entry!(0x00f8_bcb0, renderer_setting_00f8bcb0()),
        entry!(0x00f8_bd80, renderer_setting_00f8bd80()),
        entry!(0x00fb_3560, add_setting_00fb3560()),
        entry!(0x00fb_3640, add_setting_00fb3640()),
        entry!(0x00fb_4390, add_setting_00fb4390()),
        entry!(0x00fb_4430, add_setting_00fb4430()),
        entry!(0x00fb_44d0, add_setting_00fb44d0()),
        entry!(0x00fb_4570, add_setting_00fb4570()),
        entry!(0x00fb_4610, add_setting_00fb4610()),
        entry!(0x00fb_46b0, add_setting_00fb46b0()),
        entry!(0x00fb_4750, add_setting_00fb4750()),
        entry!(0x00fb_47f0, add_setting_00fb47f0()),
        entry!(0x00fb_4890, add_setting_00fb4890()),
        entry!(0x00fb_4930, add_setting_00fb4930()),
        entry!(0x00fb_6c20, add_setting_00fb6c20()),
        entry!(0x00fb_6cc0, add_setting_00fb6cc0()),
        entry!(0x00fb_6d60, add_setting_00fb6d60()),
        entry!(0x00fb_6e00, add_setting_00fb6e00()),
        entry!(0x00fb_6ea0, add_setting_00fb6ea0()),
        entry!(0x00fb_6f40, add_setting_00fb6f40()),
        entry!(0x00fb_6fe0, add_setting_00fb6fe0()),
        entry!(0x00fb_70b0, add_setting_00fb70b0()),
        entry!(0x00fb_7150, add_setting_00fb7150()),
        entry!(0x00fb_71f0, add_setting_00fb71f0()),
        entry!(0x00fb_7290, add_setting_00fb7290()),
        entry!(0x00fb_7330, add_setting_00fb7330()),
        entry!(0x00fb_73d0, add_setting_00fb73d0()),
        entry!(0x00fb_7470, add_setting_00fb7470()),
        entry!(0x00fb_7510, add_setting_00fb7510()),
        entry!(0x00fb_75b0, add_setting_00fb75b0()),
        entry!(0x00fb_7650, add_setting_00fb7650()),
        entry!(0x00fb_76f0, add_setting_00fb76f0()),
        entry!(0x00fb_7790, add_setting_00fb7790()),
        entry!(0x00fb_7830, add_setting_00fb7830()),
        entry!(0x00fb_78d0, add_setting_00fb78d0()),
        entry!(0x00fb_7970, add_setting_00fb7970()),
        entry!(0x00fb_7a10, add_setting_00fb7a10()),
        entry!(0x00fb_7ab0, add_setting_00fb7ab0()),
        entry!(0x00fb_7b50, add_setting_00fb7b50()),
        entry!(0x00fb_7bf0, add_setting_00fb7bf0()),
        entry!(0x00fb_7c90, add_setting_00fb7c90()),
        entry!(0x00fb_7d30, add_setting_00fb7d30()),
        entry!(0x00fb_7dd0, add_setting_00fb7dd0()),
        entry!(0x00fb_7e70, add_setting_00fb7e70()),
        entry!(0x00fb_7f10, add_setting_00fb7f10()),
        entry!(0x00fb_7fb0, add_setting_00fb7fb0()),
        entry!(0x00fb_9520, float_setting_00fb9520()),
        entry!(0x00fb_ae00, float_setting_00fbae00()),
        entry!(0x00fb_b7e0, add_setting_00fbb7e0()),
        entry!(0x00fb_b880, add_setting_00fbb880()),
        entry!(0x00fb_b920, add_setting_00fbb920()),
        entry!(0x00fb_b9c0, add_setting_00fbb9c0()),
        entry!(0x00fb_bda0, add_setting_00fbbda0()),
        entry!(0x00fb_be40, add_setting_00fbbe40()),
        entry!(0x00fb_bee0, add_setting_00fbbee0()),
        entry!(0x00fb_bf80, add_setting_00fbbf80()),
        entry!(0x00fb_c020, add_setting_00fbc020()),
        entry!(0x00fb_c0c0, add_setting_00fbc0c0()),
        entry!(0x00fb_c160, add_setting_00fbc160()),
        entry!(0x00fb_c200, add_setting_00fbc200()),
        entry!(0x00fb_c2c0, add_setting_00fbc2c0()),
        entry!(0x00fb_c360, add_setting_00fbc360()),
        entry!(0x00fb_c400, add_setting_00fbc400()),
        entry!(0x00fb_c4a0, add_setting_00fbc4a0()),
        entry!(0x00fb_cba0, float_setting_00fbcba0()),
        entry!(0x00fb_cc10, float_setting_00fbcc10()),
        entry!(0x00fb_cd10, float_setting_00fbcd10()),
        entry!(0x00fb_ce30, float_setting_00fbce30()),
        entry!(0x00fb_ce60, float_setting_00fbce60()),
        entry!(0x00fb_ce90, float_setting_00fbce90()),
        entry!(0x00fb_cec0, float_setting_00fbcec0()),
        entry!(0x00fb_cef0, float_setting_00fbcef0()),
        entry!(0x00fb_cf20, float_setting_00fbcf20()),
        entry!(0x00fb_cf50, float_setting_00fbcf50()),
        entry!(0x00fb_cf80, float_setting_00fbcf80()),
        entry!(0x00fb_cfb0, float_setting_00fbcfb0()),
        entry!(0x00fb_cfe0, float_setting_00fbcfe0()),
        entry!(0x00fb_d010, float_setting_00fbd010()),
        entry!(0x00fb_d040, float_setting_00fbd040()),
        entry!(0x00fb_d070, float_setting_00fbd070()),
        entry!(0x00fb_d0a0, float_setting_00fbd0a0()),
        entry!(0x00fb_d0d0, float_setting_00fbd0d0()),
        entry!(0x00fb_d100, float_setting_00fbd100()),
        entry!(0x00fb_d130, float_setting_00fbd130()),
        entry!(0x00fb_d160, float_setting_00fbd160()),
        entry!(0x00fb_d190, float_setting_00fbd190()),
        entry!(0x00fb_d1c0, float_setting_00fbd1c0()),
        entry!(0x00fb_d1f0, float_setting_00fbd1f0()),
        entry!(0x00fb_d220, float_setting_00fbd220()),
        entry!(0x00fb_d250, float_setting_00fbd250()),
        entry!(0x00fb_d2a0, float_setting_00fbd2a0()),
        entry!(0x00fb_d2d0, float_setting_00fbd2d0()),
        entry!(0x00fb_d300, float_setting_00fbd300()),
        entry!(0x00fb_d330, float_setting_00fbd330()),
        entry!(0x00fb_d360, float_setting_00fbd360()),
        entry!(0x00fb_d3b0, float_setting_00fbd3b0()),
        entry!(0x00fb_d3e0, float_setting_00fbd3e0()),
        entry!(0x00fb_d410, float_setting_00fbd410()),
        entry!(0x00fb_d440, float_setting_00fbd440()),
        entry!(0x00fb_d490, float_setting_00fbd490()),
        entry!(0x00fb_db20, float_setting_00fbdb20()),
        entry!(0x00fb_db50, float_setting_00fbdb50()),
        entry!(0x00fb_db80, float_setting_00fbdb80()),
        entry!(0x00fc_76d0, add_setting_00fc76d0()),
        entry!(0x00fc_7770, add_setting_00fc7770()),
        entry!(0x00fc_7810, add_setting_00fc7810()),
    ]
}
