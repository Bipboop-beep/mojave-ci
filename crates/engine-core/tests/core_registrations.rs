//! Keep the order seen by callers that register or replace the game's functions.
use engine_core::prelude::*;
use engine_core::units::{crt, platform};

engine_core::assemble!();

const PLATFORM: [u32; 17] = [
    0x0044_24e0,
    0x0044_2550,
    0x0040_1020,
    0x0040_1030,
    0x00af_2640,
    0x00af_2c90,
    0x00af_2d40,
    0x00af_2d70,
    0x00af_30a0,
    0x00af_2e50,
    0x00af_2ed0,
    0x00af_2f20,
    0x00af_3020,
    0x00af_33f0,
    0x0085_26c0,
    0x00aa_3e40,
    0x00aa_4060,
];

const CRT: [u32; 832] = [
    0x00ec_dd16,
    0x00ec_5fce,
    0x00ec_be7c,
    0x00ec_bf05,
    0x00ec_6380,
    0x0040_1000,
    0x0040_1460,
    0x0040_3d30,
    0x00ec_3bf0,
    0x00ed_0cdf,
    0x00ec_d291,
    0x00ec_cf5d,
    0x00ec_d31f,
    0x00ed_0d24,
    0x00ec_8d08,
    0x00ec_8ad9,
    0x00ed_1165,
    0x00ed_11de,
    0x00ec_f742,
    0x00ed_3cdf,
    0x00ec_660e,
    0x00ed_419c,
    0x00ee_13a3,
    0x00ed_41e7,
    0x00ec_cc25,
    0x00ed_0f17,
    0x00ed_0f92,
    0x00ed_0f89,
    0x00ed_100d,
    0x00ed_1004,
    0x00ed_e1fc,
    0x00ed_e18d,
    0x00ed_2c6f,
    0x00ed_e17e,
    0x00ed_df6c,
    0x00ec_5eec,
    0x00ed_1538,
    0x00ec_cf0f,
    0x00ed_e19c,
    0x00ed_ddbd,
    0x00ed_df30,
    0x00ed_de76,
    0x00ed_df39,
    0x00ed_de5f,
    0x00ec_cc55,
    0x00ed_1153,
    0x00ed_115c,
    0x00ed_107e,
    0x00ed_1041,
    0x00ed_1327,
    0x00ec_f704,
    0x00ee_11e9,
    0x00ed_de08,
    0x00ed_2ab7,
    0x00ed_290c,
    0x00ec_cedb,
    0x00ec_f5b6,
    0x00ec_f645,
    0x00ec_f46d,
    0x00ee_13e5,
    0x00ee_142e,
    0x00ec_d1c7,
    0x00ec_8e14,
    0x00ed_11f8,
    0x00ec_782f,
    0x00ed_5abb,
    0x00ec_8660,
    0x00ec_adda,
    0x00ec_658f,
    0x00ec_6468,
    0x00ec_cd99,
    0x00ec_9e10,
    0x00ec_605d,
    0x00ec_85e3,
    0x00ec_9650,
    0x00ed_159c,
    0x00ec_ddf1,
    0x00ec_7c30,
    0x00ec_c590,
    0x00ec_cca9,
    0x00ec_c7b0,
    0x00ed_2ec8,
    0x00ed_4638,
    0x00ec_df44,
    0x00ed_27c5,
    0x00ec_9a47,
    0x00ec_9907,
    0x00ec_b086,
    0x00ec_e01b,
    0x00ec_e08e,
    0x00ec_9890,
    0x00ec_9983,
    0x00ec_af24,
    0x00ec_85f6,
    0x00ec_85a1,
    0x00ec_8609,
    0x00ee_2e45,
    0x00ee_2d3e,
    0x00ee_2dbf,
    0x00ee_2ebc,
    0x00ee_2f5c,
    0x00ee_2f83,
    0x00ed_d009,
    0x00ee_1fa7,
    0x00ee_202c,
    0x00ee_2145,
    0x00ed_809e,
    0x00ed_813a,
    0x00ed_c743,
    0x00ee_311d,
    0x00ee_383c,
    0x00ee_3908,
    0x00ed_8238,
    0x00ec_e05c,
    0x00ec_e0ca,
    0x00ed_8501,
    0x00ed_806c,
    0x00ed_8207,
    0x00ec_d8e6,
    0x00ed_ecf7,
    0x00ed_2d64,
    0x00ec_9774,
    0x00ed_7d48,
    0x00ed_7de4,
    0x00ed_2efb,
    0x00ec_c4f0,
    0x00ee_2315,
    0x00ec_9df9,
    0x00ed_2f21,
    0x00ec_dbf6,
    0x00ed_f36b,
    0x00ed_f2ae,
    0x00ee_47cb,
    0x00ee_18cb,
    0x00ed_22cc,
    0x00ed_2211,
    0x00ed_211a,
    0x00ed_1d87,
    0x00ed_1cb7,
    0x00ed_1b48,
    0x00ed_1b03,
    0x00ec_a4c8,
    0x00ec_62f6,
    0x00ec_5f70,
    0x00ec_5f93,
    0x00ec_e381,
    0x00ec_e3ca,
    0x00ec_e5fc,
    0x00ec_e62d,
    0x00ec_e645,
    0x00ec_e6de,
    0x00ec_e76b,
    0x00ec_e7e1,
    0x00ec_e960,
    0x00ec_e9f2,
    0x00ec_ea60,
    0x00ec_eb54,
    0x00ec_eeb8,
    0x00ed_f49f,
    0x00ed_62f0,
    0x00ed_6407,
    0x00ed_6414,
    0x00ed_641f,
    0x00ed_642a,
    0x00ed_6430,
    0x00ed_6436,
    0x00ed_643c,
    0x00ed_6442,
    0x00ed_6463,
    0x00ed_647e,
    0x00ed_649a,
    0x00ed_64aa,
    0x00ed_64be,
    0x00ed_64ce,
    0x00ed_64f3,
    0x00ed_6512,
    0x00ed_6532,
    0x00ed_6546,
    0x00ed_655e,
    0x00ed_6572,
    0x00ed_6597,
    0x00ed_65b6,
    0x00ed_65d6,
    0x00ed_65ea,
    0x00ed_6602,
    0x00ed_6616,
    0x00ed_663b,
    0x00ed_665a,
    0x00ed_667a,
    0x00ed_668e,
    0x00ed_66a6,
    0x00ed_66ba,
    0x00ed_66df,
    0x00ed_66fe,
    0x00ed_671e,
    0x00ed_6732,
    0x00ed_674a,
    0x00ed_675e,
    0x00ed_6783,
    0x00ed_67a2,
    0x00ed_67c2,
    0x00ed_67d6,
    0x00ed_67ee,
    0x00ed_6802,
    0x00ed_6827,
    0x00ed_6846,
    0x00ed_6866,
    0x00ed_687a,
    0x00ed_6892,
    0x00ed_68a6,
    0x00ed_68b9,
    0x00ed_68cc,
    0x00ed_6918,
    0x00ed_6964,
    0x00ed_6998,
    0x00ed_69cc,
    0x00ed_6a18,
    0x00ed_6a64,
    0x00ed_6a98,
    0x00ed_6acc,
    0x00ed_6ae1,
    0x00ed_6af6,
    0x00ed_6cfc,
    0x00ed_e263,
    0x00ed_e579,
    0x00ed_e731,
    0x00ed_ea12,
    0x00ec_ef9e,
    0x00ed_1714,
    0x00ed_1759,
    0x00ec_e255,
    0x00ec_e288,
    0x00ec_e2be,
    0x00ec_5ed6,
    0x00ed_f5ed,
    0x00ed_f5e4,
    0x00ed_f60c,
    0x00ed_1550,
    0x00ed_872e,
    0x00ed_8745,
    0x00ed_875e,
    0x00ed_8778,
    0x00ed_863c,
    0x00ed_86cc,
    0x00ed_8712,
    0x00ec_c8e0,
    0x00ed_f4d8,
    0x00ed_f53d,
    0x00ed_f4f8,
    0x00ec_e202,
    0x00ec_e104,
    0x00ed_f6d0,
    0x00ed_f8aa,
    0x00ed_f610,
    0x00ec_44b5,
    0x00ec_5fbc,
    0x00ec_c49c,
    0x00ec_c4c6,
    0x00ec_e53c,
    0x00ec_e9e9,
    0x00ed_1910,
    0x00ed_5b85,
    0x00ed_e1d4,
    0x00ed_f400,
    0x00ee_617a,
    0x00ee_5fc4,
    0x00ee_1c43,
    0x00ec_5f4d,
    0x00ed_2518,
    0x00ed_24da,
    0x00ed_24af,
    0x00ee_1a98,
    0x00ee_5bf0,
    0x00ee_5ac2,
    0x00ee_5b50,
    0x00ed_5b3c,
    0x00ec_5ec0,
    0x00ec_6522,
    0x00ec_7595,
    0x00ec_75b1,
    0x00ec_913a,
    0x00ec_9886,
    0x00ec_9a3d,
    0x00ec_ada6,
    0x00ec_adb8,
    0x00ec_aebb,
    0x00ec_af0c,
    0x00ec_b0fe,
    0x00ec_bc5b,
    0x00ec_cc7e,
    0x00ec_ccd3,
    0x00ec_ccf0,
    0x00ec_cd14,
    0x00ec_ceb0,
    0x00ec_cec5,
    0x00ec_dffb,
    0x00ec_f7ac,
    0x00ed_08c8,
    0x00ed_0cb9,
    0x00ed_0d70,
    0x00ed_1312,
    0x00ed_131e,
    0x00ed_3d7a,
    0x00ed_5bae,
    0x00ed_5bc0,
    0x00ed_81fd,
    0x00ed_8630,
    0x00ed_c815,
    0x00ee_213b,
    0x00ee_38da,
    0x00ed_db44,
    0x00ed_dc30,
    0x00ed_dc70,
    0x00ed_dcc0,
    0x00ed_036e,
    0x00ed_04d9,
    0x00ed_04de,
    0x00ec_f6de,
    0x00ec_f7b8,
    0x00ec_f80b,
    0x00ec_f8b8,
    0x00ec_f8c4,
    0x00ec_f8cd,
    0x00ec_f90d,
    0x00ec_fa36,
    0x00ec_faa3,
    0x00ec_fc20,
    0x00ec_fe51,
    0x00ed_0153,
    0x00ee_045e,
    0x00ee_051c,
    0x00ed_c010,
    0x00ee_3a3f,
    0x00ee_46af,
    0x00ed_454f,
    0x00ed_1989,
    0x00ed_1927,
    0x00ed_18d7,
    0x00ec_6940,
    0x00ed_4563,
    0x00ed_5981,
    0x00ee_23bc,
    0x00ed_5837,
    0x00ed_588c,
    0x00ed_5554,
    0x00ed_5531,
    0x00ed_5763,
    0x00ed_5736,
    0x00ed_5797,
    0x00ee_0a3a,
    0x00ed_5ae4,
    0x00ed_59e1,
    0x00ed_5955,
    0x00ed_429f,
    0x00ec_9ac0,
    0x00ec_9b00,
    0x00ec_9b5d,
    0x00ec_9d22,
    0x00ec_9144,
    0x00ed_955d,
    0x00ed_94f7,
    0x00ec_75e5,
    0x00ed_8790,
    0x00ed_87a9,
    0x00ed_2795,
    0x00ed_2780,
    0x00ed_281e,
    0x00ed_2869,
    0x00ed_2720,
    0x00ec_a190,
    0x00ec_a1d0,
    0x00ec_a228,
    0x00ec_9610,
    0x00ec_96a8,
    0x00ec_9010,
    0x00ec_9050,
    0x00ec_90a8,
    0x00ed_9b00,
    0x00ed_9b18,
    0x00ed_9b1e,
    0x00ed_7720,
    0x00ed_7738,
    0x00ed_773e,
    0x00ed_5d80,
    0x00ed_5d98,
    0x00ed_5d9e,
    0x00ec_ae30,
    0x00ec_ae6c,
    0x00ec_9760,
    0x00ec_976a,
    0x00ec_9130,
    0x00ed_6281,
    0x00ed_60ae,
    0x00ed_60eb,
    0x00ed_6070,
    0x00ed_62b4,
    0x00ed_bd50,
    0x00ed_bd68,
    0x00ed_bd6e,
    0x00ec_a920,
    0x00ec_a960,
    0x00ec_bc80,
    0x00ec_bcc0,
    0x00ec_a9b8,
    0x00ec_bd18,
    0x00ed_bae0,
    0x00ed_baf8,
    0x00ed_bafe,
    0x00ed_d160,
    0x00ed_d178,
    0x00ed_d17e,
    0x00ed_2648,
    0x00ed_2654,
    0x00ed_2656,
    0x00ed_265b,
    0x00ed_265d,
    0x00ed_2713,
    0x00ed_7d0c,
    0x00ed_9491,
    0x00ed_2662,
    0x00ed_268d,
    0x00ed_268f,
    0x00ed_26b7,
    0x00ed_26f6,
    0x00ed_26f8,
    0x00ed_2709,
    0x00ed_6133,
    0x00ed_613a,
    0x00ed_7cbc,
    0x00ed_7d15,
    0x00ed_7d38,
    0x00ed_9301,
    0x00ed_9400,
    0x00ed_9441,
    0x00ed_944e,
    0x00ec_b6df,
    0x00ec_b863,
    0x00ec_a820,
    0x00ec_accc,
    0x00ec_de0e,
    0x00ed_b0db,
    0x00ec_61c0,
    0x00ed_2c7e,
    0x00ed_2cd5,
    0x00ec_44d0,
    0x00ec_7230,
    0x00ed_17f4,
    0x00ed_176d,
    0x00ec_4835,
    0x00ec_a2e0,
    0x00ec_79a1,
    0x00ec_c250,
    0x00ec_d94e,
    0x00ec_d996,
    0x00ec_da38,
    0x00ec_da67,
    0x00ec_da70,
    0x00ec_dab9,
    0x00ec_dac3,
    0x00ec_db00,
    0x00ed_f2a2,
    0x00ed_f2a8,
    0x00ec_db1a,
    0x00ec_db42,
    0x00ed_f1c1,
    0x00ed_f298,
    0x00ed_dfc1,
    0x00ed_5a9a,
    0x00ed_5aaa,
    0x00ec_acb2,
    0x00ec_b849,
    0x00ec_ba8e,
    0x0071_cfd0,
    0x0071_cff0,
    0x00ec_a903,
    0x00ec_ad86,
    0x00ec_df2d,
    0x00ec_9de6,
    0x00ec_b39e,
    0x00ec_b5c6,
    0x00ec_b6d5,
    0x00ed_cfff,
    0x00ed_d150,
    0x00ed_e142,
    0x00ec_cc1c,
    0x00ed_f496,
    0x00ee_2782,
    0x00ee_2c31,
    0x00ee_2c72,
    0x00ee_2f53,
    0x00ee_3056,
    0x00ed_049c,
    0x00ed_04a8,
    0x00ec_8d33,
    0x00ee_1dac,
    0x00ed_df8a,
    0x00ec_ca6c,
    0x00ec_cbdc,
    0x00ec_bc26,
    0x00ec_baa8,
    0x00ec_f335,
    0x00ed_dfce,
    0x00ed_5255,
    0x00ec_caa5,
    0x00ed_707b,
    0x00ec_91dc,
    0x00ec_6da0,
    0x00ec_40cc,
    0x00ec_60fa,
    0x00ec_f44c,
    0x00ec_78f1,
    0x00ec_7944,
    0x00ec_79b7,
    0x00ec_7a0a,
    0x00ec_7a28,
    0x00ec_e2d2,
    0x00ec_7a8a,
    0x00ec_7aab,
    0x00ec_e2fb,
    0x00ec_bdd0,
    0x00ec_be58,
    0x00ed_f08c,
    0x00ed_f0cc,
    0x00ed_f172,
    0x00ed_f1b7,
    0x00ec_d4c6,
    0x00ec_d627,
    0x00ec_d72d,
    0x00ec_d8dc,
    0x00ec_f05a,
    0x00ed_1709,
    0x00ed_4145,
    0x00ec_cef1,
    0x00ec_c334,
    0x00ed_14b4,
    0x00ed_14ed,
    0x00ed_1500,
    0x004b_5550,
    0x00ec_86e1,
    0x00ec_8762,
    0x00ec_87e1,
    0x00ec_89e9,
    0x00ec_79e2,
    0x00ec_79ff,
    0x00ec_7a45,
    0x00ec_7a62,
    0x00ec_7a7f,
    0x00ec_409b,
    0x00ec_40ab,
    0x00ed_16a2,
    0x00ec_3648,
    0x00ec_3685,
    0x00ec_be60,
    0x00ec_d3c2,
    0x00ec_d5bf,
    0x00ec_d631,
    0x00ec_d735,
    0x00ec_d7a3,
    0x00ec_d7e8,
    0x00ec_f315,
    0x00ec_cf00,
    0x00ee_1a8f,
    0x00ec_d0a1,
    0x00ec_d2e7,
    0x00ec_d3b9,
    0x00ee_16de,
    0x00ee_3114,
    0x00ec_44a1,
    0x00ec_e2f0,
    0x00ee_5a8b,
    0x00ee_58fb,
    0x00ee_59e5,
    0x00ec_e322,
    0x00ec_e545,
    0x00ec_e56e,
    0x00ec_e581,
    0x00ec_e4f0,
    0x00ec_e533,
    0x00ed_d4a5,
    0x00ed_dd7d,
    0x00ee_15e2,
    0x00ee_1700,
    0x00ed_d655,
    0x00ed_d792,
    0x00ed_d6b4,
    0x00ed_e233,
    0x00ed_e629,
    0x00ed_fbe8,
    0x00ee_58db,
    0x00ee_580f,
    0x00ee_58ad,
    0x00ed_fbfa,
    0x00ed_feae,
    0x00ee_0774,
    0x00ed_08f1,
    0x00ec_c4c2,
    0x00ec_c4db,
    0x00ec_e490,
    0x00ec_e4ab,
    0x00ec_e9e5,
    0x00ec_ee9b,
    0x00ed_d4f5,
    0x00ed_db9a,
    0x00ec_c35d,
    0x00ed_d9e7,
    0x00ed_d92c,
    0x00ee_50ef,
    0x00ed_3ab9,
    0x00ed_3ae8,
    0x00ed_3b4c,
    0x00ed_3d83,
    0x00ed_3dff,
    0x00ed_3fe4,
    0x00ed_2af0,
    0x00ee_1df7,
    0x00ee_1f6a,
    0x00ee_02c9,
    0x00ee_04d7,
    0x00ee_06e6,
    0x00ed_d3f0,
    0x00ec_f064,
    0x00ec_f205,
    0x00ed_ed40,
    0x00ed_f0d6,
    0x00ee_1e2b,
    0x00ee_2332,
    0x00ee_5eff,
    0x00ee_4774,
    0x00ec_62c0,
    0x00ec_6040,
    0x00ec_6054,
    0x00ec_7c56,
    0x00ec_623a,
    0x00ec_6c46,
    0x00ec_6cc4,
    0x00ec_6a61,
    0x00ec_6b2d,
    0x00ec_6bb5,
    0x00ec_a38d,
    0x00ec_dd3e,
    0x00ed_4685,
    0x00ed_23e3,
    0x00ed_246b,
    0x00ed_22e9,
    0x00ed_1996,
    0x00ed_1a09,
    0x00ed_1a8b,
    0x00ed_1ae9,
    0x00ed_1b22,
    0x00ed_1b35,
    0x00ed_0e10,
    0x00ed_0eed,
    0x00ee_0a3d,
    0x00ee_0a9f,
    0x00ee_0b43,
    0x00ee_0b67,
    0x00ee_0b9b,
    0x00ee_0bb6,
    0x00ee_0c4e,
    0x00ee_0cc2,
    0x00ee_0e94,
    0x00ee_0f55,
    0x00ee_0fbc,
    0x00ee_0ff8,
    0x00ec_40ec,
    0x00ec_4102,
    0x00ec_4179,
    0x00ec_419d,
    0x00ec_42a5,
    0x00ec_43fb,
    0x00ec_79c4,
    0x00ec_ccc1,
    0x00ec_ccca,
    0x00ec_6589,
    0x00ec_6553,
    0x00ec_d1be,
    0x00ec_d178,
    0x00ed_e20b,
    0x00ec_6019,
    0x00ec_a4a6,
    0x00ec_a43c,
    0x00ed_a11e,
    0x00ed_a0cb,
    0x00ed_a0e1,
    0x00ed_a0f4,
    0x00ed_a0ab,
    0x00ed_a054,
    0x00ed_0dbe,
    0x00ed_c81f,
    0x00ec_d4ce,
    0x00ec_880f,
    0x00ec_8860,
    0x00ec_8914,
    0x00ec_8965,
    0x00ec_888e,
    0x00ec_88e4,
    0x00ec_868b,
    0x00ec_8711,
    0x00ec_8790,
    0x00ec_8993,
    0x00ed_41d4,
    0x00ee_3928,
    0x00ec_c300,
    0x00ec_5eed,
    0x00ed_248e,
    0x00ed_1aa7,
    0x00ee_177b,
    0x00ee_1823,
    0x00ed_b182,
    0x00ee_44e1,
    0x00ee_3a59,
    0x00ee_3f9d,
    0x00ec_716d,
    0x00ec_6f20,
    0x00ec_6e90,
    0x00ec_6e60,
    0x00ec_9d4a,
    0x00ec_7c66,
    0x00ed_d07e,
    0x00ec_b3c5,
    0x00ec_b562,
    0x00ec_b5d0,
    0x00ec_b65a,
    0x00ec_b108,
    0x00ec_b312,
    0x00ec_b3a8,
    0x00ec_9a5e,
    0x00ec_dacc,
    0x00ec_c104,
    0x00ec_c5f8,
    0x00ed_cf0c,
    0x00ed_c94a,
    0x00ec_862c,
    0x00ec_c244,
    0x00ec_997b,
    0x00ec_6130,
    0x00ec_6370,
    0x00ec_7690,
    0x00ec_6bd2,
    0x00ec_8d5f,
    0x00ec_8a19,
    0x00ec_dbb0,
    0x00ec_67aa,
    0x00ec_a7f4,
    0x00ec_a6de,
    0x00ec_68e4,
    0x00ec_7ec0,
    0x00ec_3bad,
    0x00ec_a6bd,
    0x00ec_a6d3,
    0x00ec_a573,
    0x00ec_8e34,
    0x00ed_5d55,
    0x00ec_65a6,
    0x00ec_c6e6,
    0x00ed_db6a,
    0x00ed_db1e,
    0x00ed_7e18,
    0x00ec_df4a,
    0x00ec_67d6,
    0x00ec_680f,
    0x00ec_6695,
    0x00ed_0883,
    0x00ed_76fc,
    0x00ed_762f,
    0x00ed_761c,
    0x00ed_7576,
    0x00ed_5c21,
    0x00ed_5c8d,
    0x00ec_8fb7,
    0x00ec_8feb,
    0x00ed_5ca5,
    0x00ed_5d3e,
    0x00ee_248c,
    0x00ee_23d0,
    0x00ed_7185,
    0x00ec_9162,
    0x00ed_74ad,
    0x00ec_923c,
    0x00ec_e23e,
    0x00ec_e21d,
    0x00ed_5c74,
    0x00ed_fa19,
    0x00ed_7242,
    0x00ee_2beb,
    0x00ee_24d6,
    0x00ee_2c3a,
    0x00ee_2a13,
    0x00ee_281c,
    0x00ee_2c7b,
    0x00ee_2cb4,
    0x00ee_2ced,
    0x00ee_2d32,
    0x00ee_2d26,
    0x00ee_2d2c,
    0x00ee_2d38,
    0x00ee_24c5,
    0x00ee_24a3,
    0x00ee_24b4,
    0x00ed_0c93,
    0x00ee_5f3d,
    0x00ec_9f70,
    0x00ec_a0a0,
    0x00ec_a5d0,
    0x00ec_9f30,
    0x00ec_a060,
    0x00ec_a590,
    0x00ec_9fbf,
    0x00ec_a0ef,
    0x00ec_a61f,
    0x00ec_9fc8,
    0x00ec_a0f8,
    0x00ec_a628,
    0x00ed_2808,
    0x00ed_27ac,
    0x00ed_282b,
    0x00ed_2737,
    0x00ee_1b04,
    0x00ed_9780,
    0x00ed_9930,
    0x00ed_b880,
    0x00ed_9798,
    0x00ed_9948,
    0x00ed_b898,
    0x00ed_979e,
    0x00ed_994e,
    0x00ed_b89e,
    0x00ee_21a9,
    0x00ed_1da7,
    0x00ee_1a70,
    0x00ee_1990,
    0x00ec_aa70,
];

#[test]
fn core_tables() {
    let platform: Vec<_> = platform::funcs().into_iter().map(|row| row.0).collect();
    let crt: Vec<_> = crt::funcs().into_iter().map(|row| row.0).collect();
    let imports: Vec<_> = platform::imports()
        .into_iter()
        .map(|(dll, name, _)| (dll, name))
        .collect();
    println!("platform {platform:08x?}\ncrt {crt:08x?}\nimports {imports:?}");
    assert_eq!(platform, PLATFORM);
    assert_eq!(crt, CRT);
    assert_eq!(
        imports,
        [
            ("KERNEL32.dll", "InterlockedIncrement"),
            ("KERNEL32.dll", "InterlockedDecrement"),
            ("KERNEL32.dll", "InterlockedExchange"),
            ("KERNEL32.dll", "InterlockedExchangeAdd"),
            ("KERNEL32.dll", "InterlockedCompareExchange"),
            ("KERNEL32.dll", "EnterCriticalSection"),
            ("KERNEL32.dll", "LeaveCriticalSection"),
            ("KERNEL32.dll", "InitializeCriticalSection"),
            ("KERNEL32.dll", "DeleteCriticalSection"),
            ("KERNEL32.dll", "InitializeCriticalSectionAndSpinCount"),
            ("KERNEL32.dll", "TryEnterCriticalSection"),
            ("KERNEL32.dll", "GetCurrentThreadId"),
            ("KERNEL32.dll", "Sleep"),
            ("KERNEL32.dll", "GetLastError"),
            ("KERNEL32.dll", "SetLastError"),
            ("KERNEL32.dll", "GetTickCount"),
            ("USER32.dll", "GetActiveWindow"),
            ("USER32.dll", "SwapMouseButton"),
            ("USER32.dll", "GetDoubleClickTime"),
            ("d3d9.dll", "D3DPERF_SetOptions"),
            ("ADVAPI32.dll", "RegOpenKeyExA"),
            ("ADVAPI32.dll", "RegQueryValueExA"),
            ("ADVAPI32.dll", "RegCloseKey"),
            ("KERNEL32.dll", "GetModuleHandleW"),
            ("KERNEL32.dll", "GetModuleHandleA"),
            ("KERNEL32.dll", "GetProcAddress"),
            ("ole32.dll", "CoInitializeEx"),
            ("ole32.dll", "CoUninitialize"),
            ("ole32.dll", "CoTaskMemAlloc"),
            ("ole32.dll", "CoTaskMemFree"),
            ("ole32.dll", "CoFreeUnusedLibraries"),
            ("KERNEL32.dll", "RaiseException"),
            ("WINMM.dll", "timeGetTime"),
            ("KERNEL32.dll", "QueryPerformanceFrequency"),
            ("KERNEL32.dll", "QueryPerformanceCounter"),
            ("KERNEL32.dll", "VirtualAlloc"),
            ("KERNEL32.dll", "VirtualFree"),
            ("KERNEL32.dll", "CreateEventA"),
            ("KERNEL32.dll", "SetEvent"),
            ("KERNEL32.dll", "ResetEvent"),
            ("KERNEL32.dll", "CreateSemaphoreA"),
            ("KERNEL32.dll", "ReleaseSemaphore"),
            ("KERNEL32.dll", "WaitForSingleObject"),
            ("KERNEL32.dll", "CloseHandle"),
            ("KERNEL32.dll", "GetCurrentThread"),
            ("KERNEL32.dll", "CreateThread"),
            ("KERNEL32.dll", "ResumeThread"),
            ("KERNEL32.dll", "lstrcpyA"),
            ("KERNEL32.dll", "lstrcatA"),
            ("KERNEL32.dll", "SuspendThread"),
            ("KERNEL32.dll", "ExitThread"),
            ("KERNEL32.dll", "GetExitCodeThread"),
            ("KERNEL32.dll", "WaitForMultipleObjects"),
            ("KERNEL32.dll", "SetThreadPriority"),
            ("KERNEL32.dll", "SetThreadIdealProcessor"),
            ("KERNEL32.dll", "TlsAlloc"),
            ("KERNEL32.dll", "TlsFree"),
            ("KERNEL32.dll", "TlsGetValue"),
            ("KERNEL32.dll", "TlsSetValue"),
            ("KERNEL32.dll", "GetCurrentProcess"),
            ("KERNEL32.dll", "GetSystemInfo"),
            ("KERNEL32.dll", "GetCurrentDirectoryA"),
            ("KERNEL32.dll", "GetStartupInfoA"),
            ("KERNEL32.dll", "GetStdHandle"),
            ("KERNEL32.dll", "SetHandleCount"),
            ("KERNEL32.dll", "HeapCreate"),
            ("KERNEL32.dll", "HeapAlloc")
        ]
    );
}

#[test]
fn memory_files_fill_only_missing_entries() {
    let slots = [0x00b0_0650, 0x00b0_0590];
    for mask in 0..4 {
        let mut e = Engine::new();
        for (i, slot) in slots.into_iter().enumerate() {
            assert!(!e.is_registered(slot));
            if mask & (1 << i) != 0 {
                e.register(slot, |_, a| a[0].into_ret());
            }
        }
        let file = platform::open_memory_file(&mut e, "part.esm", 8);
        for (i, slot) in slots.into_iter().enumerate() {
            assert!(e.is_registered(slot));
            if mask & (1 << i) != 0 {
                assert_eq!(e.call(slot, &[file]).u32(), file);
            }
        }
    }
}

#[test]
fn mapped_slots_keep_their_address_even_on_a_miss() {
    let mut e = Engine::new();
    let base = 0x00fd_f000;
    e.mem.map(base, 12);
    let imports = [
        ("kernel32.DLL", "GetCurrentThreadId"),
        ("kernel32.DLL", "getcurrentthreadid"),
        ("USER32.dll", "GetCurrentThreadId"),
    ];
    let rows: Vec<_> = imports
        .iter()
        .enumerate()
        .map(|(i, &(dll, name))| engine_core::exe::Import {
            slot: base + 4 * i as u32,
            dll: dll.into(),
            name: name.into(),
        })
        .collect();
    assert_eq!(e.register_imports(&rows), 1);
    for row in rows {
        assert_eq!(e.mem.u32(row.slot), row.slot);
        assert_eq!(e.is_registered(row.slot), row.slot == base);
    }
    assert_eq!(e.call(base, &[]).u32(), 1);
}

fn import(e: &mut Engine, dll: &str, name: &str, words: &[u32]) -> u32 {
    let slot = 0x00ab_f100;
    assert_eq!(
        e.register_imports(&[engine_core::exe::Import {
            slot,
            dll: dll.into(),
            name: name.into(),
        }]),
        1
    );
    e.call(slot, words).u32()
}

#[test]
fn delete_uses_the_singleton_and_calls_the_registered_deallocator() {
    let mut e = Engine::new();
    assert_eq!(e.call(0x0040_1020, &[]).u32(), 0x011f_6238);
    e.register(0x0040_1020, |_, _| {
        panic!("unexpected getter call by address")
    });
    e.register(0x00aa_4060, |e, words| {
        assert_eq!(words, [0x011f_6238, 0x1234]);
        e.kernel.last_error += 1;
        Ret::default()
    });
    e.call(0x0040_1030, &[0x1234]);
    assert_eq!(e.kernel.last_error, 1);
}

#[test]
fn new_calls_the_registered_allocator() {
    let mut e = Engine::new();
    e.register(0x00aa_3e40, |_, words| {
        assert_eq!(words, [0x011f_6238, 13]);
        0x1234u32.into_ret()
    });
    assert_eq!(e.call(0x0040_1000, &[13]).u32(), 0x1234);
}

#[test]
fn manager_blocks_keep_their_size_until_the_free_hook_returns() {
    for check in [false, true] {
        let mut e = Engine::new();
        if check {
            e.mem.enable_block_check(false, true);
        }
        e.free_hook = Some(|e, block| {
            assert_ne!(block, 0);
            assert_eq!(e.kernel.last_error, 0);
            e.kernel.last_error = e.mem.asked_size(block).unwrap();
        });
        for (size, asked) in [(0, 1), (13, 13)] {
            e.kernel.last_error = 0;
            let block = e.call(0x00aa_3e40, &[0x011f_6238, size]).u32();
            assert_ne!(block, 0);
            assert_eq!(block % 8, 0);
            assert_eq!(e.mem.asked_size(block), Some(asked));
            // The guard starts at the requested length, even when _msize rounds 0 up to 1.
            if check && size == 0 {
                assert_eq!(e.mem.u8(block), 0xfd);
            } else {
                assert_eq!(e.mem.bytes(block, asked), vec![0; asked as usize]);
            }
            assert_eq!(e.call(0x00ec_d31f, &[block]).u32(), asked);
            if check {
                let mut paths = Vec::new();
                e.mem.for_each_census_block(|b| {
                    if b.addr == block {
                        paths.push(b.path.to_vec());
                    }
                });
                assert_eq!(paths, [vec![0x00aa_3e40]]);
            }
            e.call(0x00aa_4060, &[0x011f_6238, 0]);
            assert_eq!(e.kernel.last_error, 0);
            e.call(0x00aa_4060, &[0x011f_6238, block]);
            assert_eq!(e.kernel.last_error, asked);
            assert_eq!(e.mem.asked_size(block), None);
        }
    }
}

#[test]
fn only_the_windows_heap_keeps_the_asked_size() {
    let mut e = Engine::new();
    let heap = import(&mut e, "KERNEL32.dll", "HeapCreate", &[1, 4096, 0]);
    assert!(matches!(
        e.kernel.object(heap),
        Some(platform::KernelObject::Heap)
    ));
    let block = import(&mut e, "KERNEL32.dll", "HeapAlloc", &[heap, 8, 0]);
    assert_eq!(e.mem.asked_size(block), Some(1));
    let task = import(&mut e, "ole32.dll", "CoTaskMemAlloc", &[0]);
    assert_ne!(task, 0);
    e.mem.set_u8(task, 42);
    assert_eq!(e.mem.u8(task), 42);
    assert_eq!(e.mem.asked_size(task), None);
    assert!(e.mem.block_size(task).is_some());
    import(&mut e, "ole32.dll", "CoTaskMemFree", &[task]);
    assert_eq!(e.mem.block_size(task), None);
}

#[test]
#[should_panic(expected = "HeapCreate(")]
fn unsupported_heap_option_stops() {
    import(&mut Engine::new(), "KERNEL32.dll", "HeapCreate", &[2, 0, 0]);
}

#[test]
#[should_panic(expected = "HeapCreate(")]
fn fixed_heap_stops() {
    import(&mut Engine::new(), "KERNEL32.dll", "HeapCreate", &[0, 0, 1]);
}

#[test]
#[should_panic(expected = "HeapAlloc(")]
fn a_non_heap_handle_stops() {
    let mut e = Engine::new();
    let window = e.kernel.insert(platform::KernelObject::Window);
    import(&mut e, "KERNEL32.dll", "HeapAlloc", &[window, 0, 1]);
}

#[test]
#[should_panic(expected = "HeapAlloc(")]
fn unsupported_heap_flags_stop() {
    let mut e = Engine::new();
    let heap = import(&mut e, "KERNEL32.dll", "HeapCreate", &[0, 0, 0]);
    import(&mut e, "KERNEL32.dll", "HeapAlloc", &[heap, 1, 1]);
}

fn kernel(e: &mut Engine, name: &str, words: &[u32]) -> u32 {
    import(e, "KERNEL32.dll", name, words)
}

#[test]
fn reservations_round_outwards_and_reject_partial_decommits_outside_them() {
    let mut e = Engine::new();
    e.kernel.reserve_gap = Some(platform::ReserveGap::Off);
    for (at, size) in [(0, 0), (1, 0x1000), (0, u32::MAX)] {
        assert_eq!(kernel(&mut e, "VirtualAlloc", &[at, size, 0x2000, 4]), 0);
        assert!(e.kernel.regions.is_empty());
    }
    let base = kernel(&mut e, "VirtualAlloc", &[0x0200_1234, 0x1000, 0x3000, 4]);
    assert_eq!(base, 0x0200_0000);
    let r = &e.kernel.regions[&base];
    assert_eq!(
        (r.size(), r.committed_bytes(), r.block(), r.in_gap()),
        (0x3000, 0x3000, 0, false)
    );
    e.mem.write(base, &[0x5a; 0x3000]);
    for (at, size) in [(base + 0x2fff, 2), (base + 0x1000, 0)] {
        assert_eq!(kernel(&mut e, "VirtualFree", &[at, size, 0x4000]), 0);
        assert_eq!(e.kernel.regions[&base].committed_bytes(), 0x3000);
        assert_eq!(e.mem.bytes(base, 0x3000), [0x5a; 0x3000]);
    }
}

#[test]
#[should_panic(expected = "only MEM_RESERVE and MEM_COMMIT")]
fn no_allocation_type_stops() {
    kernel(&mut Engine::new(), "VirtualAlloc", &[0, 4096, 0, 4]);
}

#[test]
#[should_panic(expected = "only MEM_RESERVE and MEM_COMMIT")]
fn read_only_reservation_stops() {
    kernel(&mut Engine::new(), "VirtualAlloc", &[0, 4096, 0x2000, 2]);
}

#[test]
#[should_panic(expected = "only MEM_DECOMMIT and MEM_RELEASE")]
fn commit_in_virtual_free_stops() {
    kernel(&mut Engine::new(), "VirtualFree", &[0, 4096, 0x1000]);
}

#[test]
fn system_info_overwrites_the_processor_fields() {
    let mut e = Engine::new();
    let p = e.mem.alloc(36);
    e.mem.write(p, &[0xff; 36]);
    kernel(&mut e, "GetSystemInfo", &[p]);
    assert_eq!(e.mem.u32(p), 0);
    let n = e.mem.u32(p + 20);
    assert!((1..=32).contains(&n));
    assert_eq!(e.mem.u32(p + 16), u32::MAX >> (32 - n));
    assert_eq!(e.mem.u16(p + 32), 6);
    assert_eq!(e.mem.u16(p + 34), 0);
}

#[test]
fn gap_setting_is_read_once() {
    if let Ok(mode) = std::env::var("MCI_TEST_GAP_CHILD") {
        let mut e = Engine::new();
        assert_eq!(e.kernel.reserve_gap, None);
        for _ in 0..2 {
            let base = kernel(&mut e, "VirtualAlloc", &[0, 4096, 0x2000, 4]);
            let region = &e.kernel.regions[&base];
            assert_eq!(region.in_gap(), mode != "off");
            assert_eq!(region.block() != 0, mode != "on");
        }
        assert_eq!(e.kernel.regions.len(), 2);
        return;
    }
    for (value, mode) in [
        (None, "on"),
        (Some(" off "), "off"),
        (Some("held"), "held"),
        (Some("unknown"), "on"),
    ] {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "gap_setting_is_read_once", "--nocapture"])
            .env("MCI_TEST_GAP_CHILD", mode)
            .env_remove("NV_RESERVE_GAP");
        if let Some(value) = value {
            child.env("NV_RESERVE_GAP", value);
        }
        let output = child.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("1 passed"), "{text}");
        assert_eq!(
            text.matches("NV_RESERVE_GAP=").count(),
            usize::from(mode != "on")
        );
        if mode != "on" {
            assert!(text.contains(&format!("NV_RESERVE_GAP={mode}:")));
        }
    }
}

#[test]
fn the_plugin_mappings_leave_too_little_space_for_a_scrap_buffer() {
    let mut e = Engine::new();
    e.kernel.reserve_gap = Some(platform::ReserveGap::On);
    let ranges = [0x0140_0000..0x07b2_0000, 0x0800_0000..0x1000_0000];
    for range in &ranges {
        e.mem.map(range.start, range.end - range.start);
        for p in range.clone().step_by(4096) {
            e.mem.set_u32(p, p);
        }
    }
    let base = kernel(&mut e, "VirtualAlloc", &[0, 0x80_0000, 0x2000, 4]);
    let region = &e.kernel.regions[&base];
    assert_ne!(region.block(), 0);
    assert!(!region.in_gap());
    for range in ranges {
        for p in range.step_by(4096) {
            assert_eq!(e.mem.u32(p), p);
        }
    }
}

#[test]
fn suspend_and_resume_keep_both_counts_until_the_worker_can_exit() {
    let mut e = Engine::new();
    let out = e.mem.alloc(4);
    e.register(0x00ab_0200, |e, a| {
        let id = kernel(e, "GetCurrentThreadId", &[]);
        e.mem.set_u32(a[0], id);
        kernel(e, "ExitThread", &[27]);
        unreachable!("ExitThread returned")
    });
    let t = kernel(&mut e, "CreateThread", &[0, 0, 0x00ab_0200, out, 0, 0]);
    for (name, old, new) in [
        ("SuspendThread", 0, 1),
        ("SuspendThread", 1, 2),
        ("ResumeThread", 2, 1),
        ("ResumeThread", 1, 0),
        ("ResumeThread", 0, 0),
    ] {
        assert_eq!(kernel(&mut e, name, &[t]), old);
        assert!(
            matches!(e.kernel.object(t),Some(platform::KernelObject::Thread{suspend_count,..}) if *suspend_count==new)
        );
        assert_eq!(
            engine_core::thread_host::by_handle(&mut e, t)
                .unwrap()
                .suspend_count,
            new
        );
        if new != 0 {
            kernel(&mut e, "Sleep", &[0]);
            assert_eq!(e.mem.u32(out), 0);
        }
    }
    assert_eq!(kernel(&mut e, "WaitForSingleObject", &[t, u32::MAX]), 0);
    assert_eq!(e.mem.u32(out), 2);
    assert_eq!(kernel(&mut e, "GetExitCodeThread", &[t, out]), 1);
    assert_eq!(e.mem.u32(out), 27);
    assert_eq!(kernel(&mut e, "GetExitCodeThread", &[0xffff_fffe, out]), 1);
    assert_eq!(e.mem.u32(out), 0x103);
    e.mem.set_u32(out, 0xfeed);
    assert_eq!(kernel(&mut e, "GetExitCodeThread", &[0x99, out]), 0);
    assert_eq!(e.mem.u32(out), 0xfeed);
    assert_eq!(e.kernel.last_error, 6);
}

#[test]
#[should_panic(expected = "is not a thread")]
fn a_window_cannot_supply_a_thread_control_word() {
    let mut e = Engine::new();
    let window = e.kernel.insert(platform::KernelObject::Window);
    platform::run_as_thread(&mut e, window, |_| ());
}

#[test]
fn replacements_win_at_the_three_wait_slots() {
    let mut e = Engine::new();
    let rows = [
        (0x00fd_f1c8, "WaitForSingleObject", &[0, 0][..]),
        (0x00fd_f108, "WaitForMultipleObjects", &[0, 0, 0, 0][..]),
        (0x00fd_f05c, "EnterCriticalSection", &[0x1234][..]),
    ];
    for (slot, name, words) in rows {
        assert_eq!(
            e.register_imports(&[engine_core::exe::Import {
                slot,
                dll: "KERNEL32.dll".into(),
                name: name.into()
            }]),
            1
        );
        e.call(slot, words);
        e.register(slot, |_, args| (0x1234_0000 + args.len() as u32).into_ret());
        assert_eq!(e.call(slot, words).u32(), 0x1234_0000 + words.len() as u32);
    }
}

fn interlocked_stores(census: bool) {
    let mut e = Engine::new();
    let p = e.mem.alloc(4);
    if census {
        e.mem.enable_race_census(String::new());
    }
    e.mem.set_i32(p, i32::MAX);
    if let Some(r) = e.mem.race_census() {
        r.set_thread(2);
    }
    for (name, args, answer, stored) in [
        ("InterlockedIncrement", &[p][..], i32::MIN, i32::MIN),
        ("InterlockedDecrement", &[p][..], i32::MAX, i32::MAX),
        ("InterlockedExchange", &[p, 7][..], i32::MAX, 7),
        ("InterlockedExchangeAdd", &[p, (-2i32) as u32][..], 7, 5),
        ("InterlockedCompareExchange", &[p, 9, 4][..], 5, 5),
        ("InterlockedCompareExchange", &[p, 9, 5][..], 5, 9),
    ] {
        assert_eq!(kernel(&mut e, name, args) as i32, answer);
        assert_eq!(e.mem.i32(p), stored);
    }
    if let Some(r) = e.mem.race_census() {
        assert!(r.report().starts_with("race census: 0 words"));
        e.mem.set_i32(p, 10);
        assert!(r.report().starts_with("race census: 1 words"));
    }
}

#[test]
fn interlocked_slots_wrap_and_return_the_expected_word() {
    interlocked_stores(false);
}

#[test]
fn the_race_census_excludes_interlocked_stores() {
    interlocked_stores(true);
}

#[test]
fn resetting_a_recursive_section_forgets_its_mutex() {
    let mut e = Engine::new();
    let p = e.mem.alloc(24);
    for _ in 0..2 {
        kernel(&mut e, "EnterCriticalSection", &[p]);
    }
    let h = e.kernel.critical_sections[&p];
    assert!(matches!(
        e.kernel.object(h),
        Some(platform::KernelObject::Mutex { count: 2, .. })
    ));
    assert_eq!(
        kernel(&mut e, "InitializeCriticalSectionAndSpinCount", &[p, 17]),
        1
    );
    assert!(e.kernel.object(h).is_none());
    assert_eq!(kernel(&mut e, "TryEnterCriticalSection", &[p]), 1);
    let h = e.kernel.critical_sections[&p];
    kernel(&mut e, "LeaveCriticalSection", &[p]);
    assert!(matches!(
        e.kernel.object(h),
        Some(platform::KernelObject::Mutex { count: 0, .. })
    ));
    kernel(&mut e, "InitializeCriticalSection", &[p]);
    assert!(e.kernel.object(h).is_none());
    kernel(&mut e, "EnterCriticalSection", &[p]);
    kernel(&mut e, "DeleteCriticalSection", &[p]);
    kernel(&mut e, "LeaveCriticalSection", &[p]);
    assert!(!e.kernel.critical_sections.contains_key(&p));
}

#[test]
fn trying_an_owned_section_does_not_yield() {
    let mut e = Engine::new();
    let p = e.mem.alloc(24);
    kernel(&mut e, "EnterCriticalSection", &[p]);
    e.register(0x00ab_0200, |e, a| {
        let turns = e.kernel.threads.list[1].turns;
        let result = kernel(e, "TryEnterCriticalSection", a);
        assert_eq!(e.kernel.threads.list[1].turns, turns);
        result.into_ret()
    });
    let t = kernel(&mut e, "CreateThread", &[0, 0, 0x00ab_0200, p, 0, 0]);
    assert_eq!(kernel(&mut e, "WaitForSingleObject", &[t, u32::MAX]), 0);
    let out = e.mem.alloc(4);
    assert_eq!(kernel(&mut e, "GetExitCodeThread", &[t, out]), 1);
    assert_eq!(e.mem.u32(out), 0);
    kernel(&mut e, "LeaveCriticalSection", &[p]);
}

#[test]
#[should_panic(expected = "CreateSemaphoreA: named object")]
fn a_named_semaphore_stops_before_checking_counts() {
    kernel(&mut Engine::new(), "CreateSemaphoreA", &[0, 2, 1, 1]);
}

#[test]
fn probing_ready_objects_preserves_one_poll() {
    let mut e = Engine::new();
    let sem = kernel(&mut e, "CreateSemaphoreA", &[0, 1, 1, 0]);
    let event = kernel(&mut e, "CreateEventA", &[0, 0, 1, 0]);
    let out = e.mem.alloc(4);
    e.mem.set_u32(out, 0xfeed);
    assert_eq!(kernel(&mut e, "ReleaseSemaphore", &[sem, 1, out]), 0);
    assert_eq!(e.mem.u32(out), 0xfeed);
    for h in [sem, event] {
        platform::wait_without_taking(&mut e, h);
        assert_eq!(kernel(&mut e, "WaitForSingleObject", &[h, 0]), 0);
        assert_eq!(kernel(&mut e, "WaitForSingleObject", &[h, 0]), 0x102);
    }
    assert_eq!(
        kernel(&mut e, "WaitForSingleObject", &[0xffff_fffe, 0]),
        0x102
    );
}

#[test]
fn multiple_wait_validates_counts_and_takes_only_ready_sets() {
    let mut e = Engine::new();
    let wait = "WaitForMultipleObjects";
    for count in [0, 65] {
        assert_eq!(kernel(&mut e, wait, &[count, 0, 0, 0]), u32::MAX);
    }
    let p = e.mem.alloc(256);
    for i in 0..64 {
        let h = kernel(&mut e, "CreateEventA", &[0, 0, 1, 0]);
        e.mem.set_u32(p + 4 * i, h);
    }
    assert_eq!(kernel(&mut e, wait, &[64, p, 1, 0]), 0);
    let first = e.mem.u32(p);
    let second = e.mem.u32(p + 4);
    assert_eq!(kernel(&mut e, "SetEvent", &[first]), 1);
    assert_eq!(kernel(&mut e, wait, &[2, p, 1, 0]), 0x102);
    assert_eq!(kernel(&mut e, "SetEvent", &[second]), 1);
    assert_eq!(kernel(&mut e, wait, &[2, p, 0, 0]), 0);
    assert_eq!(kernel(&mut e, wait, &[2, p, 0, 0]), 1);
    assert_eq!(kernel(&mut e, "CloseHandle", &[second]), 1);
    assert_eq!(kernel(&mut e, wait, &[2, p, 0, 0]), u32::MAX);
}

#[test]
#[should_panic(expected = "WaitForMultipleObjects(2, all true, INFINITE) would block forever")]
fn impossible_infinite_wait_all_stops() {
    let mut e = Engine::new();
    let p = e.mem.alloc(8);
    for i in 0..2 {
        let h = kernel(&mut e, "CreateEventA", &[0, 0, i, 0]);
        e.mem.set_u32(p + 4 * i, h);
    }
    kernel(&mut e, "WaitForMultipleObjects", &[2, p, 1, u32::MAX]);
}

#[test]
#[should_panic(expected = "waiting on heap")]
fn heap_wait_stops() {
    let mut e = Engine::new();
    let h = e.kernel.insert(platform::KernelObject::Heap);
    kernel(&mut e, "WaitForSingleObject", &[h, 0]);
}

#[test]
#[should_panic(expected = "waiting on file search")]
fn search_wait_stops() {
    let mut e = Engine::new();
    let h = e
        .kernel
        .insert(platform::KernelObject::FindFile(platform::Opaque::new(
            1u32,
        )));
    kernel(&mut e, "WaitForSingleObject", &[h, 0]);
}

// The layer is process-wide. Only the child running this one test installs it.
#[test]
fn closing_a_file_notifies_the_layer_once_after_removal() {
    if std::env::var_os("MCI_FILE_CLOSE_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "closing_a_file_notifies_the_layer_once_after_removal",
            ])
            .env("MCI_FILE_CLOSE_CHILD", "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        return;
    }
    use engine_core::d3dx_direct::{D3dxFns, Fn2, Fn3};
    const TWO: (AbiFn, Fn2) = (|_, _| unreachable!(), |_, _, _| unreachable!());
    const THREE: (AbiFn, Fn3) = (|_, _| unreachable!(), |_, _, _, _| unreachable!());
    platform::install_layer(&platform::Layer {
        imports: Vec::new,
        new_state: || Box::new(()),
        new_device_state: || Box::new(()),
        file_closed: |e, file| {
            assert_eq!(file.get::<u32>(), Some(&42));
            assert!(e.kernel.object(4).is_none());
            e.kernel.last_error += 1;
        },
        proc_address: |_, _, _| None,
        device_calls: &[],
        d3dx: &D3dxFns {
            matrix_multiply_transpose: THREE,
            vec3_transform_coord: THREE,
            plane_transform: THREE,
            vec3_normalize: TWO,
            vec3_transform_normal: THREE,
            matrix_multiply: THREE,
            matrix_inverse: THREE,
            matrix_transpose: TWO,
            plane_normalize: TWO,
        },
    });
    let mut e = Engine::new();
    let h = e
        .kernel
        .insert(platform::KernelObject::File(platform::Opaque::new(42u32)));
    assert_eq!(h, 4);
    assert!(!platform::signalled(&e, h));
    assert_eq!(kernel(&mut e, "WaitForSingleObject", &[h, 0]), 0);
    assert_eq!(kernel(&mut e, "CloseHandle", &[h]), 1);
    assert_eq!(kernel(&mut e, "CloseHandle", &[h]), 0);
    assert_eq!(e.kernel.last_error, 1);
}
