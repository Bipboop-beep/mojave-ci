//! Dynamic registrations, animation startup, global arrays and critical sections.

use super::{runtime, FAMILY};
use crate::anim_keys::{self, run_00a2bde0};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

fn start_animation(e: &mut Engine, global: u32) {
    typed_call!(
        anim_keys::FAMILY,
        0x00a2_e180,
        run_00a2bde0::animation_start_up(e, global)
    );
}

fn register_byte(e: &mut Engine, destination: u32, kind: u32, callback: u32) {
    let value = u8::from(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3a70,
        crate::magic::effect_processing::get_shift(
            e,
            crate::word_as(kind),
            crate::word_as(callback)
        )
    ));
    e.mem.set_u8(destination, value);
}

pub(super) fn register_exit(e: &mut Engine, function: u32) {
    typed_call!(FAMILY, 0x00ec_658f, runtime::atexit(e, Ptr::new(function)));
}

fn construct_array(
    e: &mut Engine,
    base: u32,
    stride: u32,
    count: u32,
    construct: u32,
    destroy: u32,
    exit: u32,
) {
    const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![base, stride, count, construct, destroy],
    );
    register_exit(e, exit);
}

fn initialize_lock(e: &mut Engine, section: u32, exit: u32) {
    const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
    e.call(INITIALIZE_CRITICAL_SECTION, &args![section]);
    register_exit(e, exit);
}

// Typed from 00f35420
pub fn start_animation_unit_1(e: &mut Engine) {
    start_animation(e, 0x011c_32f0);
}

// Typed from 00f359e0
pub fn start_animation_unit_2(e: &mut Engine) {
    start_animation(e, 0x011c_33b0);
}

// Typed from 00f35fd0
pub fn start_animation_unit_3(e: &mut Engine) {
    start_animation(e, 0x011c_34ec);
}

// Typed from 00f364f0
pub fn start_animation_unit_4(e: &mut Engine) {
    start_animation(e, 0x011c_37cc);
}

// Typed from 00f36fc0
pub fn start_animation_unit_5(e: &mut Engine) {
    start_animation(e, 0x011c_3880);
}

// Typed from 00f373c0
pub fn start_animation_unit_6(e: &mut Engine) {
    start_animation(e, 0x011c_3970);
}

// Typed from 00f37690
pub fn start_animation_unit_7(e: &mut Engine) {
    start_animation(e, 0x011c_3aa8);
}

// Typed from 00f37ec0
pub fn start_animation_unit_8(e: &mut Engine) {
    start_animation(e, 0x011c_3bd8);
}

// Typed from 00f38220
pub fn start_animation_unit_9(e: &mut Engine) {
    start_animation(e, 0x011c_3e34);
}

// Typed from 00f38e00
pub fn start_animation_unit_10(e: &mut Engine) {
    start_animation(e, 0x011c_403c);
}

// Typed from 00f39530
pub fn start_animation_unit_11(e: &mut Engine) {
    start_animation(e, 0x011c_4168);
}

// Typed from 00f398b0
pub fn start_animation_unit_12(e: &mut Engine) {
    start_animation(e, 0x011c_4c04);
}

// Typed from 00f39c10
pub fn start_animation_unit_13(e: &mut Engine) {
    start_animation(e, 0x011c_4ca4);
}

// Typed from 00f39ee0
pub fn start_animation_unit_14(e: &mut Engine) {
    start_animation(e, 0x011c_4d24);
}

// Typed from 00f3a280
pub fn start_animation_unit_15(e: &mut Engine) {
    start_animation(e, 0x011c_5194);
}

// Typed from 00f3b7a0
pub fn start_animation_unit_16(e: &mut Engine) {
    start_animation(e, 0x011c_52c1);
}

// Typed from 00f3bc40
pub fn start_animation_unit_17(e: &mut Engine) {
    start_animation(e, 0x011c_5400);
}

// Typed from 00f3bea0
pub fn start_animation_unit_18(e: &mut Engine) {
    start_animation(e, 0x011c_5478);
}

// Typed from 00f3cba0
pub fn start_animation_unit_19(e: &mut Engine) {
    start_animation(e, 0x011c_567c);
}

// Typed from 00f3d020
pub fn start_animation_unit_20(e: &mut Engine) {
    start_animation(e, 0x011c_5790);
}

// Typed from 00f3d560
pub fn start_animation_unit_21(e: &mut Engine) {
    start_animation(e, 0x011c_5910);
}

// Typed from 00f3db50
pub fn start_animation_unit_22(e: &mut Engine) {
    start_animation(e, 0x011c_5c1c);
}

// Typed from 00f3e8e0
pub fn start_animation_unit_23(e: &mut Engine) {
    start_animation(e, 0x011c_5cb5);
}

// Typed from 00f3e9b0
pub fn construct_array_1(e: &mut Engine) {
    construct_array(
        e,
        0x011c_5d10,
        0x18,
        0x14,
        0x0048_8f50,
        0x0048_9070,
        0x00fc_9090,
    );
}

// Typed from 00f3edc0
pub fn start_animation_unit_24(e: &mut Engine) {
    start_animation(e, 0x011c_6308);
}

// Typed from 00f3f180
pub fn start_animation_unit_25(e: &mut Engine) {
    start_animation(e, 0x011c_6414);
}

// Typed from 00f3f410
pub fn start_animation_unit_26(e: &mut Engine) {
    start_animation(e, 0x011c_64c0);
}

// Typed from 00f3f8d0
pub fn start_animation_unit_27(e: &mut Engine) {
    start_animation(e, 0x011c_6f78);
}

// Typed from 00f3fc30
pub fn start_animation_unit_28(e: &mut Engine) {
    start_animation(e, 0x011c_70f9);
}

// Typed from 00f416c0
pub fn construct_array_2(e: &mut Engine) {
    construct_array(
        e,
        0x011c_7804,
        0x4,
        0x3,
        0x0066_94e0,
        0x0045_cec0,
        0x00fc_9a10,
    );
}

// Typed from 00f41820
pub fn construct_array_3(e: &mut Engine) {
    construct_array(
        e,
        0x011c_7860,
        0x4,
        0x3,
        0x0066_94e0,
        0x0045_cec0,
        0x00fc_9a60,
    );
}

// Typed from 00f42230
pub fn start_animation_unit_29(e: &mut Engine) {
    start_animation(e, 0x011c_7b79);
}

// Typed from 00f42e10
pub fn start_animation_unit_30(e: &mut Engine) {
    start_animation(e, 0x011c_7da8);
}

// Typed from 00f43190
pub fn start_animation_unit_31(e: &mut Engine) {
    start_animation(e, 0x011c_7e44);
}

// Typed from 00f43470
pub fn start_animation_unit_32(e: &mut Engine) {
    start_animation(e, 0x011c_7ed0);
}

// Typed from 00f44170
pub fn start_animation_unit_33(e: &mut Engine) {
    start_animation(e, 0x011c_80f4);
}

// Typed from 00f44530
pub fn start_animation_unit_34(e: &mut Engine) {
    start_animation(e, 0x011c_819c);
}

// Typed from 00f44790
pub fn start_animation_unit_35(e: &mut Engine) {
    start_animation(e, 0x011c_8214);
}

// Typed from 00f44a30
pub fn start_animation_unit_36(e: &mut Engine) {
    start_animation(e, 0x011c_82a8);
}

// Typed from 00f44d10
pub fn start_animation_unit_37(e: &mut Engine) {
    start_animation(e, 0x011c_838c);
}

// Typed from 00f451e0
pub fn start_animation_unit_38(e: &mut Engine) {
    start_animation(e, 0x011c_8438);
}

// Typed from 00f45770
pub fn start_animation_unit_39(e: &mut Engine) {
    start_animation(e, 0x011c_851c);
}

// Typed from 00f459d0
pub fn start_animation_unit_40(e: &mut Engine) {
    start_animation(e, 0x011c_85ac);
}

// Typed from 00f45c90
pub fn start_animation_unit_41(e: &mut Engine) {
    start_animation(e, 0x011c_8ccc);
}

// Typed from 00f47e00
pub fn start_animation_unit_42(e: &mut Engine) {
    start_animation(e, 0x011c_8e4c);
}

// Typed from 00f48090
pub fn start_animation_unit_43(e: &mut Engine) {
    start_animation(e, 0x011c_8ec8);
}

// Typed from 00f48450
pub fn start_animation_unit_44(e: &mut Engine) {
    start_animation(e, 0x011c_8f80);
}

// Typed from 00f486b0
pub fn start_animation_unit_45(e: &mut Engine) {
    start_animation(e, 0x011c_8fa2);
}

// Typed from 00f48b60
pub fn start_animation_unit_46(e: &mut Engine) {
    start_animation(e, 0x011c_910c);
}

// Typed from 00f48dc0
pub fn start_animation_unit_47(e: &mut Engine) {
    start_animation(e, 0x011c_9190);
}

// Typed from 00f492f0
pub fn start_animation_unit_48(e: &mut Engine) {
    start_animation(e, 0x011c_92a8);
}

// Typed from 00f495c0
pub fn start_animation_unit_49(e: &mut Engine) {
    start_animation(e, 0x011c_9330);
}

// Typed from 00f49820
pub fn start_animation_unit_50(e: &mut Engine) {
    start_animation(e, 0x011c_9355);
}

// Typed from 00f49f10
pub fn start_animation_unit_51(e: &mut Engine) {
    start_animation(e, 0x011c_94f0);
}

// Typed from 00f4a200
pub fn start_animation_unit_52(e: &mut Engine) {
    start_animation(e, 0x011c_958c);
}

// Typed from 00f4a7f0
pub fn start_animation_unit_53(e: &mut Engine) {
    start_animation(e, 0x011c_9684);
}

// Typed from 00f4ad00
pub fn start_animation_unit_54(e: &mut Engine) {
    start_animation(e, 0x011c_9e9c);
}

// Typed from 00f4af80
pub fn start_animation_unit_55(e: &mut Engine) {
    start_animation(e, 0x011c_a010);
}

// Typed from 00f4b6c0
pub fn start_animation_unit_56(e: &mut Engine) {
    start_animation(e, 0x011c_a091);
}

// Typed from 00f4bb40
pub fn start_animation_unit_57(e: &mut Engine) {
    start_animation(e, 0x011c_a3e0);
}

// Typed from 00f4c1b0
pub fn start_animation_unit_58(e: &mut Engine) {
    start_animation(e, 0x011c_a504);
}

// Typed from 00f4c600
pub fn start_animation_unit_59(e: &mut Engine) {
    start_animation(e, 0x011c_a5a8);
}

// Typed from 00f4cb90
pub fn start_animation_unit_60(e: &mut Engine) {
    start_animation(e, 0x011c_a6c4);
}

// Typed from 00f4d030
pub fn start_animation_unit_61(e: &mut Engine) {
    start_animation(e, 0x011c_a7f4);
}

// Typed from 00f4d990
pub fn start_animation_unit_62(e: &mut Engine) {
    start_animation(e, 0x011c_a958);
}

// Typed from 00f4dbf0
pub fn start_animation_unit_63(e: &mut Engine) {
    start_animation(e, 0x011c_a9d0);
}

// Typed from 00f4de50
pub fn start_animation_unit_64(e: &mut Engine) {
    start_animation(e, 0x011c_aa5c);
}

// Typed from 00f4e310
pub fn start_animation_unit_65(e: &mut Engine) {
    start_animation(e, 0x011c_ab25);
}

// Typed from 00f4e790
pub fn start_animation_unit_66(e: &mut Engine) {
    start_animation(e, 0x011c_ac48);
}

// Typed from 00f4e9f0
pub fn start_animation_unit_67(e: &mut Engine) {
    start_animation(e, 0x011c_acf0);
}

// Typed from 00f4ed20
pub fn start_animation_unit_68(e: &mut Engine) {
    start_animation(e, 0x011c_ada4);
}

// Typed from 00f4ef80
pub fn start_animation_unit_69(e: &mut Engine) {
    start_animation(e, 0x011c_ae2c);
}

// Typed from 00f4f240
pub fn start_animation_unit_70(e: &mut Engine) {
    start_animation(e, 0x011c_aeb0);
}

// Typed from 00f4f5a0
pub fn start_animation_unit_71(e: &mut Engine) {
    start_animation(e, 0x011c_af37);
}

// Typed from 00f4fa50
pub fn start_animation_unit_72(e: &mut Engine) {
    start_animation(e, 0x011c_b06c);
}

// Typed from 00f50830
pub fn start_animation_unit_73(e: &mut Engine) {
    start_animation(e, 0x011c_b0e4);
}

// Typed from 00f50b70
pub fn start_animation_unit_74(e: &mut Engine) {
    start_animation(e, 0x011c_b178);
}

// Typed from 00f50dd0
pub fn start_animation_unit_75(e: &mut Engine) {
    start_animation(e, 0x011c_b1f0);
}

// Typed from 00f51030
pub fn start_animation_unit_76(e: &mut Engine) {
    start_animation(e, 0x011c_b268);
}

// Typed from 00f51450
pub fn start_animation_unit_77(e: &mut Engine) {
    start_animation(e, 0x011c_b318);
}

// Typed from 00f516b0
pub fn start_animation_unit_78(e: &mut Engine) {
    start_animation(e, 0x011c_b390);
}

// Typed from 00f51950
pub fn start_animation_unit_79(e: &mut Engine) {
    start_animation(e, 0x011c_b514);
}

// Typed from 00f519f0
pub fn construct_array_4(e: &mut Engine) {
    construct_array(
        e,
        0x011c_b3e0,
        0x8,
        0xe,
        0x0096_a2d0,
        0x0046_ffb0,
        0x00fc_b260,
    );
}

// Typed from 00f51a20
pub fn construct_array_5(e: &mut Engine) {
    construct_array(
        e,
        0x011c_b450,
        0x8,
        0xe,
        0x0096_a2d0,
        0x0046_ffb0,
        0x00fc_b280,
    );
}

// Typed from 00f51da0
pub fn start_animation_unit_80(e: &mut Engine) {
    start_animation(e, 0x011c_b5e0);
}

// Typed from 00f521e0
pub fn start_animation_unit_81(e: &mut Engine) {
    start_animation(e, 0x011c_b684);
}

// Typed from 00f52440
pub fn start_animation_unit_82(e: &mut Engine) {
    start_animation(e, 0x011c_b6a9);
}

// Typed from 00f526a0
pub fn start_animation_unit_83(e: &mut Engine) {
    start_animation(e, 0x011c_b79c);
}

// Typed from 00f529e0
pub fn start_animation_unit_84(e: &mut Engine) {
    start_animation(e, 0x011c_b850);
}

// Typed from 00f52c70
pub fn start_animation_unit_85(e: &mut Engine) {
    start_animation(e, 0x011c_b8d4);
}

// Typed from 00f52ef0
pub fn start_animation_unit_86(e: &mut Engine) {
    start_animation(e, 0x011c_b950);
}

// Typed from 00f53160
pub fn start_animation_unit_87(e: &mut Engine) {
    start_animation(e, 0x011c_b9e5);
}

// Typed from 00f53420
pub fn start_animation_unit_88(e: &mut Engine) {
    start_animation(e, 0x011c_bd14);
}

// Typed from 00f54340
pub fn start_animation_unit_89(e: &mut Engine) {
    start_animation(e, 0x011c_be40);
}

// Typed from 00f54850
pub fn start_animation_unit_90(e: &mut Engine) {
    start_animation(e, 0x011c_bf20);
}

// Typed from 00f54af0
pub fn start_animation_unit_91(e: &mut Engine) {
    start_animation(e, 0x011c_c088);
}

// Typed from 00f54bf0
pub fn construct_array_6(e: &mut Engine) {
    construct_array(
        e,
        0x011c_bf60,
        0x54,
        0x2,
        0x005a_a0f0,
        0x005a_a1a0,
        0x00fc_b8c0,
    );
}

// Typed from 00f54e90
pub fn start_animation_unit_92(e: &mut Engine) {
    start_animation(e, 0x011c_c108);
}

// Typed from 00f551f0
pub fn start_animation_unit_93(e: &mut Engine) {
    start_animation(e, 0x011c_c1ac);
}

// Typed from 00f556b0
pub fn start_animation_unit_94(e: &mut Engine) {
    start_animation(e, 0x011c_c290);
}

// Typed from 00f55d30
pub fn start_animation_unit_95(e: &mut Engine) {
    start_animation(e, 0x011c_c3a0);
}

// Typed from 00f56090
pub fn start_animation_unit_96(e: &mut Engine) {
    start_animation(e, 0x011c_c440);
}

// Typed from 00f56310
pub fn start_animation_unit_97(e: &mut Engine) {
    start_animation(e, 0x011c_c4b8);
}

// Typed from 00f56570
pub fn start_animation_unit_98(e: &mut Engine) {
    start_animation(e, 0x011c_c530);
}

// Typed from 00f567d0
pub fn start_animation_unit_99(e: &mut Engine) {
    start_animation(e, 0x011c_c5c8);
}

// Typed from 00f56a80
pub fn start_animation_unit_100(e: &mut Engine) {
    start_animation(e, 0x011c_c67c);
}

// Typed from 00f579c0
pub fn start_animation_unit_101(e: &mut Engine) {
    start_animation(e, 0x011c_c9e0);
}

// Typed from 00f57c20
pub fn start_animation_unit_102(e: &mut Engine) {
    start_animation(e, 0x011c_ca58);
}

// Typed from 00f57eb0
pub fn start_animation_unit_103(e: &mut Engine) {
    start_animation(e, 0x011c_cae0);
}

// Typed from 00f58110
pub fn start_animation_unit_104(e: &mut Engine) {
    start_animation(e, 0x011c_cb58);
}

// Typed from 00f58370
pub fn start_animation_unit_105(e: &mut Engine) {
    start_animation(e, 0x011c_ccd8);
}

// Typed from 00f58a10
pub fn start_animation_unit_106(e: &mut Engine) {
    start_animation(e, 0x011c_cd68);
}

// Typed from 00f58d10
pub fn start_animation_unit_107(e: &mut Engine) {
    start_animation(e, 0x011c_ce18);
}

// Typed from 00f59030
pub fn start_animation_unit_108(e: &mut Engine) {
    start_animation(e, 0x011c_cf00);
}

// Typed from 00f59410
pub fn start_animation_unit_109(e: &mut Engine) {
    start_animation(e, 0x011c_ddb4);
}

// Typed from 00f5d7d0
pub fn start_animation_unit_110(e: &mut Engine) {
    start_animation(e, 0x011c_faac);
}

// Typed from 00f80d80
pub fn start_animation_unit_111(e: &mut Engine) {
    start_animation(e, 0x011d_5920);
}

// Typed from 00f81920
pub fn start_animation_unit_112(e: &mut Engine) {
    start_animation(e, 0x011d_5b1c);
}

// Typed from 00f82160
pub fn start_animation_unit_113(e: &mut Engine) {
    start_animation(e, 0x011d_5c28);
}

// Typed from 00f823e0
pub fn start_animation_unit_114(e: &mut Engine) {
    start_animation(e, 0x011d_5d80);
}

// Typed from 00f82e30
pub fn start_animation_unit_115(e: &mut Engine) {
    start_animation(e, 0x011d_6080);
}

// Typed from 00f83720
pub fn start_animation_unit_116(e: &mut Engine) {
    start_animation(e, 0x011d_6134);
}

// Typed from 00f839a0
pub fn start_animation_unit_117(e: &mut Engine) {
    start_animation(e, 0x011d_6155);
}

// Typed from 00f846b0
pub fn start_animation_unit_118(e: &mut Engine) {
    start_animation(e, 0x011d_6628);
}

// Typed from 00f84df0
pub fn start_animation_unit_119(e: &mut Engine) {
    start_animation(e, 0x011d_6718);
}

// Typed from 00f85050
pub fn start_animation_unit_120(e: &mut Engine) {
    start_animation(e, 0x011d_6790);
}

// Typed from 00f855a0
pub fn start_animation_unit_121(e: &mut Engine) {
    start_animation(e, 0x011d_689c);
}

// Typed from 00f85800
pub fn start_animation_unit_122(e: &mut Engine) {
    start_animation(e, 0x011d_6914);
}

// Typed from 00f85d00
pub fn start_animation_unit_123(e: &mut Engine) {
    start_animation(e, 0x011d_6ac8);
}

// Typed from 00f85fa0
pub fn start_animation_unit_124(e: &mut Engine) {
    start_animation(e, 0x011d_6ae5);
}

// Typed from 00f86220
pub fn start_animation_unit_125(e: &mut Engine) {
    start_animation(e, 0x011d_6bc8);
}

// Typed from 00f864a0
pub fn start_animation_unit_126(e: &mut Engine) {
    start_animation(e, 0x011d_6c50);
}

// Typed from 00f875b0
pub fn start_animation_unit_127(e: &mut Engine) {
    start_animation(e, 0x011d_6ea8);
}

// Typed from 00f89500
pub fn start_animation_unit_128(e: &mut Engine) {
    start_animation(e, 0x011d_74c8);
}

// Typed from 00f89990
pub fn start_animation_unit_129(e: &mut Engine) {
    start_animation(e, 0x011d_7590);
}

// Typed from 00f8a070
pub fn start_animation_unit_130(e: &mut Engine) {
    start_animation(e, 0x011d_7698);
}

// Typed from 00f8ac10
pub fn start_animation_unit_131(e: &mut Engine) {
    start_animation(e, 0x011d_8444);
}

// Typed from 00f8b410
pub fn start_animation_unit_132(e: &mut Engine) {
    start_animation(e, 0x011d_857c);
}

// Typed from 00f8b840
pub fn start_animation_unit_133(e: &mut Engine) {
    start_animation(e, 0x011d_8654);
}

// Typed from 00f8c4d0
pub fn start_animation_unit_134(e: &mut Engine) {
    start_animation(e, 0x011d_88dc);
}

// Typed from 00f8c730
pub fn start_animation_unit_135(e: &mut Engine) {
    start_animation(e, 0x011d_8a18);
}

// Typed from 00f8cb70
pub fn start_animation_unit_136(e: &mut Engine) {
    start_animation(e, 0x011d_8c34);
}

// Typed from 00f8d720
pub fn start_animation_unit_137(e: &mut Engine) {
    start_animation(e, 0x011d_8db4);
}

// Typed from 00f8da60
pub fn start_animation_unit_138(e: &mut Engine) {
    start_animation(e, 0x011d_8f2c);
}

// Typed from 00f8dce0
pub fn start_animation_unit_139(e: &mut Engine) {
    start_animation(e, 0x011d_8fc1);
}

// Typed from 00f8df40
pub fn start_animation_unit_140(e: &mut Engine) {
    start_animation(e, 0x011d_90c0);
}

// Typed from 00f8e1e0
pub fn start_animation_unit_141(e: &mut Engine) {
    start_animation(e, 0x011d_9154);
}

// Typed from 00f8e440
pub fn start_animation_unit_142(e: &mut Engine) {
    start_animation(e, 0x011d_9185);
}

// Typed from 00f8e6e0
pub fn start_animation_unit_143(e: &mut Engine) {
    start_animation(e, 0x011d_9288);
}

// Typed from 00f8e940
pub fn start_animation_unit_144(e: &mut Engine) {
    start_animation(e, 0x011d_9318);
}

// Typed from 00f8eba0
pub fn start_animation_unit_145(e: &mut Engine) {
    start_animation(e, 0x011d_93a8);
}

// Typed from 00f8ee30
pub fn start_animation_unit_146(e: &mut Engine) {
    start_animation(e, 0x011d_945c);
}

// Typed from 00f8f090
pub fn start_animation_unit_147(e: &mut Engine) {
    start_animation(e, 0x011d_947d);
}

// Typed from 00f8f320
pub fn start_animation_unit_148(e: &mut Engine) {
    start_animation(e, 0x011d_957c);
}

// Typed from 00f8f580
pub fn start_animation_unit_149(e: &mut Engine) {
    start_animation(e, 0x011d_9654);
}

// Typed from 00f8f920
pub fn start_animation_unit_150(e: &mut Engine) {
    start_animation(e, 0x011d_96c6);
}

// Typed from 00f8fc90
pub fn start_animation_unit_151(e: &mut Engine) {
    start_animation(e, 0x011d_9f1c);
}

// Typed from 00f8ff50
pub fn start_animation_unit_152(e: &mut Engine) {
    start_animation(e, 0x011d_9fb8);
}

// Typed from 00f901b0
pub fn start_animation_unit_153(e: &mut Engine) {
    start_animation(e, 0x011d_a078);
}

// Typed from 00f90460
pub fn start_animation_unit_154(e: &mut Engine) {
    start_animation(e, 0x011d_a0ca);
}

// Typed from 00f90940
pub fn start_animation_unit_155(e: &mut Engine) {
    start_animation(e, 0x011d_a274);
}

// Typed from 00f90c40
pub fn start_animation_unit_156(e: &mut Engine) {
    start_animation(e, 0x011d_a32c);
}

// Typed from 00f90ec0
pub fn start_animation_unit_157(e: &mut Engine) {
    start_animation(e, 0x011d_a3e8);
}

// Typed from 00f911b0
pub fn start_animation_unit_158(e: &mut Engine) {
    start_animation(e, 0x011d_a574);
}

// Typed from 00f91450
pub fn start_animation_unit_159(e: &mut Engine) {
    start_animation(e, 0x011d_a5f8);
}

// Typed from 00f91750
pub fn start_animation_unit_160(e: &mut Engine) {
    start_animation(e, 0x011d_a689);
}

// Typed from 00f91aa0
pub fn start_animation_unit_161(e: &mut Engine) {
    start_animation(e, 0x011d_a7c0);
}

// Typed from 00f91d00
pub fn start_animation_unit_162(e: &mut Engine) {
    start_animation(e, 0x011d_a854);
}

// Typed from 00f91f60
pub fn start_animation_unit_163(e: &mut Engine) {
    start_animation(e, 0x011d_a8e8);
}

// Typed from 00f92200
pub fn start_animation_unit_164(e: &mut Engine) {
    start_animation(e, 0x011d_a980);
}

// Typed from 00f92460
pub fn start_animation_unit_165(e: &mut Engine) {
    start_animation(e, 0x011d_aa14);
}

// Typed from 00f92700
pub fn start_animation_unit_166(e: &mut Engine) {
    start_animation(e, 0x011d_aa98);
}

// Typed from 00f92980
pub fn start_animation_unit_167(e: &mut Engine) {
    start_animation(e, 0x011d_aacf);
}

// Typed from 00f93020
pub fn start_animation_unit_168(e: &mut Engine) {
    start_animation(e, 0x011d_ad44);
}

// Typed from 00f93280
pub fn start_animation_unit_169(e: &mut Engine) {
    start_animation(e, 0x011d_ae60);
}

// Typed from 00f937a0
pub fn start_animation_unit_170(e: &mut Engine) {
    start_animation(e, 0x011d_af40);
}

// Typed from 00f93a00
pub fn start_animation_unit_171(e: &mut Engine) {
    start_animation(e, 0x011d_afdc);
}

// Typed from 00f93c80
pub fn start_animation_unit_172(e: &mut Engine) {
    start_animation(e, 0x011d_b06c);
}

// Typed from 00f93fb0
pub fn start_animation_unit_173(e: &mut Engine) {
    start_animation(e, 0x011d_b164);
}

// Typed from 00f94590
pub fn start_animation_unit_174(e: &mut Engine) {
    start_animation(e, 0x011d_b334);
}

// Typed from 00f94a30
pub fn start_animation_unit_175(e: &mut Engine) {
    start_animation(e, 0x011d_b379);
}

// Typed from 00f951a0
pub fn start_animation_unit_176(e: &mut Engine) {
    start_animation(e, 0x011d_b5c0);
}

// Typed from 00f95760
pub fn start_animation_unit_177(e: &mut Engine) {
    start_animation(e, 0x011d_b7ac);
}

// Typed from 00f95f60
pub fn start_animation_unit_178(e: &mut Engine) {
    start_animation(e, 0x011d_b874);
}

// Typed from 00f961c0
pub fn start_animation_unit_179(e: &mut Engine) {
    start_animation(e, 0x011d_b8ec);
}

// Typed from 00f96420
pub fn start_animation_unit_180(e: &mut Engine) {
    start_animation(e, 0x011d_b964);
}

// Typed from 00f96680
pub fn start_animation_unit_181(e: &mut Engine) {
    start_animation(e, 0x011d_b9bd);
}

// Typed from 00f96690
pub fn register_byte_1(e: &mut Engine) {
    register_byte(e, 0x011d_b9bc, 0x4, 0x0080_2ff0);
}

// Typed from 00f96900
pub fn start_animation_unit_182(e: &mut Engine) {
    start_animation(e, 0x011d_ba58);
}

// Typed from 00f96c00
pub fn start_animation_unit_183(e: &mut Engine) {
    start_animation(e, 0x011d_baec);
}

// Typed from 00f96e90
pub fn start_animation_unit_184(e: &mut Engine) {
    start_animation(e, 0x011d_bb64);
}

// Typed from 00f970f0
pub fn start_animation_unit_185(e: &mut Engine) {
    start_animation(e, 0x011d_bbc9);
}

// Typed from 00f97100
pub fn register_byte_2(e: &mut Engine) {
    register_byte(e, 0x011d_bbc8, 0x12, 0x0080_85f0);
}

// Typed from 00f97370
pub fn start_animation_unit_186(e: &mut Engine) {
    start_animation(e, 0x011d_bc35);
}

// Typed from 00f97380
pub fn register_byte_3(e: &mut Engine) {
    register_byte(e, 0x011d_bc34, 0x6, 0x0080_ac70);
}

// Typed from 00f975f0
pub fn start_animation_unit_187(e: &mut Engine) {
    start_animation(e, 0x011d_bc9d);
}

// Typed from 00f97600
pub fn register_byte_4(e: &mut Engine) {
    register_byte(e, 0x011d_bc9c, 0xc, 0x0080_b040);
}

// Typed from 00f97870
pub fn start_animation_unit_188(e: &mut Engine) {
    start_animation(e, 0x011d_bd15);
}

// Typed from 00f97880
pub fn register_byte_5(e: &mut Engine) {
    register_byte(e, 0x011d_bd14, 0x9, 0x0080_b4e0);
}

// Typed from 00f97af0
pub fn start_animation_unit_189(e: &mut Engine) {
    start_animation(e, 0x011d_bdbc);
}

// Typed from 00f97d50
pub fn start_animation_unit_190(e: &mut Engine) {
    start_animation(e, 0x011d_be11);
}

// Typed from 00f97d60
pub fn register_byte_6(e: &mut Engine) {
    register_byte(e, 0x011d_be10, 0xa, 0x0080_bbf0);
}

// Typed from 00f97fd0
pub fn start_animation_unit_191(e: &mut Engine) {
    start_animation(e, 0x011d_be52);
}

// Typed from 00f97fe0
pub fn register_byte_7(e: &mut Engine) {
    register_byte(e, 0x011d_be51, 0x21, 0x0080_bff0);
}

// Typed from 00f98250
pub fn start_animation_unit_192(e: &mut Engine) {
    start_animation(e, 0x011d_bedb);
}

// Typed from 00f98260
pub fn register_byte_8(e: &mut Engine) {
    register_byte(e, 0x011d_bed8, 0x3, 0x0080_c260);
}

// Typed from 00f98280
pub fn register_byte_9(e: &mut Engine) {
    register_byte(e, 0x011d_beda, 0x1e, 0x0080_c2e0);
}

// Typed from 00f982a0
pub fn register_byte_10(e: &mut Engine) {
    register_byte(e, 0x011d_bf38, 0x1f, 0x0080_c360);
}

// Typed from 00f982c0
pub fn register_byte_11(e: &mut Engine) {
    register_byte(e, 0x011d_bed9, 0x20, 0x0080_c3e0);
}

// Typed from 00f98530
pub fn start_animation_unit_193(e: &mut Engine) {
    start_animation(e, 0x011d_bf7d);
}

// Typed from 00f98540
pub fn register_byte_12(e: &mut Engine) {
    register_byte(e, 0x011d_bf7c, 0xe, 0x0080_c730);
}

// Typed from 00f987b0
pub fn start_animation_unit_194(e: &mut Engine) {
    start_animation(e, 0x011d_c005);
}

// Typed from 00f987c0
pub fn register_byte_13(e: &mut Engine) {
    register_byte(e, 0x011d_c004, 0x7, 0x0080_cc70);
}

// Typed from 00f98a30
pub fn start_animation_unit_195(e: &mut Engine) {
    start_animation(e, 0x011d_c036);
}

// Typed from 00f98a40
pub fn register_byte_14(e: &mut Engine) {
    register_byte(e, 0x011d_c035, 0x14, 0x0080_d120);
}

// Typed from 00f98cb0
pub fn start_animation_unit_196(e: &mut Engine) {
    start_animation(e, 0x011d_c109);
}

// Typed from 00f98cc0
pub fn register_byte_15(e: &mut Engine) {
    register_byte(e, 0x011d_c108, 0x16, 0x0080_d430);
}

// Typed from 00f98f30
pub fn start_animation_unit_197(e: &mut Engine) {
    start_animation(e, 0x011d_c145);
}

// Typed from 00f98f40
pub fn register_byte_16(e: &mut Engine) {
    register_byte(e, 0x011d_c144, 0x17, 0x0080_d880);
}

// Typed from 00f991b0
pub fn start_animation_unit_198(e: &mut Engine) {
    start_animation(e, 0x011d_c1e9);
}

// Typed from 00f991c0
pub fn register_byte_17(e: &mut Engine) {
    register_byte(e, 0x011d_c1e8, 0x2, 0x0080_db30);
}

// Typed from 00f99430
pub fn start_animation_unit_199(e: &mut Engine) {
    start_animation(e, 0x011d_c21d);
}

// Typed from 00f99440
pub fn register_byte_18(e: &mut Engine) {
    register_byte(e, 0x011d_c21c, 0x8, 0x0080_df10);
}

// Typed from 00f996b0
pub fn start_animation_unit_200(e: &mut Engine) {
    start_animation(e, 0x011d_c2e9);
}

// Typed from 00f996c0
pub fn register_byte_19(e: &mut Engine) {
    register_byte(e, 0x011d_c2e8, 0xb, 0x0080_e4c0);
}

// Typed from 00f99930
pub fn start_animation_unit_201(e: &mut Engine) {
    start_animation(e, 0x011d_c33d);
}

// Typed from 00f99940
pub fn register_byte_20(e: &mut Engine) {
    register_byte(e, 0x011d_c33c, 0xd, 0x0080_ef50);
}

// Typed from 00f99bb0
pub fn start_animation_unit_202(e: &mut Engine) {
    start_animation(e, 0x011d_c3dc);
}

// Typed from 00f99bc0
pub fn register_byte_21(e: &mut Engine) {
    register_byte(e, 0x011d_c3dd, 0x23, 0x0080_f1a0);
}

// Typed from 00f99e30
pub fn start_animation_unit_203(e: &mut Engine) {
    start_animation(e, 0x011d_c454);
}

// Typed from 00f99e40
pub fn register_byte_22(e: &mut Engine) {
    register_byte(e, 0x011d_c455, 0x10, 0x0080_f660);
}

// Typed from 00f9a0b0
pub fn start_animation_unit_204(e: &mut Engine) {
    start_animation(e, 0x011d_c4cc);
}

// Typed from 00f9a310
pub fn start_animation_unit_205(e: &mut Engine) {
    start_animation(e, 0x011d_c544);
}

// Typed from 00f9a570
pub fn start_animation_unit_206(e: &mut Engine) {
    start_animation(e, 0x011d_c5c0);
}

// Typed from 00f9a7d0
pub fn start_animation_unit_207(e: &mut Engine) {
    start_animation(e, 0x011d_c60d);
}

// Typed from 00f9aa40
pub fn start_animation_unit_208(e: &mut Engine) {
    start_animation(e, 0x011d_c6b0);
}

// Typed from 00f9adc0
pub fn start_animation_unit_209(e: &mut Engine) {
    start_animation(e, 0x011d_c758);
}

// Typed from 00f9b040
pub fn start_animation_unit_210(e: &mut Engine) {
    start_animation(e, 0x011d_c7d8);
}

// Typed from 00f9b2a0
pub fn start_animation_unit_211(e: &mut Engine) {
    start_animation(e, 0x011d_c858);
}

// Typed from 00f9b520
pub fn start_animation_unit_212(e: &mut Engine) {
    start_animation(e, 0x011d_c8d0);
}

// Typed from 00f9b780
pub fn start_animation_unit_213(e: &mut Engine) {
    start_animation(e, 0x011d_c948);
}

// Typed from 00f9b9e0
pub fn start_animation_unit_214(e: &mut Engine) {
    start_animation(e, 0x011d_c999);
}

// Typed from 00f9b9f0
pub fn register_byte_23(e: &mut Engine) {
    register_byte(e, 0x011d_c998, 0xf, 0x0082_58a0);
}

// Typed from 00f9bc60
pub fn start_animation_unit_215(e: &mut Engine) {
    start_animation(e, 0x011d_ca38);
}

// Typed from 00f9bf60
pub fn start_animation_unit_216(e: &mut Engine) {
    start_animation(e, 0x011d_cac0);
}

// Typed from 00f9bf70
pub fn register_byte_24(e: &mut Engine) {
    register_byte(e, 0x011d_cac1, 0x11, 0x0082_6260);
}

// Typed from 00f9c1e0
pub fn start_animation_unit_217(e: &mut Engine) {
    start_animation(e, 0x011d_cb0d);
}

// Typed from 00f9c1f0
pub fn register_byte_25(e: &mut Engine) {
    register_byte(e, 0x011d_cb0c, 0x18, 0x0082_64d0);
}

// Typed from 00f9c460
pub fn start_animation_unit_218(e: &mut Engine) {
    start_animation(e, 0x011d_cb89);
}

// Typed from 00f9c470
pub fn register_byte_26(e: &mut Engine) {
    register_byte(e, 0x011d_cb88, 0x19, 0x0082_73c0);
}

// Typed from 00f9c530
pub fn register_byte_27(e: &mut Engine) {
    register_byte(e, 0x011d_cbcc, 1, 0x0082_7a40);
}

// Typed from 00f9c7a0
pub fn start_animation_unit_219(e: &mut Engine) {
    start_animation(e, 0x011d_cc3d);
}

// Typed from 00f9c7b0
pub fn register_byte_28(e: &mut Engine) {
    register_byte(e, 0x011d_cc3c, 5, 0x0082_80a0);
}

// Typed from 00f9ca20
pub fn start_animation_unit_220(e: &mut Engine) {
    start_animation(e, 0x011d_cca5);
}

// Typed from 00f9ca30
pub fn register_byte_29(e: &mut Engine) {
    register_byte(e, 0x011d_cca4, 0x13, 0x0082_8760);
}

// Typed from 00f9cca0
pub fn start_animation_unit_221(e: &mut Engine) {
    start_animation(e, 0x011d_cd01);
}

// Typed from 00f9ccb0
pub fn register_byte_30(e: &mut Engine) {
    register_byte(e, 0x011d_cd00, 0x1c, 0x0082_a0d0);
}

// Typed from 00f9cf20
pub fn start_animation_unit_222(e: &mut Engine) {
    start_animation(e, 0x011d_cd81);
}

// Typed from 00f9cf30
pub fn register_byte_31(e: &mut Engine) {
    register_byte(e, 0x011d_cd80, 0x15, 0x0082_b110);
}

// Typed from 00f9d1a0
pub fn start_animation_unit_223(e: &mut Engine) {
    start_animation(e, 0x011d_ce20);
}

// Typed from 00f9d1b0
pub fn register_byte_32(e: &mut Engine) {
    register_byte(e, 0x011d_ce21, 0x1b, 0x0082_b6d0);
}

// Typed from 00f9d420
pub fn start_animation_unit_224(e: &mut Engine) {
    start_animation(e, 0x011d_ce51);
}

// Typed from 00f9d430
pub fn register_byte_33(e: &mut Engine) {
    register_byte(e, 0x011d_ce50, 0x22, 0x0082_b8f0);
}

// Typed from 00f9d6a0
pub fn start_animation_unit_225(e: &mut Engine) {
    start_animation(e, 0x011d_cee5);
}

// Typed from 00f9d6b0
pub fn register_byte_34(e: &mut Engine) {
    register_byte(e, 0x011d_cee4, 0, 0x0082_bc30);
}

// Typed from 00f9d920
pub fn start_animation_unit_226(e: &mut Engine) {
    start_animation(e, 0x011d_cf75);
}

// Typed from 00f9d930
pub fn register_byte_35(e: &mut Engine) {
    register_byte(e, 0x011d_cf74, 0x1d, 0x0082_d090);
}

// Typed from 00f9db40
pub fn start_animation_unit_227(e: &mut Engine) {
    start_animation(e, 0x011d_d0cc);
}

// Typed from 00f9e0a0
pub fn start_animation_unit_228(e: &mut Engine) {
    start_animation(e, 0x011d_d404);
}

// Typed from 00f9e350
pub fn start_animation_unit_229(e: &mut Engine) {
    start_animation(e, 0x011d_d620);
}

// Typed from 00f9e730
pub fn start_animation_unit_230(e: &mut Engine) {
    start_animation(e, 0x011d_dd00);
}

// Typed from 00f9ec20
pub fn construct_array_7(e: &mut Engine) {
    construct_array(
        e,
        0x011d_d9e8,
        0x24,
        0x14,
        0x0083_b770,
        0x0083_b7d0,
        0x00fd_8c20,
    );
}

// Typed from 00f9efa0
pub fn start_animation_unit_231(e: &mut Engine) {
    start_animation(e, 0x011d_ddc0);
}

// Typed from 00f9f240
pub fn start_animation_unit_232(e: &mut Engine) {
    start_animation(e, 0x011d_de44);
}

// Typed from 00f9f5a0
pub fn start_animation_unit_233(e: &mut Engine) {
    start_animation(e, 0x011d_dee8);
}

// Typed from 00f9fa20
pub fn start_animation_unit_234(e: &mut Engine) {
    start_animation(e, 0x011d_df98);
}

// Typed from 00f9fc80
pub fn start_animation_unit_235(e: &mut Engine) {
    start_animation(e, 0x011d_e010);
}

// Typed from 00f9fee0
pub fn start_animation_unit_236(e: &mut Engine) {
    start_animation(e, 0x011d_e088);
}

// Typed from 00fa01b0
pub fn start_animation_unit_237(e: &mut Engine) {
    start_animation(e, 0x011d_e114);
}

// Typed from 00fa0410
pub fn start_animation_unit_238(e: &mut Engine) {
    start_animation(e, 0x011d_e23d);
}

// Typed from 00fa09e0
pub fn start_animation_unit_239(e: &mut Engine) {
    start_animation(e, 0x011d_e440);
}

// Typed from 00fa0c40
pub fn start_animation_unit_240(e: &mut Engine) {
    start_animation(e, 0x011d_e4dc);
}

// Typed from 00fa0ef0
pub fn start_animation_unit_241(e: &mut Engine) {
    start_animation(e, 0x011d_e564);
}

// Typed from 00fa11f0
pub fn start_animation_unit_242(e: &mut Engine) {
    start_animation(e, 0x011d_e5ec);
}

// Typed from 00fa1450
pub fn start_animation_unit_243(e: &mut Engine) {
    start_animation(e, 0x011d_e664);
}

// Typed from 00fa1790
pub fn start_animation_unit_244(e: &mut Engine) {
    start_animation(e, 0x011d_e6f4);
}

// Typed from 00fa1b20
pub fn start_animation_unit_245(e: &mut Engine) {
    start_animation(e, 0x011d_e7ac);
}

// Typed from 00fa1d40
pub fn start_animation_unit_246(e: &mut Engine) {
    start_animation(e, 0x011d_e940);
}

// Typed from 00fa2260
pub fn start_animation_unit_247(e: &mut Engine) {
    start_animation(e, 0x011d_ee18);
}

// Typed from 00fa3610
pub fn start_animation_unit_248(e: &mut Engine) {
    start_animation(e, 0x011d_f050);
}

// Typed from 00fa38c0
pub fn start_animation_unit_249(e: &mut Engine) {
    start_animation(e, 0x011d_f0d0);
}

// Typed from 00fa3b40
pub fn start_animation_unit_250(e: &mut Engine) {
    start_animation(e, 0x011d_f160);
}

// Typed from 00fa3f30
pub fn start_animation_unit_251(e: &mut Engine) {
    start_animation(e, 0x011d_f23c);
}

// Typed from 00fa4290
pub fn start_animation_unit_252(e: &mut Engine) {
    start_animation(e, 0x011d_f71e);
}

// Typed from 00fa4ad0
pub fn start_animation_unit_253(e: &mut Engine) {
    start_animation(e, 0x011d_f8e4);
}

// Typed from 00fa4d30
pub fn start_animation_unit_254(e: &mut Engine) {
    start_animation(e, 0x011d_f968);
}

// Typed from 00fa4fc0
pub fn start_animation_unit_255(e: &mut Engine) {
    start_animation(e, 0x011d_f9e0);
}

// Typed from 00fa52e0
pub fn start_animation_unit_256(e: &mut Engine) {
    start_animation(e, 0x011d_fa1a);
}

// Typed from 00fa5640
pub fn start_animation_unit_257(e: &mut Engine) {
    start_animation(e, 0x011d_fc7c);
}

// Typed from 00fa59c0
pub fn start_animation_unit_258(e: &mut Engine) {
    start_animation(e, 0x011d_fcfc);
}

// Typed from 00fa5bc0
pub fn start_animation_unit_259(e: &mut Engine) {
    start_animation(e, 0x011d_fd74);
}

// Typed from 00fa5e80
pub fn start_animation_unit_260(e: &mut Engine) {
    start_animation(e, 0x011d_fdec);
}

// Typed from 00fa6240
pub fn start_animation_unit_261(e: &mut Engine) {
    start_animation(e, 0x011d_feb4);
}

// Typed from 00fa6560
pub fn start_animation_unit_262(e: &mut Engine) {
    start_animation(e, 0x011d_ff4c);
}

// Typed from 00fa6800
pub fn start_animation_unit_263(e: &mut Engine) {
    start_animation(e, 0x011d_ffcc);
}

// Typed from 00fa6a60
pub fn start_animation_unit_264(e: &mut Engine) {
    start_animation(e, 0x011e_0048);
}

// Typed from 00fa6cc0
pub fn start_animation_unit_265(e: &mut Engine) {
    start_animation(e, 0x011e_00c8);
}

// Typed from 00fa7020
pub fn start_animation_unit_266(e: &mut Engine) {
    start_animation(e, 0x011e_01bc);
}

// Typed from 00fa7220
pub fn start_animation_unit_267(e: &mut Engine) {
    start_animation(e, 0x011e_0247);
}

// Typed from 00fa76e0
pub fn start_animation_unit_268(e: &mut Engine) {
    start_animation(e, 0x011e_0334);
}

// Typed from 00fa7940
pub fn start_animation_unit_269(e: &mut Engine) {
    start_animation(e, 0x011e_0362);
}

// Typed from 00fa7c60
pub fn start_animation_unit_270(e: &mut Engine) {
    start_animation(e, 0x011e_0461);
}

// Typed from 00fa7fb0
pub fn start_animation_unit_271(e: &mut Engine) {
    start_animation(e, 0x011e_0529);
}

// Typed from 00fa8290
pub fn start_animation_unit_272(e: &mut Engine) {
    start_animation(e, 0x011e_0551);
}

// Typed from 00fa8670
pub fn start_animation_unit_273(e: &mut Engine) {
    start_animation(e, 0x011e_0b34);
}

// Typed from 00fa94d0
pub fn start_animation_unit_274(e: &mut Engine) {
    start_animation(e, 0x011e_0dec);
}

// Typed from 00fa9730
pub fn start_animation_unit_275(e: &mut Engine) {
    start_animation(e, 0x011f_12c0);
}

// Typed from 00fa9b00
pub fn start_animation_unit_276(e: &mut Engine) {
    start_animation(e, 0x011f_133c);
}

// Typed from 00fa9d70
pub fn start_animation_unit_277(e: &mut Engine) {
    start_animation(e, 0x011f_1389);
}

// Typed from 00fa9fd0
pub fn start_animation_unit_278(e: &mut Engine) {
    start_animation(e, 0x011f_14ec);
}

// Typed from 00faa230
pub fn start_animation_unit_279(e: &mut Engine) {
    start_animation(e, 0x011f_1570);
}

// Typed from 00faa4f0
pub fn start_animation_unit_280(e: &mut Engine) {
    start_animation(e, 0x011f_15cd);
}

// Typed from 00faa8f0
pub fn start_animation_unit_281(e: &mut Engine) {
    start_animation(e, 0x011f_16ec);
}

// Typed from 00faac40
pub fn start_animation_unit_282(e: &mut Engine) {
    start_animation(e, 0x011f_1784);
}

// Typed from 00fab030
pub fn start_animation_unit_283(e: &mut Engine) {
    start_animation(e, 0x011f_1898);
}

// Typed from 00fab380
pub fn start_animation_unit_284(e: &mut Engine) {
    start_animation(e, 0x011f_193c);
}

// Typed from 00fab670
pub fn start_animation_unit_285(e: &mut Engine) {
    start_animation(e, 0x011f_19d0);
}

// Typed from 00fabba0
pub fn start_animation_unit_286(e: &mut Engine) {
    start_animation(e, 0x011f_1a62);
}

// Typed from 00fabf80
pub fn start_animation_unit_287(e: &mut Engine) {
    start_animation(e, 0x011f_1b54);
}

// Typed from 00fac210
pub fn start_animation_unit_288(e: &mut Engine) {
    start_animation(e, 0x011f_1bd8);
}

// Typed from 00fac4e0
pub fn start_animation_unit_289(e: &mut Engine) {
    start_animation(e, 0x011f_1c7d);
}

// Typed from 00fac850
pub fn start_animation_unit_290(e: &mut Engine) {
    start_animation(e, 0x011f_1d20);
}

// Typed from 00facb20
pub fn start_animation_unit_291(e: &mut Engine) {
    start_animation(e, 0x011f_1d6d);
}

// Typed from 00facd80
pub fn start_animation_unit_292(e: &mut Engine) {
    start_animation(e, 0x011f_1e20);
}

// Typed from 00facfe0
pub fn start_animation_unit_293(e: &mut Engine) {
    start_animation(e, 0x011f_1e98);
}

// Typed from 00fad240
pub fn start_animation_unit_294(e: &mut Engine) {
    start_animation(e, 0x011f_1f10);
}

// Typed from 00fad4a0
pub fn start_animation_unit_295(e: &mut Engine) {
    start_animation(e, 0x011f_1f88);
}

// Typed from 00fad700
pub fn start_animation_unit_296(e: &mut Engine) {
    start_animation(e, 0x011f_2000);
}

// Typed from 00fad960
pub fn start_animation_unit_297(e: &mut Engine) {
    start_animation(e, 0x011f_2088);
}

// Typed from 00fadb60
pub fn start_animation_unit_298(e: &mut Engine) {
    start_animation(e, 0x011f_20a5);
}

// Typed from 00fadeb0
pub fn start_animation_unit_299(e: &mut Engine) {
    start_animation(e, 0x011f_219c);
}

// Typed from 00fae110
pub fn start_animation_unit_300(e: &mut Engine) {
    start_animation(e, 0x011f_22f8);
}

// Typed from 00fae510
pub fn start_animation_unit_301(e: &mut Engine) {
    start_animation(e, 0x011f_2384);
}

// Typed from 00fae7d0
pub fn start_animation_unit_302(e: &mut Engine) {
    start_animation(e, 0x011f_23fc);
}

// Typed from 00faea30
pub fn start_animation_unit_303(e: &mut Engine) {
    start_animation(e, 0x011f_2474);
}

// Typed from 00faec30
pub fn start_animation_unit_304(e: &mut Engine) {
    start_animation(e, 0x011f_24e5);
}

// Typed from 00faef10
pub fn start_animation_unit_305(e: &mut Engine) {
    start_animation(e, 0x011f_257c);
}

// Typed from 00faf230
pub fn start_animation_unit_306(e: &mut Engine) {
    start_animation(e, 0x011f_2600);
}

// Typed from 00faf4f0
pub fn start_animation_unit_307(e: &mut Engine) {
    start_animation(e, 0x011f_2684);
}

// Typed from 00faf810
pub fn start_animation_unit_308(e: &mut Engine) {
    start_animation(e, 0x011f_2708);
}

// Typed from 00fafa70
pub fn start_animation_unit_309(e: &mut Engine) {
    start_animation(e, 0x011f_278c);
}

// Typed from 00fafd90
pub fn start_animation_unit_310(e: &mut Engine) {
    start_animation(e, 0x011f_2810);
}

// Typed from 00fb0050
pub fn start_animation_unit_311(e: &mut Engine) {
    start_animation(e, 0x011f_2894);
}

// Typed from 00fb0250
pub fn start_animation_unit_312(e: &mut Engine) {
    start_animation(e, 0x011f_290c);
}

// Typed from 00fb04b0
pub fn start_animation_unit_313(e: &mut Engine) {
    start_animation(e, 0x011f_2984);
}

// Typed from 00fb07d0
pub fn start_animation_unit_314(e: &mut Engine) {
    start_animation(e, 0x011f_2a08);
}

// Typed from 00fb0a30
pub fn start_animation_unit_315(e: &mut Engine) {
    start_animation(e, 0x011f_2a80);
}

// Typed from 00fb0c90
pub fn start_animation_unit_316(e: &mut Engine) {
    start_animation(e, 0x011f_2bf4);
}

// Typed from 00fb1330
pub fn start_animation_unit_317(e: &mut Engine) {
    start_animation(e, 0x011f_2c88);
}

// Typed from 00fb1590
pub fn start_animation_unit_318(e: &mut Engine) {
    start_animation(e, 0x011f_2d00);
}

// Typed from 00fb17f0
pub fn start_animation_unit_319(e: &mut Engine) {
    start_animation(e, 0x011f_2d84);
}

// Typed from 00fb1a50
pub fn start_animation_unit_320(e: &mut Engine) {
    start_animation(e, 0x011f_2e08);
}

// Typed from 00fb1d10
pub fn start_animation_unit_321(e: &mut Engine) {
    start_animation(e, 0x011f_2e80);
}

// Typed from 00fb1f70
pub fn start_animation_unit_322(e: &mut Engine) {
    start_animation(e, 0x011f_2ef8);
}

// Typed from 00fb21d0
pub fn start_animation_unit_323(e: &mut Engine) {
    start_animation(e, 0x011f_2f88);
}

// Typed from 00fb2490
pub fn start_animation_unit_324(e: &mut Engine) {
    start_animation(e, 0x011f_3000);
}

// Typed from 00fb26f0
pub fn start_animation_unit_325(e: &mut Engine) {
    start_animation(e, 0x011f_3078);
}

// Typed from 00fb2950
pub fn start_animation_unit_326(e: &mut Engine) {
    start_animation(e, 0x011f_30fc);
}

// Typed from 00fb2c10
pub fn start_animation_unit_327(e: &mut Engine) {
    start_animation(e, 0x011f_3180);
}

// Typed from 00fb2e70
pub fn start_animation_unit_328(e: &mut Engine) {
    start_animation(e, 0x011f_3204);
}

// Typed from 00fb3160
pub fn start_animation_unit_329(e: &mut Engine) {
    start_animation(e, 0x011f_327c);
}

// Typed from 00fb3340
pub fn initialize_lock_1(e: &mut Engine) {
    initialize_lock(e, 0x011f_3330, 0x00fd_a140);
}

// Typed from 00fb3700
pub fn initialize_lock_2(e: &mut Engine) {
    initialize_lock(e, 0x011f_33dc, 0x00fd_a3b0);
}

// Typed from 00fb54e0
pub fn initialize_lock_3(e: &mut Engine) {
    initialize_lock(e, 0x011f_4180, 0x00fd_ae40);
}

// Typed from 00fb5500
pub fn register_exit_1(e: &mut Engine) {
    register_exit(e, 0x00fd_ae50);
}

// Typed from 00fb5670
pub fn initialize_lock_4(e: &mut Engine) {
    initialize_lock(e, 0x011f_4380, 0x00fd_ae60);
}

// Typed from 00fb56b0
pub fn register_exit_2(e: &mut Engine) {
    register_exit(e, 0x00fd_ae70);
}

// Typed from 00fb5750
pub fn register_exit_3(e: &mut Engine) {
    register_exit(e, 0x00fd_aea0);
}

// Typed from 00fb5780
pub fn register_exit_4(e: &mut Engine) {
    register_exit(e, 0x00fd_aed0);
}

// Typed from 00fb5800
pub fn initialize_lock_5(e: &mut Engine) {
    initialize_lock(e, 0x011f_4580, 0x00fd_af00);
}

// Typed from 00fb5890
pub fn initialize_lock_6(e: &mut Engine) {
    initialize_lock(e, 0x011f_4800, 0x00fd_af50);
}

// Typed from 00fb5910
pub fn initialize_lock_7(e: &mut Engine) {
    initialize_lock(e, 0x011f_4900, 0x00fd_af70);
}

// Typed from 00fb5990
pub fn register_exit_5(e: &mut Engine) {
    register_exit(e, 0x00fd_afb0);
}

// Typed from 00fb5ae0
pub fn register_exit_6(e: &mut Engine) {
    register_exit(e, 0x00fd_b000);
}

// Typed from 00fb5bf0
pub fn register_exit_7(e: &mut Engine) {
    register_exit(e, 0x00fd_b030);
}

// Typed from 00fb5c40
pub fn register_exit_8(e: &mut Engine) {
    register_exit(e, 0x00fd_b060);
}

// Typed from 00fb5db0
pub fn register_exit_9(e: &mut Engine) {
    register_exit(e, 0x00fd_b090);
}

// Typed from 00fb6090
pub fn initialize_lock_8(e: &mut Engine) {
    initialize_lock(e, 0x011f_5c80, 0x00fd_b0c0);
}

// Typed from 00fb6150
pub fn register_exit_10(e: &mut Engine) {
    register_exit(e, 0x00fd_b0d0);
}

// Typed from 00fb6180
pub fn register_exit_11(e: &mut Engine) {
    register_exit(e, 0x00fd_b100);
}

// Typed from 00fb6340
pub fn register_exit_12(e: &mut Engine) {
    register_exit(e, 0x00fd_b1a0);
}

// Typed from 00fb64d0
pub fn register_exit_13(e: &mut Engine) {
    register_exit(e, 0x00fd_b1d0);
}

// Typed from 00fb6520
pub fn register_exit_14(e: &mut Engine) {
    register_exit(e, 0x00fd_b200);
}

// Typed from 00fb65d0
pub fn register_exit_15(e: &mut Engine) {
    register_exit(e, 0x00fd_b270);
}

// Typed from 00fb65e0
pub fn initialize_lock_9(e: &mut Engine) {
    initialize_lock(e, 0x011f_600c, 0x00fd_b260);
}

// Typed from 00fb85c0
pub fn initialize_lock_10(e: &mut Engine) {
    initialize_lock(e, 0x011f_8170, 0x00fd_c370);
}

// Typed from 00fb8770
pub fn initialize_lock_11(e: &mut Engine) {
    initialize_lock(e, 0x011f_8bc4, 0x00fd_c480);
}

// Typed from 00fb9510
pub fn register_exit_16(e: &mut Engine) {
    register_exit(e, 0x00fd_c750);
}

// Typed from 00fb95f0
pub fn register_exit_17(e: &mut Engine) {
    register_exit(e, 0x00fd_cb10);
}

// Typed from 00fb9600
pub fn register_exit_18(e: &mut Engine) {
    register_exit(e, 0x00fd_c7b0);
}

// Typed from 00fb9610
pub fn register_exit_19(e: &mut Engine) {
    register_exit(e, 0x00fd_c7e0);
}

// Typed from 00fb9620
pub fn register_exit_20(e: &mut Engine) {
    register_exit(e, 0x00fd_c810);
}

// Typed from 00fb9630
pub fn register_exit_21(e: &mut Engine) {
    register_exit(e, 0x00fd_c840);
}

// Typed from 00fb9640
pub fn register_exit_22(e: &mut Engine) {
    register_exit(e, 0x00fd_c870);
}

// Typed from 00fb9650
pub fn register_exit_23(e: &mut Engine) {
    register_exit(e, 0x00fd_c8a0);
}

// Typed from 00fb9660
pub fn register_exit_24(e: &mut Engine) {
    register_exit(e, 0x00fd_c8d0);
}

// Typed from 00fb9670
pub fn register_exit_25(e: &mut Engine) {
    register_exit(e, 0x00fd_c900);
}

// Typed from 00fb9680
pub fn register_exit_26(e: &mut Engine) {
    register_exit(e, 0x00fd_c930);
}

// Typed from 00fb9690
pub fn register_exit_27(e: &mut Engine) {
    register_exit(e, 0x00fd_c960);
}

// Typed from 00fb96a0
pub fn register_exit_28(e: &mut Engine) {
    register_exit(e, 0x00fd_c990);
}

// Typed from 00fb96b0
pub fn register_exit_29(e: &mut Engine) {
    register_exit(e, 0x00fd_c9c0);
}

// Typed from 00fb96c0
pub fn register_exit_30(e: &mut Engine) {
    register_exit(e, 0x00fd_c9f0);
}

// Typed from 00fb96d0
pub fn register_exit_31(e: &mut Engine) {
    register_exit(e, 0x00fd_ca20);
}

// Typed from 00fb96e0
pub fn construct_array_8(e: &mut Engine) {
    construct_array(
        e,
        0x011f_9548,
        0x0000_0004,
        0x0000_0023,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_cb40,
    );
}

// Typed from 00fb9710
pub fn register_exit_32(e: &mut Engine) {
    register_exit(e, 0x00fd_ca50);
}

// Typed from 00fb9720
pub fn register_exit_33(e: &mut Engine) {
    register_exit(e, 0x00fd_ca80);
}

// Typed from 00fb9730
pub fn register_exit_34(e: &mut Engine) {
    register_exit(e, 0x00fd_cb60);
}

// Typed from 00fb9760
pub fn register_exit_35(e: &mut Engine) {
    register_exit(e, 0x00fd_cab0);
}

// Typed from 00fb9770
pub fn register_exit_36(e: &mut Engine) {
    register_exit(e, 0x00fd_cae0);
}

// Typed from 00fb9780
pub fn register_exit_37(e: &mut Engine) {
    register_exit(e, 0x00fd_cb90);
}

// Typed from 00fb9790
pub fn register_exit_38(e: &mut Engine) {
    register_exit(e, 0x00fd_cbc0);
}

// Typed from 00fb9950
pub fn register_exit_39(e: &mut Engine) {
    register_exit(e, 0x00fd_cca0);
}

// Typed from 00fb99a0
pub fn construct_array_9(e: &mut Engine) {
    construct_array(
        e,
        0x011f_a024,
        0x0000_0004,
        0x0000_000a,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_ccd0,
    );
}

// Typed from 00fb9b60
pub fn construct_array_10(e: &mut Engine) {
    construct_array(
        e,
        0x011f_da48,
        0x0000_0004,
        0x0000_00d0,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_cd00,
    );
}

// Typed from 00fb9b90
pub fn construct_array_11(e: &mut Engine) {
    construct_array(
        e,
        0x011f_dd88,
        0x0000_0004,
        0x0000_009c,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_cd20,
    );
}

// Typed from 00fb9bc0
pub fn construct_array_12(e: &mut Engine) {
    construct_array(
        e,
        0x011f_dff8,
        0x0000_0004,
        0x0000_02f7,
        0x00b5_4620,
        0x00b7_9930,
        0x00fd_cd80,
    );
}

// Typed from 00fb9bf0
pub fn construct_array_13(e: &mut Engine) {
    construct_array(
        e,
        0x011f_ebd8,
        0x0000_0004,
        0x0000_0016,
        0x00b5_4620,
        0x0045_cec0,
        0x00fd_cd40,
    );
}

// Typed from 00fb9c20
pub fn construct_array_14(e: &mut Engine) {
    construct_array(
        e,
        0x011f_ec30,
        0x0000_0004,
        0x0000_0016,
        0x00b5_4620,
        0x0045_cec0,
        0x00fd_cd60,
    );
}

// Typed from 00fb9c70
pub fn register_exit_40(e: &mut Engine) {
    register_exit(e, 0x00fd_cda0);
}

// Typed from 00fb9ce0
pub fn construct_array_15(e: &mut Engine) {
    construct_array(
        e,
        0x011f_f4a0,
        0x0000_0004,
        0x0000_0003,
        0x00b5_4620,
        0x0045_cec0,
        0x00fd_cdd0,
    );
}

// Typed from 00fb9d10
pub fn construct_array_16(e: &mut Engine) {
    construct_array(
        e,
        0x011f_f4ac,
        0x0000_0004,
        0x0000_0006,
        0x00b5_4620,
        0x0045_cec0,
        0x00fd_cdf0,
    );
}

// Typed from 00fba020
pub fn register_exit_41(e: &mut Engine) {
    register_exit(e, 0x00fd_ce40);
}

// Typed from 00fba030
pub fn register_exit_42(e: &mut Engine) {
    register_exit(e, 0x00fd_ce80);
}

// Typed from 00fba100
pub fn register_exit_43(e: &mut Engine) {
    register_exit(e, 0x00fd_cef0);
}

// Typed from 00fba2d0
pub fn register_exit_44(e: &mut Engine) {
    register_exit(e, 0x00fd_cf20);
}

// Typed from 00fba480
pub fn construct_array_17(e: &mut Engine) {
    construct_array(
        e,
        0x0120_05c8,
        0x0000_0004,
        0x0000_0002,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_cf30,
    );
}

// Typed from 00fba4b0
pub fn construct_array_18(e: &mut Engine) {
    construct_array(
        e,
        0x0120_05d0,
        0x0000_0004,
        0x0000_0004,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_cf50,
    );
}

// Typed from 00fba4e0
pub fn construct_array_19(e: &mut Engine) {
    construct_array(
        e,
        0x0120_05e0,
        0x0000_0004,
        0x0000_0001,
        0x00b5_4620,
        0x00b7_9930,
        0x00fd_cf70,
    );
}

// Typed from 00fba6d0
pub fn register_exit_45(e: &mut Engine) {
    register_exit(e, 0x00fd_cf90);
}

// Typed from 00fba700
pub fn register_exit_46(e: &mut Engine) {
    register_exit(e, 0x00fd_cfc0);
}

// Typed from 00fba750
pub fn register_exit_47(e: &mut Engine) {
    register_exit(e, 0x00fd_cfe0);
}

// Typed from 00fba760
pub fn register_exit_48(e: &mut Engine) {
    register_exit(e, 0x00fd_d010);
}

// Typed from 00fba770
pub fn register_exit_49(e: &mut Engine) {
    register_exit(e, 0x00fd_d040);
}

// Typed from 00fba780
pub fn register_exit_50(e: &mut Engine) {
    register_exit(e, 0x00fd_d070);
}

// Typed from 00fba790
pub fn register_exit_51(e: &mut Engine) {
    register_exit(e, 0x00fd_d0a0);
}

// Typed from 00fba7a0
pub fn construct_array_20(e: &mut Engine) {
    construct_array(
        e,
        0x0120_0c48,
        0x0000_0004,
        0x0000_0032,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_d0d0,
    );
}

// Typed from 00fba7d0
pub fn construct_array_21(e: &mut Engine) {
    construct_array(
        e,
        0x0120_0d10,
        0x0000_0004,
        0x0000_0032,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_d0f0,
    );
}

// Typed from 00fba800
pub fn construct_array_22(e: &mut Engine) {
    construct_array(
        e,
        0x0120_0dd8,
        0x0000_0004,
        0x0000_0039,
        0x00b5_4620,
        0x00b6_6f20,
        0x00fd_d110,
    );
}

// Typed from 00fba830
pub fn construct_array_23(e: &mut Engine) {
    construct_array(
        e,
        0x0120_0ec0,
        0x0000_0004,
        0x0000_0070,
        0x00b5_4620,
        0x00b7_9930,
        0x00fd_d170,
    );
}

// Typed from 00fba860
pub fn construct_array_24(e: &mut Engine) {
    construct_array(
        e,
        0x0120_1080,
        0x0000_0004,
        0x0000_0011,
        0x00b5_4620,
        0x0045_cec0,
        0x00fd_d130,
    );
}

// Typed from 00fba890
pub fn construct_array_25(e: &mut Engine) {
    construct_array(
        e,
        0x0120_10c4,
        0x0000_0004,
        0x0000_000a,
        0x00b5_4620,
        0x0045_cec0,
        0x00fd_d150,
    );
}

// Typed from 00fba940
pub fn register_exit_52(e: &mut Engine) {
    register_exit(e, 0x00fd_d190);
}

// Typed from 00fba950
pub fn register_exit_53(e: &mut Engine) {
    register_exit(e, 0x00fd_d1c0);
}

// Typed from 00fba960
pub fn register_exit_54(e: &mut Engine) {
    register_exit(e, 0x00fd_d1f0);
}

// Typed from 00fba970
pub fn register_exit_55(e: &mut Engine) {
    register_exit(e, 0x00fd_d220);
}

// Typed from 00fbaaf0
pub fn register_exit_56(e: &mut Engine) {
    register_exit(e, 0x00fd_d250);
}

// Typed from 00fbab20
pub fn register_exit_57(e: &mut Engine) {
    register_exit(e, 0x00fd_d280);
}

// Typed from 00fbac50
pub fn register_exit_58(e: &mut Engine) {
    register_exit(e, 0x00fd_d2b0);
}

// Typed from 00fbac60
pub fn register_exit_59(e: &mut Engine) {
    register_exit(e, 0x00fd_d2e0);
}

// Typed from 00fbac90
pub fn construct_array_26(e: &mut Engine) {
    construct_array(
        e,
        0x0120_2230,
        0x0000_0004,
        0x0000_0021,
        0x00b5_4620,
        0x00b7_9930,
        0x00fd_d310,
    );
}

// Typed from 00fbace0
pub fn construct_array_27(e: &mut Engine) {
    construct_array(
        e,
        0x0120_22c0,
        0x0000_0004,
        0x0000_001a,
        0x00b5_4620,
        0x00b7_9930,
        0x00fd_d330,
    );
}

// Typed from 00fbad90
pub fn construct_array_28(e: &mut Engine) {
    construct_array(
        e,
        0x0120_2350,
        0x0000_0004,
        0x0000_001e,
        0x00b5_4620,
        0x00b7_9930,
        0x00fd_d350,
    );
}

// Typed from 00fbb110
pub fn initialize_lock_12(e: &mut Engine) {
    initialize_lock(e, 0x0120_2600, 0x00fd_d410);
}

// Typed from 00fbb130
pub fn register_exit_60(e: &mut Engine) {
    register_exit(e, 0x00fd_d420);
}

// Typed from 00fbb7c0
pub fn initialize_lock_13(e: &mut Engine) {
    initialize_lock(e, 0x0120_2d78, 0x00fd_d430);
}

// Typed from 00fbc7c0
pub fn initialize_lock_14(e: &mut Engine) {
    initialize_lock(e, 0x0120_3328, 0x00fd_dcd0);
}

// Typed from 00fbcd40
pub fn register_exit_61(e: &mut Engine) {
    register_exit(e, 0x00fd_de30);
}

// Typed from 00fbd590
pub fn initialize_lock_15(e: &mut Engine) {
    initialize_lock(e, 0x0126_7e48, 0x00fd_e140);
}

// Typed from 00fbd6d0
pub fn initialize_lock_16(e: &mut Engine) {
    initialize_lock(e, 0x0126_813c, 0x00fd_e160);
}

// Typed from 00fbd9c0
pub fn initialize_lock_17(e: &mut Engine) {
    initialize_lock(e, 0x0126_820c, 0x00fd_e1a0);
}

// Typed from 00fbdc70
pub fn register_exit_62(e: &mut Engine) {
    register_exit(e, 0x00fd_e220);
}

// Typed from 00fbffd0
pub fn register_exit_63(e: &mut Engine) {
    register_exit(e, 0x00fd_e2b0);
}

// Typed from 00fc7190
pub fn register_exit_64(e: &mut Engine) {
    register_exit(e, 0x00fd_e2d0);
}

// Typed from 00fc72c0
pub fn register_exit_65(e: &mut Engine) {
    register_exit(e, 0x00fd_e320);
}

// Typed from 00fc73e0
pub fn initialize_lock_18(e: &mut Engine) {
    initialize_lock(e, 0x0126_f600, 0x00fd_e330);
}

// Typed from 00fc7400
pub fn register_exit_66(e: &mut Engine) {
    register_exit(e, 0x00fd_e340);
}

// Typed from 00fc78bc
pub fn register_exit_67(e: &mut Engine) {
    register_exit(e, 0x00fd_e54f);
}

// Typed from 00fc793c
pub fn register_exit_68(e: &mut Engine) {
    register_exit(e, 0x00fd_e581);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00f3_5420, start_animation_unit_1()),
        entry!(0x00f3_59e0, start_animation_unit_2()),
        entry!(0x00f3_5fd0, start_animation_unit_3()),
        entry!(0x00f3_64f0, start_animation_unit_4()),
        entry!(0x00f3_6fc0, start_animation_unit_5()),
        entry!(0x00f3_73c0, start_animation_unit_6()),
        entry!(0x00f3_7690, start_animation_unit_7()),
        entry!(0x00f3_7ec0, start_animation_unit_8()),
        entry!(0x00f3_8220, start_animation_unit_9()),
        entry!(0x00f3_8e00, start_animation_unit_10()),
        entry!(0x00f3_9530, start_animation_unit_11()),
        entry!(0x00f3_98b0, start_animation_unit_12()),
        entry!(0x00f3_9c10, start_animation_unit_13()),
        entry!(0x00f3_9ee0, start_animation_unit_14()),
        entry!(0x00f3_a280, start_animation_unit_15()),
        entry!(0x00f3_b7a0, start_animation_unit_16()),
        entry!(0x00f3_bc40, start_animation_unit_17()),
        entry!(0x00f3_bea0, start_animation_unit_18()),
        entry!(0x00f3_cba0, start_animation_unit_19()),
        entry!(0x00f3_d020, start_animation_unit_20()),
        entry!(0x00f3_d560, start_animation_unit_21()),
        entry!(0x00f3_db50, start_animation_unit_22()),
        entry!(0x00f3_e8e0, start_animation_unit_23()),
        entry!(0x00f3_e9b0, construct_array_1()),
        entry!(0x00f3_edc0, start_animation_unit_24()),
        entry!(0x00f3_f180, start_animation_unit_25()),
        entry!(0x00f3_f410, start_animation_unit_26()),
        entry!(0x00f3_f8d0, start_animation_unit_27()),
        entry!(0x00f3_fc30, start_animation_unit_28()),
        entry!(0x00f4_16c0, construct_array_2()),
        entry!(0x00f4_1820, construct_array_3()),
        entry!(0x00f4_2230, start_animation_unit_29()),
        entry!(0x00f4_2e10, start_animation_unit_30()),
        entry!(0x00f4_3190, start_animation_unit_31()),
        entry!(0x00f4_3470, start_animation_unit_32()),
        entry!(0x00f4_4170, start_animation_unit_33()),
        entry!(0x00f4_4530, start_animation_unit_34()),
        entry!(0x00f4_4790, start_animation_unit_35()),
        entry!(0x00f4_4a30, start_animation_unit_36()),
        entry!(0x00f4_4d10, start_animation_unit_37()),
        entry!(0x00f4_51e0, start_animation_unit_38()),
        entry!(0x00f4_5770, start_animation_unit_39()),
        entry!(0x00f4_59d0, start_animation_unit_40()),
        entry!(0x00f4_5c90, start_animation_unit_41()),
        entry!(0x00f4_7e00, start_animation_unit_42()),
        entry!(0x00f4_8090, start_animation_unit_43()),
        entry!(0x00f4_8450, start_animation_unit_44()),
        entry!(0x00f4_86b0, start_animation_unit_45()),
        entry!(0x00f4_8b60, start_animation_unit_46()),
        entry!(0x00f4_8dc0, start_animation_unit_47()),
        entry!(0x00f4_92f0, start_animation_unit_48()),
        entry!(0x00f4_95c0, start_animation_unit_49()),
        entry!(0x00f4_9820, start_animation_unit_50()),
        entry!(0x00f4_9f10, start_animation_unit_51()),
        entry!(0x00f4_a200, start_animation_unit_52()),
        entry!(0x00f4_a7f0, start_animation_unit_53()),
        entry!(0x00f4_ad00, start_animation_unit_54()),
        entry!(0x00f4_af80, start_animation_unit_55()),
        entry!(0x00f4_b6c0, start_animation_unit_56()),
        entry!(0x00f4_bb40, start_animation_unit_57()),
        entry!(0x00f4_c1b0, start_animation_unit_58()),
        entry!(0x00f4_c600, start_animation_unit_59()),
        entry!(0x00f4_cb90, start_animation_unit_60()),
        entry!(0x00f4_d030, start_animation_unit_61()),
        entry!(0x00f4_d990, start_animation_unit_62()),
        entry!(0x00f4_dbf0, start_animation_unit_63()),
        entry!(0x00f4_de50, start_animation_unit_64()),
        entry!(0x00f4_e310, start_animation_unit_65()),
        entry!(0x00f4_e790, start_animation_unit_66()),
        entry!(0x00f4_e9f0, start_animation_unit_67()),
        entry!(0x00f4_ed20, start_animation_unit_68()),
        entry!(0x00f4_ef80, start_animation_unit_69()),
        entry!(0x00f4_f240, start_animation_unit_70()),
        entry!(0x00f4_f5a0, start_animation_unit_71()),
        entry!(0x00f4_fa50, start_animation_unit_72()),
        entry!(0x00f5_0830, start_animation_unit_73()),
        entry!(0x00f5_0b70, start_animation_unit_74()),
        entry!(0x00f5_0dd0, start_animation_unit_75()),
        entry!(0x00f5_1030, start_animation_unit_76()),
        entry!(0x00f5_1450, start_animation_unit_77()),
        entry!(0x00f5_16b0, start_animation_unit_78()),
        entry!(0x00f5_1950, start_animation_unit_79()),
        entry!(0x00f5_19f0, construct_array_4()),
        entry!(0x00f5_1a20, construct_array_5()),
        entry!(0x00f5_1da0, start_animation_unit_80()),
        entry!(0x00f5_21e0, start_animation_unit_81()),
        entry!(0x00f5_2440, start_animation_unit_82()),
        entry!(0x00f5_26a0, start_animation_unit_83()),
        entry!(0x00f5_29e0, start_animation_unit_84()),
        entry!(0x00f5_2c70, start_animation_unit_85()),
        entry!(0x00f5_2ef0, start_animation_unit_86()),
        entry!(0x00f5_3160, start_animation_unit_87()),
        entry!(0x00f5_3420, start_animation_unit_88()),
        entry!(0x00f5_4340, start_animation_unit_89()),
        entry!(0x00f5_4850, start_animation_unit_90()),
        entry!(0x00f5_4af0, start_animation_unit_91()),
        entry!(0x00f5_4bf0, construct_array_6()),
        entry!(0x00f5_4e90, start_animation_unit_92()),
        entry!(0x00f5_51f0, start_animation_unit_93()),
        entry!(0x00f5_56b0, start_animation_unit_94()),
        entry!(0x00f5_5d30, start_animation_unit_95()),
        entry!(0x00f5_6090, start_animation_unit_96()),
        entry!(0x00f5_6310, start_animation_unit_97()),
        entry!(0x00f5_6570, start_animation_unit_98()),
        entry!(0x00f5_67d0, start_animation_unit_99()),
        entry!(0x00f5_6a80, start_animation_unit_100()),
        entry!(0x00f5_79c0, start_animation_unit_101()),
        entry!(0x00f5_7c20, start_animation_unit_102()),
        entry!(0x00f5_7eb0, start_animation_unit_103()),
        entry!(0x00f5_8110, start_animation_unit_104()),
        entry!(0x00f5_8370, start_animation_unit_105()),
        entry!(0x00f5_8a10, start_animation_unit_106()),
        entry!(0x00f5_8d10, start_animation_unit_107()),
        entry!(0x00f5_9030, start_animation_unit_108()),
        entry!(0x00f5_9410, start_animation_unit_109()),
        entry!(0x00f5_d7d0, start_animation_unit_110()),
        entry!(0x00f8_0d80, start_animation_unit_111()),
        entry!(0x00f8_1920, start_animation_unit_112()),
        entry!(0x00f8_2160, start_animation_unit_113()),
        entry!(0x00f8_23e0, start_animation_unit_114()),
        entry!(0x00f8_2e30, start_animation_unit_115()),
        entry!(0x00f8_3720, start_animation_unit_116()),
        entry!(0x00f8_39a0, start_animation_unit_117()),
        entry!(0x00f8_46b0, start_animation_unit_118()),
        entry!(0x00f8_4df0, start_animation_unit_119()),
        entry!(0x00f8_5050, start_animation_unit_120()),
        entry!(0x00f8_55a0, start_animation_unit_121()),
        entry!(0x00f8_5800, start_animation_unit_122()),
        entry!(0x00f8_5d00, start_animation_unit_123()),
        entry!(0x00f8_5fa0, start_animation_unit_124()),
        entry!(0x00f8_6220, start_animation_unit_125()),
        entry!(0x00f8_64a0, start_animation_unit_126()),
        entry!(0x00f8_75b0, start_animation_unit_127()),
        entry!(0x00f8_9500, start_animation_unit_128()),
        entry!(0x00f8_9990, start_animation_unit_129()),
        entry!(0x00f8_a070, start_animation_unit_130()),
        entry!(0x00f8_ac10, start_animation_unit_131()),
        entry!(0x00f8_b410, start_animation_unit_132()),
        entry!(0x00f8_b840, start_animation_unit_133()),
        entry!(0x00f8_c4d0, start_animation_unit_134()),
        entry!(0x00f8_c730, start_animation_unit_135()),
        entry!(0x00f8_cb70, start_animation_unit_136()),
        entry!(0x00f8_d720, start_animation_unit_137()),
        entry!(0x00f8_da60, start_animation_unit_138()),
        entry!(0x00f8_dce0, start_animation_unit_139()),
        entry!(0x00f8_df40, start_animation_unit_140()),
        entry!(0x00f8_e1e0, start_animation_unit_141()),
        entry!(0x00f8_e440, start_animation_unit_142()),
        entry!(0x00f8_e6e0, start_animation_unit_143()),
        entry!(0x00f8_e940, start_animation_unit_144()),
        entry!(0x00f8_eba0, start_animation_unit_145()),
        entry!(0x00f8_ee30, start_animation_unit_146()),
        entry!(0x00f8_f090, start_animation_unit_147()),
        entry!(0x00f8_f320, start_animation_unit_148()),
        entry!(0x00f8_f580, start_animation_unit_149()),
        entry!(0x00f8_f920, start_animation_unit_150()),
        entry!(0x00f8_fc90, start_animation_unit_151()),
        entry!(0x00f8_ff50, start_animation_unit_152()),
        entry!(0x00f9_01b0, start_animation_unit_153()),
        entry!(0x00f9_0460, start_animation_unit_154()),
        entry!(0x00f9_0940, start_animation_unit_155()),
        entry!(0x00f9_0c40, start_animation_unit_156()),
        entry!(0x00f9_0ec0, start_animation_unit_157()),
        entry!(0x00f9_11b0, start_animation_unit_158()),
        entry!(0x00f9_1450, start_animation_unit_159()),
        entry!(0x00f9_1750, start_animation_unit_160()),
        entry!(0x00f9_1aa0, start_animation_unit_161()),
        entry!(0x00f9_1d00, start_animation_unit_162()),
        entry!(0x00f9_1f60, start_animation_unit_163()),
        entry!(0x00f9_2200, start_animation_unit_164()),
        entry!(0x00f9_2460, start_animation_unit_165()),
        entry!(0x00f9_2700, start_animation_unit_166()),
        entry!(0x00f9_2980, start_animation_unit_167()),
        entry!(0x00f9_3020, start_animation_unit_168()),
        entry!(0x00f9_3280, start_animation_unit_169()),
        entry!(0x00f9_37a0, start_animation_unit_170()),
        entry!(0x00f9_3a00, start_animation_unit_171()),
        entry!(0x00f9_3c80, start_animation_unit_172()),
        entry!(0x00f9_3fb0, start_animation_unit_173()),
        entry!(0x00f9_4590, start_animation_unit_174()),
        entry!(0x00f9_4a30, start_animation_unit_175()),
        entry!(0x00f9_51a0, start_animation_unit_176()),
        entry!(0x00f9_5760, start_animation_unit_177()),
        entry!(0x00f9_5f60, start_animation_unit_178()),
        entry!(0x00f9_61c0, start_animation_unit_179()),
        entry!(0x00f9_6420, start_animation_unit_180()),
        entry!(0x00f9_6680, start_animation_unit_181()),
        entry!(0x00f9_6690, register_byte_1()),
        entry!(0x00f9_6900, start_animation_unit_182()),
        entry!(0x00f9_6c00, start_animation_unit_183()),
        entry!(0x00f9_6e90, start_animation_unit_184()),
        entry!(0x00f9_70f0, start_animation_unit_185()),
        entry!(0x00f9_7100, register_byte_2()),
        entry!(0x00f9_7370, start_animation_unit_186()),
        entry!(0x00f9_7380, register_byte_3()),
        entry!(0x00f9_75f0, start_animation_unit_187()),
        entry!(0x00f9_7600, register_byte_4()),
        entry!(0x00f9_7870, start_animation_unit_188()),
        entry!(0x00f9_7880, register_byte_5()),
        entry!(0x00f9_7af0, start_animation_unit_189()),
        entry!(0x00f9_7d50, start_animation_unit_190()),
        entry!(0x00f9_7d60, register_byte_6()),
        entry!(0x00f9_7fd0, start_animation_unit_191()),
        entry!(0x00f9_7fe0, register_byte_7()),
        entry!(0x00f9_8250, start_animation_unit_192()),
        entry!(0x00f9_8260, register_byte_8()),
        entry!(0x00f9_8280, register_byte_9()),
        entry!(0x00f9_82a0, register_byte_10()),
        entry!(0x00f9_82c0, register_byte_11()),
        entry!(0x00f9_8530, start_animation_unit_193()),
        entry!(0x00f9_8540, register_byte_12()),
        entry!(0x00f9_87b0, start_animation_unit_194()),
        entry!(0x00f9_87c0, register_byte_13()),
        entry!(0x00f9_8a30, start_animation_unit_195()),
        entry!(0x00f9_8a40, register_byte_14()),
        entry!(0x00f9_8cb0, start_animation_unit_196()),
        entry!(0x00f9_8cc0, register_byte_15()),
        entry!(0x00f9_8f30, start_animation_unit_197()),
        entry!(0x00f9_8f40, register_byte_16()),
        entry!(0x00f9_91b0, start_animation_unit_198()),
        entry!(0x00f9_91c0, register_byte_17()),
        entry!(0x00f9_9430, start_animation_unit_199()),
        entry!(0x00f9_9440, register_byte_18()),
        entry!(0x00f9_96b0, start_animation_unit_200()),
        entry!(0x00f9_96c0, register_byte_19()),
        entry!(0x00f9_9930, start_animation_unit_201()),
        entry!(0x00f9_9940, register_byte_20()),
        entry!(0x00f9_9bb0, start_animation_unit_202()),
        entry!(0x00f9_9bc0, register_byte_21()),
        entry!(0x00f9_9e30, start_animation_unit_203()),
        entry!(0x00f9_9e40, register_byte_22()),
        entry!(0x00f9_a0b0, start_animation_unit_204()),
        entry!(0x00f9_a310, start_animation_unit_205()),
        entry!(0x00f9_a570, start_animation_unit_206()),
        entry!(0x00f9_a7d0, start_animation_unit_207()),
        entry!(0x00f9_aa40, start_animation_unit_208()),
        entry!(0x00f9_adc0, start_animation_unit_209()),
        entry!(0x00f9_b040, start_animation_unit_210()),
        entry!(0x00f9_b2a0, start_animation_unit_211()),
        entry!(0x00f9_b520, start_animation_unit_212()),
        entry!(0x00f9_b780, start_animation_unit_213()),
        entry!(0x00f9_b9e0, start_animation_unit_214()),
        entry!(0x00f9_b9f0, register_byte_23()),
        entry!(0x00f9_bc60, start_animation_unit_215()),
        entry!(0x00f9_bf60, start_animation_unit_216()),
        entry!(0x00f9_bf70, register_byte_24()),
        entry!(0x00f9_c1e0, start_animation_unit_217()),
        entry!(0x00f9_c1f0, register_byte_25()),
        entry!(0x00f9_c460, start_animation_unit_218()),
        entry!(0x00f9_c470, register_byte_26()),
        entry!(0x00f9_c530, register_byte_27()),
        entry!(0x00f9_c7a0, start_animation_unit_219()),
        entry!(0x00f9_c7b0, register_byte_28()),
        entry!(0x00f9_ca20, start_animation_unit_220()),
        entry!(0x00f9_ca30, register_byte_29()),
        entry!(0x00f9_cca0, start_animation_unit_221()),
        entry!(0x00f9_ccb0, register_byte_30()),
        entry!(0x00f9_cf20, start_animation_unit_222()),
        entry!(0x00f9_cf30, register_byte_31()),
        entry!(0x00f9_d1a0, start_animation_unit_223()),
        entry!(0x00f9_d1b0, register_byte_32()),
        entry!(0x00f9_d420, start_animation_unit_224()),
        entry!(0x00f9_d430, register_byte_33()),
        entry!(0x00f9_d6a0, start_animation_unit_225()),
        entry!(0x00f9_d6b0, register_byte_34()),
        entry!(0x00f9_d920, start_animation_unit_226()),
        entry!(0x00f9_d930, register_byte_35()),
        entry!(0x00f9_db40, start_animation_unit_227()),
        entry!(0x00f9_e0a0, start_animation_unit_228()),
        entry!(0x00f9_e350, start_animation_unit_229()),
        entry!(0x00f9_e730, start_animation_unit_230()),
        entry!(0x00f9_ec20, construct_array_7()),
        entry!(0x00f9_efa0, start_animation_unit_231()),
        entry!(0x00f9_f240, start_animation_unit_232()),
        entry!(0x00f9_f5a0, start_animation_unit_233()),
        entry!(0x00f9_fa20, start_animation_unit_234()),
        entry!(0x00f9_fc80, start_animation_unit_235()),
        entry!(0x00f9_fee0, start_animation_unit_236()),
        entry!(0x00fa_01b0, start_animation_unit_237()),
        entry!(0x00fa_0410, start_animation_unit_238()),
        entry!(0x00fa_09e0, start_animation_unit_239()),
        entry!(0x00fa_0c40, start_animation_unit_240()),
        entry!(0x00fa_0ef0, start_animation_unit_241()),
        entry!(0x00fa_11f0, start_animation_unit_242()),
        entry!(0x00fa_1450, start_animation_unit_243()),
        entry!(0x00fa_1790, start_animation_unit_244()),
        entry!(0x00fa_1b20, start_animation_unit_245()),
        entry!(0x00fa_1d40, start_animation_unit_246()),
        entry!(0x00fa_2260, start_animation_unit_247()),
        entry!(0x00fa_3610, start_animation_unit_248()),
        entry!(0x00fa_38c0, start_animation_unit_249()),
        entry!(0x00fa_3b40, start_animation_unit_250()),
        entry!(0x00fa_3f30, start_animation_unit_251()),
        entry!(0x00fa_4290, start_animation_unit_252()),
        entry!(0x00fa_4ad0, start_animation_unit_253()),
        entry!(0x00fa_4d30, start_animation_unit_254()),
        entry!(0x00fa_4fc0, start_animation_unit_255()),
        entry!(0x00fa_52e0, start_animation_unit_256()),
        entry!(0x00fa_5640, start_animation_unit_257()),
        entry!(0x00fa_59c0, start_animation_unit_258()),
        entry!(0x00fa_5bc0, start_animation_unit_259()),
        entry!(0x00fa_5e80, start_animation_unit_260()),
        entry!(0x00fa_6240, start_animation_unit_261()),
        entry!(0x00fa_6560, start_animation_unit_262()),
        entry!(0x00fa_6800, start_animation_unit_263()),
        entry!(0x00fa_6a60, start_animation_unit_264()),
        entry!(0x00fa_6cc0, start_animation_unit_265()),
        entry!(0x00fa_7020, start_animation_unit_266()),
        entry!(0x00fa_7220, start_animation_unit_267()),
        entry!(0x00fa_76e0, start_animation_unit_268()),
        entry!(0x00fa_7940, start_animation_unit_269()),
        entry!(0x00fa_7c60, start_animation_unit_270()),
        entry!(0x00fa_7fb0, start_animation_unit_271()),
        entry!(0x00fa_8290, start_animation_unit_272()),
        entry!(0x00fa_8670, start_animation_unit_273()),
        entry!(0x00fa_94d0, start_animation_unit_274()),
        entry!(0x00fa_9730, start_animation_unit_275()),
        entry!(0x00fa_9b00, start_animation_unit_276()),
        entry!(0x00fa_9d70, start_animation_unit_277()),
        entry!(0x00fa_9fd0, start_animation_unit_278()),
        entry!(0x00fa_a230, start_animation_unit_279()),
        entry!(0x00fa_a4f0, start_animation_unit_280()),
        entry!(0x00fa_a8f0, start_animation_unit_281()),
        entry!(0x00fa_ac40, start_animation_unit_282()),
        entry!(0x00fa_b030, start_animation_unit_283()),
        entry!(0x00fa_b380, start_animation_unit_284()),
        entry!(0x00fa_b670, start_animation_unit_285()),
        entry!(0x00fa_bba0, start_animation_unit_286()),
        entry!(0x00fa_bf80, start_animation_unit_287()),
        entry!(0x00fa_c210, start_animation_unit_288()),
        entry!(0x00fa_c4e0, start_animation_unit_289()),
        entry!(0x00fa_c850, start_animation_unit_290()),
        entry!(0x00fa_cb20, start_animation_unit_291()),
        entry!(0x00fa_cd80, start_animation_unit_292()),
        entry!(0x00fa_cfe0, start_animation_unit_293()),
        entry!(0x00fa_d240, start_animation_unit_294()),
        entry!(0x00fa_d4a0, start_animation_unit_295()),
        entry!(0x00fa_d700, start_animation_unit_296()),
        entry!(0x00fa_d960, start_animation_unit_297()),
        entry!(0x00fa_db60, start_animation_unit_298()),
        entry!(0x00fa_deb0, start_animation_unit_299()),
        entry!(0x00fa_e110, start_animation_unit_300()),
        entry!(0x00fa_e510, start_animation_unit_301()),
        entry!(0x00fa_e7d0, start_animation_unit_302()),
        entry!(0x00fa_ea30, start_animation_unit_303()),
        entry!(0x00fa_ec30, start_animation_unit_304()),
        entry!(0x00fa_ef10, start_animation_unit_305()),
        entry!(0x00fa_f230, start_animation_unit_306()),
        entry!(0x00fa_f4f0, start_animation_unit_307()),
        entry!(0x00fa_f810, start_animation_unit_308()),
        entry!(0x00fa_fa70, start_animation_unit_309()),
        entry!(0x00fa_fd90, start_animation_unit_310()),
        entry!(0x00fb_0050, start_animation_unit_311()),
        entry!(0x00fb_0250, start_animation_unit_312()),
        entry!(0x00fb_04b0, start_animation_unit_313()),
        entry!(0x00fb_07d0, start_animation_unit_314()),
        entry!(0x00fb_0a30, start_animation_unit_315()),
        entry!(0x00fb_0c90, start_animation_unit_316()),
        entry!(0x00fb_1330, start_animation_unit_317()),
        entry!(0x00fb_1590, start_animation_unit_318()),
        entry!(0x00fb_17f0, start_animation_unit_319()),
        entry!(0x00fb_1a50, start_animation_unit_320()),
        entry!(0x00fb_1d10, start_animation_unit_321()),
        entry!(0x00fb_1f70, start_animation_unit_322()),
        entry!(0x00fb_21d0, start_animation_unit_323()),
        entry!(0x00fb_2490, start_animation_unit_324()),
        entry!(0x00fb_26f0, start_animation_unit_325()),
        entry!(0x00fb_2950, start_animation_unit_326()),
        entry!(0x00fb_2c10, start_animation_unit_327()),
        entry!(0x00fb_2e70, start_animation_unit_328()),
        entry!(0x00fb_3160, start_animation_unit_329()),
        entry!(0x00fb_3340, initialize_lock_1()),
        entry!(0x00fb_3700, initialize_lock_2()),
        entry!(0x00fb_54e0, initialize_lock_3()),
        entry!(0x00fb_5500, register_exit_1()),
        entry!(0x00fb_5670, initialize_lock_4()),
        entry!(0x00fb_56b0, register_exit_2()),
        entry!(0x00fb_5750, register_exit_3()),
        entry!(0x00fb_5780, register_exit_4()),
        entry!(0x00fb_5800, initialize_lock_5()),
        entry!(0x00fb_5890, initialize_lock_6()),
        entry!(0x00fb_5910, initialize_lock_7()),
        entry!(0x00fb_5990, register_exit_5()),
        entry!(0x00fb_5ae0, register_exit_6()),
        entry!(0x00fb_5bf0, register_exit_7()),
        entry!(0x00fb_5c40, register_exit_8()),
        entry!(0x00fb_5db0, register_exit_9()),
        entry!(0x00fb_6090, initialize_lock_8()),
        entry!(0x00fb_6150, register_exit_10()),
        entry!(0x00fb_6180, register_exit_11()),
        entry!(0x00fb_6340, register_exit_12()),
        entry!(0x00fb_64d0, register_exit_13()),
        entry!(0x00fb_6520, register_exit_14()),
        entry!(0x00fb_65d0, register_exit_15()),
        entry!(0x00fb_65e0, initialize_lock_9()),
        entry!(0x00fb_85c0, initialize_lock_10()),
        entry!(0x00fb_8770, initialize_lock_11()),
        entry!(0x00fb_9510, register_exit_16()),
        entry!(0x00fb_95f0, register_exit_17()),
        entry!(0x00fb_9600, register_exit_18()),
        entry!(0x00fb_9610, register_exit_19()),
        entry!(0x00fb_9620, register_exit_20()),
        entry!(0x00fb_9630, register_exit_21()),
        entry!(0x00fb_9640, register_exit_22()),
        entry!(0x00fb_9650, register_exit_23()),
        entry!(0x00fb_9660, register_exit_24()),
        entry!(0x00fb_9670, register_exit_25()),
        entry!(0x00fb_9680, register_exit_26()),
        entry!(0x00fb_9690, register_exit_27()),
        entry!(0x00fb_96a0, register_exit_28()),
        entry!(0x00fb_96b0, register_exit_29()),
        entry!(0x00fb_96c0, register_exit_30()),
        entry!(0x00fb_96d0, register_exit_31()),
        entry!(0x00fb_96e0, construct_array_8()),
        entry!(0x00fb_9710, register_exit_32()),
        entry!(0x00fb_9720, register_exit_33()),
        entry!(0x00fb_9730, register_exit_34()),
        entry!(0x00fb_9760, register_exit_35()),
        entry!(0x00fb_9770, register_exit_36()),
        entry!(0x00fb_9780, register_exit_37()),
        entry!(0x00fb_9790, register_exit_38()),
        entry!(0x00fb_9950, register_exit_39()),
        entry!(0x00fb_99a0, construct_array_9()),
        entry!(0x00fb_9b60, construct_array_10()),
        entry!(0x00fb_9b90, construct_array_11()),
        entry!(0x00fb_9bc0, construct_array_12()),
        entry!(0x00fb_9bf0, construct_array_13()),
        entry!(0x00fb_9c20, construct_array_14()),
        entry!(0x00fb_9c70, register_exit_40()),
        entry!(0x00fb_9ce0, construct_array_15()),
        entry!(0x00fb_9d10, construct_array_16()),
        entry!(0x00fb_a020, register_exit_41()),
        entry!(0x00fb_a030, register_exit_42()),
        entry!(0x00fb_a100, register_exit_43()),
        entry!(0x00fb_a2d0, register_exit_44()),
        entry!(0x00fb_a480, construct_array_17()),
        entry!(0x00fb_a4b0, construct_array_18()),
        entry!(0x00fb_a4e0, construct_array_19()),
        entry!(0x00fb_a6d0, register_exit_45()),
        entry!(0x00fb_a700, register_exit_46()),
        entry!(0x00fb_a750, register_exit_47()),
        entry!(0x00fb_a760, register_exit_48()),
        entry!(0x00fb_a770, register_exit_49()),
        entry!(0x00fb_a780, register_exit_50()),
        entry!(0x00fb_a790, register_exit_51()),
        entry!(0x00fb_a7a0, construct_array_20()),
        entry!(0x00fb_a7d0, construct_array_21()),
        entry!(0x00fb_a800, construct_array_22()),
        entry!(0x00fb_a830, construct_array_23()),
        entry!(0x00fb_a860, construct_array_24()),
        entry!(0x00fb_a890, construct_array_25()),
        entry!(0x00fb_a940, register_exit_52()),
        entry!(0x00fb_a950, register_exit_53()),
        entry!(0x00fb_a960, register_exit_54()),
        entry!(0x00fb_a970, register_exit_55()),
        entry!(0x00fb_aaf0, register_exit_56()),
        entry!(0x00fb_ab20, register_exit_57()),
        entry!(0x00fb_ac50, register_exit_58()),
        entry!(0x00fb_ac60, register_exit_59()),
        entry!(0x00fb_ac90, construct_array_26()),
        entry!(0x00fb_ace0, construct_array_27()),
        entry!(0x00fb_ad90, construct_array_28()),
        entry!(0x00fb_b110, initialize_lock_12()),
        entry!(0x00fb_b130, register_exit_60()),
        entry!(0x00fb_b7c0, initialize_lock_13()),
        entry!(0x00fb_c7c0, initialize_lock_14()),
        entry!(0x00fb_cd40, register_exit_61()),
        entry!(0x00fb_d590, initialize_lock_15()),
        entry!(0x00fb_d6d0, initialize_lock_16()),
        entry!(0x00fb_d9c0, initialize_lock_17()),
        entry!(0x00fb_dc70, register_exit_62()),
        entry!(0x00fb_ffd0, register_exit_63()),
        entry!(0x00fc_7190, register_exit_64()),
        entry!(0x00fc_72c0, register_exit_65()),
        entry!(0x00fc_73e0, initialize_lock_18()),
        entry!(0x00fc_7400, register_exit_66()),
        entry!(0x00fc_78bc, register_exit_67()),
        entry!(0x00fc_793c, register_exit_68()),
    ]
}
