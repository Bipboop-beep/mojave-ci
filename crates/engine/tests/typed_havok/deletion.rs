//! A destructor can change the stored size before the allocator sees it.
use super::{agent_world, hk_router, object, ret, Diff, Input};
use engine_core::{entry, Ptr};
use engine_typed::havok::{deletion, HAVOK};

const OBJECT_BYTES: u32 = 0x90;
const SIZE: u32 = 4;
const AFTER_DESTRUCTION: u16 = 0x8123;
const ALLOCATOR: u32 = 0x10;
const VIEWER_BASE: u32 = 0x00dd_cc60;

#[derive(Clone, Copy)]
enum Base {
    Body(u32),
    Viewer,
    Native,
    Jump(u32),
}

fn check_delete(diff: Diff, adjustment: u32, base: Base) {
    diff.family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ff81])])
        .setup(move |e, c| {
            agent_world(e);
            let router = hk_router(e);
            let heap = object(e, 8, &[], &[0]);
            e.mem.set_u32(router + ALLOCATOR, heap);
            let this = e.mem.alloc(OBJECT_BYTES);
            e.mem.set_u16(this + SIZE, 0x3456);
            match base {
                Base::Body(address) => {
                    e.register(address, |e, a| {
                        e.mem.set_u16(a[0] + SIZE, AFTER_DESTRUCTION);
                        ret(0x8910)
                    });
                }
                Base::Viewer => e.register(VIEWER_BASE, |_, _| ret(0)),
                Base::Native => {}
                Base::Jump(address) => {
                    e.register(address, |_, a| ret(a[0].rotate_left(11) ^ a[1]));
                }
            }
            vec![this + adjustment, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn deletion_from_00c68bc0() {
    check_delete(
        Diff::new(entry!(0x00c6_8bc0,deletion::bhk_world_cinfo_delete(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x0055_3540),
    );
    check_delete(
        Diff::new(entry!(0x00c7_e970,deletion::deleting_destructor_00c7e970(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00c7_dc40),
    );
    check_delete(
        Diff::new(entry!(0x00c9_9fb0,deletion::deleting_destructor_00c99fb0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00c9_9f10),
    );
    check_delete(
        Diff::new(entry!(0x00c9_d160,deletion::deleting_destructor_00c9d160(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d1_dff0),
    );
    check_delete(
        Diff::new(entry!(0x00c9_d460,deletion::deleting_destructor_00c9d460(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00c9_d3b0),
    );
    check_delete(
        Diff::new(entry!(0x00c9_d490,deletion::deleting_destructor_00c9d490(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00c9_cf60),
    );
    check_delete(
        Diff::new(entry!(0x00c9_e1b0,deletion::deleting_destructor_00c9e1b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00c9_db80),
    );
    check_delete(
        Diff::new(entry!(0x00c9_eb00,deletion::deleting_destructor_00c9eb00(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_8130),
    );
    check_delete(
        Diff::new(entry!(0x00ca_40f0,deletion::deleting_destructor_00ca40f0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00ca_3b90),
    );
    check_delete(
        Diff::new(entry!(0x00ca_9b10,deletion::deleting_destructor_00ca9b10(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cd_f7a0),
    );
    check_delete(
        Diff::new(entry!(0x00cb_17b0,deletion::deleting_destructor_00cb17b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cc_00e0),
    );
    check_delete(
        Diff::new(entry!(0x00cb_9220,deletion::deleting_destructor_00cb9220(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cb_8b40),
    );
    check_delete(
        Diff::new(entry!(0x00cb_c520,deletion::deleting_destructor_00cbc520(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cb_c4a0),
    );
    check_delete(
        Diff::new(entry!(0x00cc_07f0,deletion::deleting_destructor_00cc07f0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cc_0780),
    );
    check_delete(
        Diff::new(entry!(0x00cc_0dd0,deletion::deleting_destructor_00cc0dd0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cc_0ae0),
    );
    check_delete(
        Diff::new(entry!(0x00cc_9d80,deletion::deleting_destructor_00cc9d80(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d5_4960),
    );
    check_delete(
        Diff::new(entry!(0x00cd_1e40,deletion::deleting_destructor_00cd1e40(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cd_1970),
    );
    check_delete(
        Diff::new(entry!(0x00cd_2900,deletion::deleting_destructor_00cd2900(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cd_2690),
    );
    check_delete(
        Diff::new(entry!(0x00ce_29b0,deletion::deleting_destructor_00ce29b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00ce_2600),
    );
    check_delete(
        Diff::new(entry!(0x00ce_4ab0,deletion::deleting_destructor_00ce4ab0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00ce_29e0),
    );
    check_delete(
        Diff::new(entry!(0x00cf_2f60,deletion::deleting_destructor_00cf2f60(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cf_2bf0),
    );
    check_delete(
        Diff::new(entry!(0x00cf_4160,deletion::deleting_destructor_00cf4160(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cf_40b0),
    );
    check_delete(
        Diff::new(entry!(0x00cf_5890,deletion::deleting_destructor_00cf5890(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cf_5750),
    );
    check_delete(
        Diff::new(entry!(0x00cf_a7a0,deletion::deleting_destructor_00cfa7a0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cf_86d0),
    );
}

#[test]
fn deletion_from_00cfcc30() {
    check_delete(
        Diff::new(entry!(0x00cf_cc30,deletion::deleting_destructor_00cfcc30(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cf_c590),
    );
    check_delete(
        Diff::new(entry!(0x00cf_dae0,deletion::deleting_destructor_00cfdae0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cf_da50),
    );
    check_delete(
        Diff::new(entry!(0x00cf_db10,deletion::deleting_destructor_00cfdb10(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cf_d720),
    );
    check_delete(
        Diff::new(entry!(0x00d0_4320,deletion::deleting_destructor_00d04320(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_2da0),
    );
    check_delete(
        Diff::new(entry!(0x00d0_6c00,deletion::deleting_destructor_00d06c00(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_6640),
    );
    check_delete(
        Diff::new(entry!(0x00d0_7070,deletion::deleting_destructor_00d07070(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_6f70),
    );
    check_delete(
        Diff::new(entry!(0x00d0_78e0,deletion::deleting_destructor_00d078e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_7720),
    );
    check_delete(
        Diff::new(entry!(0x00d0_a240,deletion::deleting_destructor_00d0a240(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_8e80),
    );
    check_delete(
        Diff::new(entry!(0x00d0_adc0,deletion::deleting_destructor_00d0adc0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_a4f0),
    );
    check_delete(
        Diff::new(entry!(0x00d0_bbf0,deletion::deleting_destructor_00d0bbf0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_bb20),
    );
    check_delete(
        Diff::new(entry!(0x00d1_f9c0,deletion::deleting_destructor_00d1f9c0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d1_f780),
    );
    check_delete(
        Diff::new(entry!(0x00d2_62e0,deletion::deleting_destructor_00d262e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_4660),
    );
    check_delete(
        Diff::new(entry!(0x00d2_6880,deletion::deleting_destructor_00d26880(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_6760),
    );
    check_delete(
        Diff::new(entry!(0x00d2_7570,deletion::deleting_destructor_00d27570(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_7520),
    );
    check_delete(
        Diff::new(entry!(0x00d2_b710,deletion::deleting_destructor_00d2b710(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_b6b0),
    );
    check_delete(
        Diff::new(entry!(0x00d2_bca0,deletion::deleting_destructor_00d2bca0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_bc70),
    );
    check_delete(
        Diff::new(entry!(0x00d2_be00,deletion::deleting_destructor_00d2be00(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_bda0),
    );
    check_delete(
        Diff::new(entry!(0x00d2_bfd0,deletion::deleting_destructor_00d2bfd0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_bfb0),
    );
    check_delete(
        Diff::new(entry!(0x00d2_d3b0,deletion::deleting_destructor_00d2d3b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_cf00),
    );
    check_delete(
        Diff::new(entry!(0x00d2_f430,deletion::deleting_destructor_00d2f430(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_f380),
    );
    check_delete(
        Diff::new(entry!(0x00d4_6cc0,deletion::deleting_destructor_00d46cc0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_6c30),
    );
    check_delete(
        Diff::new(entry!(0x00d4_8370,deletion::deleting_destructor_00d48370(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_c250),
    );
    check_delete(
        Diff::new(entry!(0x00d4_9630,deletion::deleting_destructor_00d49630(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_96d0),
    );
    check_delete(
        Diff::new(entry!(0x00d4_ad20,deletion::deleting_destructor_00d4ad20(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_ac70),
    );
}

#[test]
fn deletion_from_00d4aec0() {
    check_delete(
        Diff::new(entry!(0x00d4_aec0,deletion::deleting_destructor_00d4aec0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_9cb0),
    );
    check_delete(
        Diff::new(entry!(0x00d4_b120,deletion::deleting_destructor_00d4b120(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_af60),
    );
    check_delete(
        Diff::new(entry!(0x00d4_bd30,deletion::deleting_destructor_00d4bd30(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_bc00),
    );
    check_delete(
        Diff::new(entry!(0x00d4_be00,deletion::deleting_destructor_00d4be00(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_b400),
    );
    check_delete(
        Diff::new(entry!(0x00d4_c8e0,deletion::deleting_destructor_00d4c8e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dc_ecc0),
    );
    check_delete(
        Diff::new(entry!(0x00d4_d950,deletion::deleting_destructor_00d4d950(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d2_b2b0),
    );
    check_delete(
        Diff::new(entry!(0x00d4_de00,deletion::deleting_destructor_00d4de00(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00cf_4de0),
    );
    check_delete(
        Diff::new(entry!(0x00d4_ffd0,deletion::deleting_destructor_00d4ffd0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_f8d0),
    );
    check_delete(
        Diff::new(entry!(0x00d5_16f0,deletion::deleting_destructor_00d516f0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d5_0c50),
    );
    check_delete(
        Diff::new(entry!(0x00d5_4150,deletion::deleting_destructor_00d54150(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d5_3e30),
    );
    check_delete(
        Diff::new(entry!(0x00d5_4930,deletion::deleting_destructor_00d54930(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d5_43e0),
    );
    check_delete(
        Diff::new(entry!(0x00d5_7120,deletion::deleting_destructor_00d57120(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d5_6e00),
    );
    check_delete(
        Diff::new(entry!(0x00d5_8ce0,deletion::deleting_destructor_00d58ce0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00da_2560),
    );
    check_delete(
        Diff::new(entry!(0x00d5_e850,deletion::deleting_destructor_00d5e850(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d5_e7c0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_1260,deletion::deleting_destructor_00d61260(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_10e0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_2ec0,deletion::deleting_destructor_00d62ec0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_2720),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3250,deletion::deleting_destructor_00d63250(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_2fe0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3450,deletion::deleting_destructor_00d63450(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_3340),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3e10,deletion::deleting_destructor_00d63e10(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_3cb0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_49c0,deletion::deleting_destructor_00d649c0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_48c0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_5220,deletion::deleting_destructor_00d65220(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_4ae0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6220,deletion::deleting_destructor_00d66220(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_6080),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6b60,deletion::deleting_destructor_00d66b60(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_6490),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6f00,deletion::deleting_destructor_00d66f00(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_6cd0),
    );
}

#[test]
fn deletion_from_00d67930() {
    check_delete(
        Diff::new(entry!(0x00d6_7930,deletion::deleting_destructor_00d67930(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_7250),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8230,deletion::deleting_destructor_00d68230(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_7fa0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8740,deletion::deleting_destructor_00d68740(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_8350),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8910,deletion::deleting_destructor_00d68910(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00de_2a40),
    );
    check_delete(
        Diff::new(entry!(0x00d6_91d0,deletion::deleting_destructor_00d691d0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_90d0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_9af0,deletion::deleting_destructor_00d69af0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_9920),
    );
    check_delete(
        Diff::new(entry!(0x00d6_a1f0,deletion::deleting_destructor_00d6a1f0(Ptr,u8) -> Ptr)),
        0,
        Base::Viewer,
    );
    check_delete(
        Diff::new(entry!(0x00d6_a8b0,deletion::deleting_destructor_00d6a8b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_a750),
    );
    check_delete(
        Diff::new(entry!(0x00d6_ada0,deletion::deleting_destructor_00d6ada0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_ac40),
    );
    check_delete(
        Diff::new(entry!(0x00d7_f060,deletion::deleting_destructor_00d7f060(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d7_6940),
    );
    check_delete(
        Diff::new(entry!(0x00d8_8000,deletion::deleting_destructor_00d88000(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d8_7bf0),
    );
    check_delete(
        Diff::new(entry!(0x00d9_7100,deletion::deleting_destructor_00d97100(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d9_70c0),
    );
    check_delete(
        Diff::new(entry!(0x00d9_ee20,deletion::deleting_destructor_00d9ee20(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d0_b0d0),
    );
    check_delete(
        Diff::new(entry!(0x00d9_fc70,deletion::deleting_destructor_00d9fc70(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d9_fb30),
    );
    check_delete(
        Diff::new(entry!(0x00da_0860,deletion::deleting_destructor_00da0860(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_67d0),
    );
    check_delete(
        Diff::new(entry!(0x00da_2d70,deletion::deleting_destructor_00da2d70(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00da_2930),
    );
    check_delete(
        Diff::new(entry!(0x00da_33d0,deletion::deleting_destructor_00da33d0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00da_3080),
    );
    check_delete(
        Diff::new(entry!(0x00db_a580,deletion::deleting_destructor_00dba580(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00db_85e0),
    );
    check_delete(
        Diff::new(entry!(0x00db_c640,deletion::deleting_destructor_00dbc640(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00db_b3f0),
    );
    check_delete(
        Diff::new(entry!(0x00db_d7f0,deletion::deleting_destructor_00dbd7f0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00db_c6e0),
    );
    check_delete(
        Diff::new(entry!(0x00db_e760,deletion::deleting_destructor_00dbe760(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00db_df60),
    );
    check_delete(
        Diff::new(entry!(0x00dc_0f80,deletion::deleting_destructor_00dc0f80(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dc_0f20),
    );
    check_delete(
        Diff::new(entry!(0x00dc_9a20,deletion::deleting_destructor_00dc9a20(Ptr,u8) -> Ptr)),
        0,
        Base::Native,
    );
    check_delete(
        Diff::new(entry!(0x00dc_a190,deletion::deleting_destructor_00dca190(Ptr,u8) -> Ptr)),
        0,
        Base::Native,
    );
}

#[test]
fn deletion_from_00dca720() {
    check_delete(
        Diff::new(entry!(0x00dc_a720,deletion::deleting_destructor_00dca720(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dc_a6b0),
    );
    check_delete(
        Diff::new(entry!(0x00dc_b960,deletion::deleting_destructor_00dcb960(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dc_b890),
    );
    check_delete(
        Diff::new(entry!(0x00dc_bf90,deletion::deleting_destructor_00dcbf90(Ptr,u8) -> Ptr)),
        0,
        Base::Native,
    );
    check_delete(
        Diff::new(entry!(0x00dc_c100,deletion::deleting_destructor_00dcc100(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dc_bfc0),
    );
    check_delete(
        Diff::new(entry!(0x00dc_ca30,deletion::deleting_destructor_00dcca30(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dc_c160),
    );
    check_delete(
        Diff::new(entry!(0x00dc_d480,deletion::deleting_destructor_00dcd480(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d4_bd60),
    );
    check_delete(
        Diff::new(entry!(0x00dc_e9e0,deletion::deleting_destructor_00dce9e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_5d10),
    );
    check_delete(
        Diff::new(entry!(0x00dd_0630,deletion::deleting_destructor_00dd0630(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_05c0),
    );
    check_delete(
        Diff::new(entry!(0x00dd_55a0,deletion::deleting_destructor_00dd55a0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_51d0),
    );
    check_delete(
        Diff::new(entry!(0x00dd_5de0,deletion::deleting_destructor_00dd5de0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_5d90),
    );
    check_delete(
        Diff::new(entry!(0x00dd_9210,deletion::deleting_destructor_00dd9210(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_91f0),
    );
    check_delete(
        Diff::new(entry!(0x00dd_9580,deletion::deleting_destructor_00dd9580(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_94c0),
    );
    check_delete(
        Diff::new(entry!(0x00dd_a660,deletion::deleting_destructor_00dda660(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_9d20),
    );
    check_delete(
        Diff::new(entry!(0x00dd_abb0,deletion::deleting_destructor_00ddabb0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00d6_0590),
    );
    check_delete(
        Diff::new(entry!(0x00dd_bed0,deletion::deleting_destructor_00ddbed0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_b670),
    );
    check_delete(
        Diff::new(entry!(0x00dd_c840,deletion::deleting_destructor_00ddc840(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_c0b0),
    );
    check_delete(
        Diff::new(entry!(0x00dd_cc10,deletion::deleting_destructor_00ddcc10(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_cb50),
    );
    check_delete(
        Diff::new(entry!(0x00dd_cd70,deletion::deleting_destructor_00ddcd70(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_cc60),
    );
    check_delete(
        Diff::new(entry!(0x00dd_fb40,deletion::deleting_destructor_00ddfb40(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00dd_f240),
    );
    check_delete(
        Diff::new(entry!(0x00de_ef10,deletion::deleting_destructor_00deef10(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00de_e7d0),
    );
    check_delete(
        Diff::new(entry!(0x00de_f500,deletion::deleting_destructor_00def500(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00de_f160),
    );
    check_delete(
        Diff::new(entry!(0x00df_b7b0,deletion::deleting_destructor_00dfb7b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_b720),
    );
    check_delete(
        Diff::new(entry!(0x00df_b8e0,deletion::deleting_destructor_00dfb8e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_45a0),
    );
    check_delete(
        Diff::new(entry!(0x00df_bd40,deletion::deleting_destructor_00dfbd40(Ptr,u8) -> Ptr)),
        0,
        Base::Native,
    );
}

#[test]
fn deletion_from_00dfbd80() {
    check_delete(
        Diff::new(entry!(0x00df_bd80,deletion::deleting_destructor_00dfbd80(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_6b80),
    );
    check_delete(
        Diff::new(entry!(0x00df_be50,deletion::deleting_destructor_00dfbe50(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_8bf0),
    );
    check_delete(
        Diff::new(entry!(0x00df_bff0,deletion::deleting_destructor_00dfbff0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_bf70),
    );
    check_delete(
        Diff::new(entry!(0x00df_c1e0,deletion::deleting_destructor_00dfc1e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_c150),
    );
    check_delete(
        Diff::new(entry!(0x00df_c330,deletion::deleting_destructor_00dfc330(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_a360),
    );
    check_delete(
        Diff::new(entry!(0x00df_c490,deletion::deleting_destructor_00dfc490(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_a3d0),
    );
    check_delete(
        Diff::new(entry!(0x00df_c540,deletion::deleting_destructor_00dfc540(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_ad80),
    );
    check_delete(
        Diff::new(entry!(0x00df_d080,deletion::deleting_destructor_00dfd080(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_cfd0),
    );
    check_delete(
        Diff::new(entry!(0x00df_d8d0,deletion::deleting_destructor_00dfd8d0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_eaa0),
    );
    check_delete(
        Diff::new(entry!(0x00df_d900,deletion::deleting_destructor_00dfd900(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_ed80),
    );
    check_delete(
        Diff::new(entry!(0x00df_d9e0,deletion::deleting_destructor_00dfd9e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_f110),
    );
    check_delete(
        Diff::new(entry!(0x00df_dc10,deletion::deleting_destructor_00dfdc10(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_db90),
    );
    check_delete(
        Diff::new(entry!(0x00df_dcf0,deletion::deleting_destructor_00dfdcf0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_dc40),
    );
    check_delete(
        Diff::new(entry!(0x00df_e050,deletion::deleting_destructor_00dfe050(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_dfe0),
    );
    check_delete(
        Diff::new(entry!(0x00df_e3e0,deletion::deleting_destructor_00dfe3e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_e360),
    );
    check_delete(
        Diff::new(entry!(0x00df_e4b0,deletion::deleting_destructor_00dfe4b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_0fd0),
    );
    check_delete(
        Diff::new(entry!(0x00df_e6b0,deletion::deleting_destructor_00dfe6b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_1e20),
    );
    check_delete(
        Diff::new(entry!(0x00df_e940,deletion::deleting_destructor_00dfe940(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_e720),
    );
    check_delete(
        Diff::new(entry!(0x00df_ea70,deletion::deleting_destructor_00dfea70(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_e9e0),
    );
    check_delete(
        Diff::new(entry!(0x00df_eb10,deletion::deleting_destructor_00dfeb10(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_1fc0),
    );
    check_delete(
        Diff::new(entry!(0x00df_eb80,deletion::deleting_destructor_00dfeb80(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_2740),
    );
    check_delete(
        Diff::new(entry!(0x00df_edb0,deletion::deleting_destructor_00dfedb0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_ed30),
    );
    check_delete(
        Diff::new(entry!(0x00df_f080,deletion::deleting_destructor_00dff080(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_f010),
    );
    check_delete(
        Diff::new(entry!(0x00df_f810,deletion::deleting_destructor_00dff810(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_f6a0),
    );
}

#[test]
fn deletion_from_00dff840() {
    check_delete(
        Diff::new(entry!(0x00df_f840,deletion::deleting_destructor_00dff840(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_f730),
    );
    check_delete(
        Diff::new(entry!(0x00df_f930,deletion::deleting_destructor_00dff930(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_6900),
    );
    check_delete(
        Diff::new(entry!(0x00df_fb00,deletion::deleting_destructor_00dffb00(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_6b80),
    );
    check_delete(
        Diff::new(entry!(0x00df_fd50,deletion::deleting_destructor_00dffd50(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00df_fca0),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0070,deletion::deleting_destructor_00e00070(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_0000),
    );
    check_delete(
        Diff::new(entry!(0x00e0_08e0,deletion::deleting_destructor_00e008e0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_0830),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0990,deletion::deleting_destructor_00e00990(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_8740),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0c40,deletion::deleting_destructor_00e00c40(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_8a80),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0e40,deletion::deleting_destructor_00e00e40(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_0dd0),
    );
    check_delete(
        Diff::new(entry!(0x00e0_1010,deletion::deleting_destructor_00e01010(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_90d0),
    );
    check_delete(
        Diff::new(entry!(0x00e0_12f0,deletion::deleting_destructor_00e012f0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_9f40),
    );
    check_delete(
        Diff::new(entry!(0x00e0_14d0,deletion::deleting_destructor_00e014d0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_a460),
    );
    check_delete(
        Diff::new(entry!(0x00e0_17a0,deletion::deleting_destructor_00e017a0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_1750),
    );
    check_delete(
        Diff::new(entry!(0x00e0_19a0,deletion::deleting_destructor_00e019a0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_1900),
    );
    check_delete(
        Diff::new(entry!(0x00e0_1ac0,deletion::deleting_destructor_00e01ac0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_1a50),
    );
    check_delete(
        Diff::new(entry!(0x00e0_1be0,deletion::deleting_destructor_00e01be0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_1b30),
    );
    check_delete(
        Diff::new(entry!(0x00e0_1ca0,deletion::deleting_destructor_00e01ca0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_a750),
    );
    check_delete(
        Diff::new(entry!(0x00e0_1dd0,deletion::deleting_destructor_00e01dd0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_1d40),
    );
    check_delete(
        Diff::new(entry!(0x00e0_2090,deletion::deleting_destructor_00e02090(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_1f70),
    );
    check_delete(
        Diff::new(entry!(0x00e0_2230,deletion::deleting_destructor_00e02230(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_21d0),
    );
    check_delete(
        Diff::new(entry!(0x00e0_2430,deletion::deleting_destructor_00e02430(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_23c0),
    );
    check_delete(
        Diff::new(entry!(0x00e0_2e40,deletion::deleting_destructor_00e02e40(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_2c70),
    );
    check_delete(
        Diff::new(entry!(0x00e0_49d0,deletion::deleting_destructor_00e049d0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_3160),
    );
    check_delete(
        Diff::new(entry!(0x00e0_5090,deletion::deleting_destructor_00e05090(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_4f80),
    );
}

#[test]
fn deletion_from_00e05970() {
    check_delete(
        Diff::new(entry!(0x00e0_5970,deletion::deleting_destructor_00e05970(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_57c0),
    );
    check_delete(
        Diff::new(entry!(0x00e0_5bf0,deletion::deleting_destructor_00e05bf0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_5bb0),
    );
    check_delete(
        Diff::new(entry!(0x00e0_66c0,deletion::deleting_destructor_00e066c0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_6650),
    );
    check_delete(
        Diff::new(entry!(0x00e0_9640,deletion::deleting_destructor_00e09640(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_9450),
    );
    check_delete(
        Diff::new(entry!(0x00e0_ac80,deletion::deleting_destructor_00e0ac80(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e0_9bd0),
    );
    check_delete(
        Diff::new(entry!(0x00e2_4f70,deletion::deleting_destructor_00e24f70(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e1_8a50),
    );
    check_delete(
        Diff::new(entry!(0x00e2_f210,deletion::deleting_destructor_00e2f210(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e2_ea40),
    );
    check_delete(
        Diff::new(entry!(0x00e2_f240,deletion::deleting_destructor_00e2f240(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e2_ec00),
    );
    check_delete(
        Diff::new(entry!(0x00e3_4920,deletion::deleting_destructor_00e34920(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_4820),
    );
    check_delete(
        Diff::new(entry!(0x00e3_b4a0,deletion::deleting_destructor_00e3b4a0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_b0a0),
    );
    check_delete(
        Diff::new(entry!(0x00e3_c210,deletion::deleting_destructor_00e3c210(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_b9a0),
    );
    check_delete(
        Diff::new(entry!(0x00e3_deb0,deletion::deleting_destructor_00e3deb0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_dc50),
    );
    check_delete(
        Diff::new(entry!(0x00e3_e7b0,deletion::deleting_destructor_00e3e7b0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_e760),
    );
    check_delete(
        Diff::new(entry!(0x00e3_f8a0,deletion::deleting_destructor_00e3f8a0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e3_f820),
    );
    check_delete(
        Diff::new(entry!(0x00e4_1050,deletion::deleting_destructor_00e41050(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_0cb0),
    );
    check_delete(
        Diff::new(entry!(0x00e4_50c0,deletion::deleting_destructor_00e450c0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_4e70),
    );
    check_delete(
        Diff::new(entry!(0x00e4_50f0,deletion::deleting_destructor_00e450f0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_5040),
    );
    check_delete(
        Diff::new(entry!(0x00e4_6750,deletion::deleting_destructor_00e46750(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_66e0),
    );
    check_delete(
        Diff::new(entry!(0x00e4_73c0,deletion::deleting_destructor_00e473c0(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_7020),
    );
    check_delete(
        Diff::new(entry!(0x00e4_ae20,deletion::deleting_destructor_00e4ae20(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_ad10),
    );
    check_delete(
        Diff::new(entry!(0x00e4_af10,deletion::deleting_destructor_00e4af10(Ptr,u8) -> Ptr)),
        0,
        Base::Body(0x00e4_ae90),
    );
}

#[test]
fn adjustment_from_00ca4510() {
    check_delete(
        Diff::new(entry!(0x00ca_4510,deletion::adjust_and_delete_00ca4510(Ptr,u32) -> u32)),
        0x10,
        Base::Jump(0x00ca_4a90),
    );
    check_delete(
        Diff::new(entry!(0x00cb_fc00,deletion::adjust_and_delete_00cbfc00(Ptr,u32) -> u32)),
        0x10,
        Base::Jump(0x00df_f470),
    );
    check_delete(
        Diff::new(entry!(0x00cd_28a0,deletion::adjust_and_delete_00cd28a0(Ptr,u32) -> u32)),
        0x58,
        Base::Body(0x00cd_2690),
    );
    check_delete(
        Diff::new(entry!(0x00cd_28b0,deletion::adjust_and_delete_00cd28b0(Ptr,u32) -> u32)),
        0x5c,
        Base::Body(0x00cd_2690),
    );
    check_delete(
        Diff::new(entry!(0x00cd_28c0,deletion::adjust_and_delete_00cd28c0(Ptr,u32) -> u32)),
        0x60,
        Base::Body(0x00cd_2690),
    );
    check_delete(
        Diff::new(entry!(0x00cd_28d0,deletion::adjust_and_delete_00cd28d0(Ptr,u32) -> u32)),
        0x64,
        Base::Body(0x00cd_2690),
    );
    check_delete(
        Diff::new(entry!(0x00cd_28e0,deletion::adjust_and_delete_00cd28e0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00cd_2690),
    );
    check_delete(
        Diff::new(entry!(0x00cd_28f0,deletion::adjust_and_delete_00cd28f0(Ptr,u32) -> u32)),
        0x68,
        Base::Body(0x00cd_2690),
    );
    check_delete(
        Diff::new(entry!(0x00cf_5820,deletion::adjust_and_delete_00cf5820(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00cf_5750),
    );
    check_delete(
        Diff::new(entry!(0x00d0_a1d0,deletion::adjust_and_delete_00d0a1d0(Ptr,u32) -> u32)),
        0x4,
        Base::Jump(0x00d0_a1a0),
    );
    check_delete(
        Diff::new(entry!(0x00d0_a200,deletion::adjust_and_delete_00d0a200(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00d0_8e80),
    );
    check_delete(
        Diff::new(entry!(0x00d0_a210,deletion::adjust_and_delete_00d0a210(Ptr,u32) -> u32)),
        0x18,
        Base::Body(0x00d0_8e80),
    );
    check_delete(
        Diff::new(entry!(0x00d0_a220,deletion::adjust_and_delete_00d0a220(Ptr,u32) -> u32)),
        0x1c,
        Base::Body(0x00d0_8e80),
    );
    check_delete(
        Diff::new(entry!(0x00d0_a230,deletion::adjust_and_delete_00d0a230(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d0_8e80),
    );
    check_delete(
        Diff::new(entry!(0x00d0_ada0,deletion::adjust_and_delete_00d0ada0(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00d0_a4f0),
    );
    check_delete(
        Diff::new(entry!(0x00d0_adb0,deletion::adjust_and_delete_00d0adb0(Ptr,u32) -> u32)),
        0x18,
        Base::Body(0x00d0_a4f0),
    );
    check_delete(
        Diff::new(entry!(0x00d0_b1c0,deletion::adjust_and_delete_00d0b1c0(Ptr,u32) -> u32)),
        0x8,
        Base::Jump(0x00d0_b1e0),
    );
    check_delete(
        Diff::new(entry!(0x00d0_b1d0,deletion::adjust_and_delete_00d0b1d0(Ptr,u32) -> u32)),
        0xc,
        Base::Jump(0x00d0_b1e0),
    );
    check_delete(
        Diff::new(entry!(0x00d0_bbc0,deletion::adjust_and_delete_00d0bbc0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d0_bb20),
    );
    check_delete(
        Diff::new(entry!(0x00d0_bbd0,deletion::adjust_and_delete_00d0bbd0(Ptr,u32) -> u32)),
        0xc,
        Base::Body(0x00d0_bb20),
    );
    check_delete(
        Diff::new(entry!(0x00d0_bbe0,deletion::adjust_and_delete_00d0bbe0(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00d0_bb20),
    );
    check_delete(
        Diff::new(entry!(0x00d2_6870,deletion::adjust_and_delete_00d26870(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00d2_6760),
    );
    check_delete(
        Diff::new(entry!(0x00d4_ad50,deletion::adjust_and_delete_00d4ad50(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00d4_9cb0),
    );
    check_delete(
        Diff::new(entry!(0x00d4_bdf0,deletion::adjust_and_delete_00d4bdf0(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00d4_b400),
    );
}

#[test]
fn adjustment_from_00d57110() {
    check_delete(
        Diff::new(entry!(0x00d5_7110,deletion::adjust_and_delete_00d57110(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00d5_6e00),
    );
    check_delete(
        Diff::new(entry!(0x00d5_e840,deletion::adjust_and_delete_00d5e840(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00d5_e7c0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_1220,deletion::adjust_and_delete_00d61220(Ptr,u32) -> u32)),
        0xc,
        Base::Body(0x00d6_10e0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_1230,deletion::adjust_and_delete_00d61230(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_10e0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_2e90,deletion::adjust_and_delete_00d62e90(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_2720),
    );
    check_delete(
        Diff::new(entry!(0x00d6_2ea0,deletion::adjust_and_delete_00d62ea0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_2720),
    );
    check_delete(
        Diff::new(entry!(0x00d6_2eb0,deletion::adjust_and_delete_00d62eb0(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_2720),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3230,deletion::adjust_and_delete_00d63230(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_2fe0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3240,deletion::adjust_and_delete_00d63240(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_2fe0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3430,deletion::adjust_and_delete_00d63430(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_3340),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3440,deletion::adjust_and_delete_00d63440(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_3340),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3dd0,deletion::adjust_and_delete_00d63dd0(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_3cb0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3de0,deletion::adjust_and_delete_00d63de0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_3cb0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3df0,deletion::adjust_and_delete_00d63df0(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_3cb0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_3e00,deletion::adjust_and_delete_00d63e00(Ptr,u32) -> u32)),
        0x2c,
        Base::Body(0x00d6_3cb0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_4980,deletion::adjust_and_delete_00d64980(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_48c0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_4990,deletion::adjust_and_delete_00d64990(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_48c0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_49a0,deletion::adjust_and_delete_00d649a0(Ptr,u32) -> u32)),
        0x2c,
        Base::Body(0x00d6_48c0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_49b0,deletion::adjust_and_delete_00d649b0(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_48c0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_51f0,deletion::adjust_and_delete_00d651f0(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_4ae0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_5200,deletion::adjust_and_delete_00d65200(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_4ae0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_5210,deletion::adjust_and_delete_00d65210(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_4ae0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_61e0,deletion::adjust_and_delete_00d661e0(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_6080),
    );
    check_delete(
        Diff::new(entry!(0x00d6_61f0,deletion::adjust_and_delete_00d661f0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_6080),
    );
}

#[test]
fn adjustment_from_00d66200() {
    check_delete(
        Diff::new(entry!(0x00d6_6200,deletion::adjust_and_delete_00d66200(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_6080),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6210,deletion::adjust_and_delete_00d66210(Ptr,u32) -> u32)),
        0x2c,
        Base::Body(0x00d6_6080),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6b20,deletion::adjust_and_delete_00d66b20(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_6490),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6b30,deletion::adjust_and_delete_00d66b30(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_6490),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6b40,deletion::adjust_and_delete_00d66b40(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_6490),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6b50,deletion::adjust_and_delete_00d66b50(Ptr,u32) -> u32)),
        0x2c,
        Base::Body(0x00d6_6490),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6ee0,deletion::adjust_and_delete_00d66ee0(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_6cd0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_6ef0,deletion::adjust_and_delete_00d66ef0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_6cd0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_78f0,deletion::adjust_and_delete_00d678f0(Ptr,u32) -> u32)),
        0x2c,
        Base::Body(0x00d6_7250),
    );
    check_delete(
        Diff::new(entry!(0x00d6_7900,deletion::adjust_and_delete_00d67900(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_7250),
    );
    check_delete(
        Diff::new(entry!(0x00d6_7910,deletion::adjust_and_delete_00d67910(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_7250),
    );
    check_delete(
        Diff::new(entry!(0x00d6_7920,deletion::adjust_and_delete_00d67920(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_7250),
    );
    check_delete(
        Diff::new(entry!(0x00d6_81e0,deletion::adjust_and_delete_00d681e0(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_7fa0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_81f0,deletion::adjust_and_delete_00d681f0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_7fa0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8200,deletion::adjust_and_delete_00d68200(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_7fa0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8210,deletion::adjust_and_delete_00d68210(Ptr,u32) -> u32)),
        0x2c,
        Base::Body(0x00d6_7fa0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8220,deletion::adjust_and_delete_00d68220(Ptr,u32) -> u32)),
        0x30,
        Base::Body(0x00d6_7fa0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8710,deletion::adjust_and_delete_00d68710(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_8350),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8720,deletion::adjust_and_delete_00d68720(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_8350),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8730,deletion::adjust_and_delete_00d68730(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_8350),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8830,deletion::adjust_and_delete_00d68830(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00de_2a40),
    );
    check_delete(
        Diff::new(entry!(0x00d6_8900,deletion::adjust_and_delete_00d68900(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00de_2a40),
    );
    check_delete(
        Diff::new(entry!(0x00d6_9190,deletion::adjust_and_delete_00d69190(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_90d0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_91a0,deletion::adjust_and_delete_00d691a0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_90d0),
    );
}

#[test]
fn adjustment_from_00d691b0() {
    check_delete(
        Diff::new(entry!(0x00d6_91b0,deletion::adjust_and_delete_00d691b0(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_90d0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_91c0,deletion::adjust_and_delete_00d691c0(Ptr,u32) -> u32)),
        0x2c,
        Base::Body(0x00d6_90d0),
    );
    check_delete(
        Diff::new(entry!(0x00d6_9ac0,deletion::adjust_and_delete_00d69ac0(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_9920),
    );
    check_delete(
        Diff::new(entry!(0x00d6_9ad0,deletion::adjust_and_delete_00d69ad0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_9920),
    );
    check_delete(
        Diff::new(entry!(0x00d6_9ae0,deletion::adjust_and_delete_00d69ae0(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_9920),
    );
    check_delete(
        Diff::new(entry!(0x00d6_a1b0,deletion::adjust_and_delete_00d6a1b0(Ptr,u32) -> u32)),
        0x8,
        Base::Viewer,
    );
    check_delete(
        Diff::new(entry!(0x00d6_a1c0,deletion::adjust_and_delete_00d6a1c0(Ptr,u32) -> u32)),
        0x28,
        Base::Viewer,
    );
    check_delete(
        Diff::new(entry!(0x00d6_a1d0,deletion::adjust_and_delete_00d6a1d0(Ptr,u32) -> u32)),
        0x2c,
        Base::Viewer,
    );
    check_delete(
        Diff::new(entry!(0x00d6_a1e0,deletion::adjust_and_delete_00d6a1e0(Ptr,u32) -> u32)),
        0x20,
        Base::Viewer,
    );
    check_delete(
        Diff::new(entry!(0x00d6_a880,deletion::adjust_and_delete_00d6a880(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_a750),
    );
    check_delete(
        Diff::new(entry!(0x00d6_a890,deletion::adjust_and_delete_00d6a890(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_a750),
    );
    check_delete(
        Diff::new(entry!(0x00d6_a8a0,deletion::adjust_and_delete_00d6a8a0(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_a750),
    );
    check_delete(
        Diff::new(entry!(0x00d6_ad70,deletion::adjust_and_delete_00d6ad70(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00d6_ac40),
    );
    check_delete(
        Diff::new(entry!(0x00d6_ad80,deletion::adjust_and_delete_00d6ad80(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d6_ac40),
    );
    check_delete(
        Diff::new(entry!(0x00d6_ad90,deletion::adjust_and_delete_00d6ad90(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00d6_ac40),
    );
    check_delete(
        Diff::new(entry!(0x00d8_7fc0,deletion::adjust_and_delete_00d87fc0(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00d8_7bf0),
    );
    check_delete(
        Diff::new(entry!(0x00d8_7fd0,deletion::adjust_and_delete_00d87fd0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d8_7bf0),
    );
    check_delete(
        Diff::new(entry!(0x00d8_7fe0,deletion::adjust_and_delete_00d87fe0(Ptr,u32) -> u32)),
        0xc,
        Base::Body(0x00d8_7bf0),
    );
    check_delete(
        Diff::new(entry!(0x00d8_7ff0,deletion::adjust_and_delete_00d87ff0(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00d8_7bf0),
    );
    check_delete(
        Diff::new(entry!(0x00d8_8030,deletion::adjust_and_delete_00d88030(Ptr,u32) -> u32)),
        0x40,
        Base::Body(0x00d8_7bf0),
    );
    check_delete(
        Diff::new(entry!(0x00d9_ee10,deletion::adjust_and_delete_00d9ee10(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00d0_b0d0),
    );
    check_delete(
        Diff::new(entry!(0x00dc_d470,deletion::adjust_and_delete_00dcd470(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00d4_bd60),
    );
    check_delete(
        Diff::new(entry!(0x00dd_a650,deletion::adjust_and_delete_00dda650(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00dd_9d20),
    );
    check_delete(
        Diff::new(entry!(0x00dd_bec0,deletion::adjust_and_delete_00ddbec0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00dd_b670),
    );
}

#[test]
fn adjustment_from_00ddc830() {
    check_delete(
        Diff::new(entry!(0x00dd_c830,deletion::adjust_and_delete_00ddc830(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00dd_c0b0),
    );
    check_delete(
        Diff::new(entry!(0x00dd_cbf0,deletion::adjust_and_delete_00ddcbf0(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00dd_cb50),
    );
    check_delete(
        Diff::new(entry!(0x00dd_cc00,deletion::adjust_and_delete_00ddcc00(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00dd_cb50),
    );
    check_delete(
        Diff::new(entry!(0x00dd_cd50,deletion::adjust_and_delete_00ddcd50(Ptr,u32) -> u32)),
        0x20,
        Base::Body(0x00dd_cc60),
    );
    check_delete(
        Diff::new(entry!(0x00dd_cd60,deletion::adjust_and_delete_00ddcd60(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00dd_cc60),
    );
    check_delete(
        Diff::new(entry!(0x00de_3040,deletion::adjust_and_delete_00de3040(Ptr,u32) -> u32)),
        0x28,
        Base::Body(0x00de_2a40),
    );
    check_delete(
        Diff::new(entry!(0x00de_f4c0,deletion::adjust_and_delete_00def4c0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00de_f160),
    );
    check_delete(
        Diff::new(entry!(0x00de_f4d0,deletion::adjust_and_delete_00def4d0(Ptr,u32) -> u32)),
        0xc,
        Base::Body(0x00de_f160),
    );
    check_delete(
        Diff::new(entry!(0x00de_f4e0,deletion::adjust_and_delete_00def4e0(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00de_f160),
    );
    check_delete(
        Diff::new(entry!(0x00de_f4f0,deletion::adjust_and_delete_00def4f0(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00de_f160),
    );
    check_delete(
        Diff::new(entry!(0x00df_6db0,deletion::adjust_and_delete_00df6db0(Ptr,u32) -> u32)),
        0x4,
        Base::Jump(0x00df_6dd0),
    );
    check_delete(
        Diff::new(entry!(0x00df_6dc0,deletion::adjust_and_delete_00df6dc0(Ptr,u32) -> u32)),
        0x8,
        Base::Jump(0x00df_6dd0),
    );
    check_delete(
        Diff::new(entry!(0x00df_7190,deletion::adjust_and_delete_00df7190(Ptr,u32) -> u32)),
        0x4,
        Base::Jump(0x00df_71d0),
    );
    check_delete(
        Diff::new(entry!(0x00df_71a0,deletion::adjust_and_delete_00df71a0(Ptr,u32) -> u32)),
        0x8,
        Base::Jump(0x00df_71d0),
    );
    check_delete(
        Diff::new(entry!(0x00df_8930,deletion::adjust_and_delete_00df8930(Ptr,u32) -> u32)),
        0xc,
        Base::Jump(0x00df_9470),
    );
    check_delete(
        Diff::new(entry!(0x00df_8940,deletion::adjust_and_delete_00df8940(Ptr,u32) -> u32)),
        0x4,
        Base::Jump(0x00df_9470),
    );
    check_delete(
        Diff::new(entry!(0x00df_8950,deletion::adjust_and_delete_00df8950(Ptr,u32) -> u32)),
        0x8,
        Base::Jump(0x00df_9470),
    );
    check_delete(
        Diff::new(entry!(0x00df_f440,deletion::adjust_and_delete_00dff440(Ptr,u32) -> u32)),
        0x8,
        Base::Jump(0x00df_f470),
    );
    check_delete(
        Diff::new(entry!(0x00df_f450,deletion::adjust_and_delete_00dff450(Ptr,u32) -> u32)),
        0xc,
        Base::Jump(0x00df_f470),
    );
    check_delete(
        Diff::new(entry!(0x00df_f960,deletion::adjust_and_delete_00dff960(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00e4_6900),
    );
    check_delete(
        Diff::new(entry!(0x00df_f970,deletion::adjust_and_delete_00dff970(Ptr,u32) -> u32)),
        0xc,
        Base::Body(0x00e4_6900),
    );
    check_delete(
        Diff::new(entry!(0x00df_f980,deletion::adjust_and_delete_00dff980(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00e4_6900),
    );
    check_delete(
        Diff::new(entry!(0x00df_f990,deletion::adjust_and_delete_00dff990(Ptr,u32) -> u32)),
        0x30,
        Base::Body(0x00e4_6900),
    );
    check_delete(
        Diff::new(entry!(0x00df_f9a0,deletion::adjust_and_delete_00dff9a0(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00e4_6900),
    );
}

#[test]
fn adjustment_from_00dffb30() {
    check_delete(
        Diff::new(entry!(0x00df_cfc0, deletion::adjust_and_delete_00dfcfc0(Ptr, u32) -> Ptr)),
        0x10,
        Base::Body(0x00df_cfd0),
    );
    check_delete(
        Diff::new(entry!(0x00df_bd70, deletion::adjust_and_delete_00dfbd70(Ptr, u32) -> Ptr)),
        0x8,
        Base::Native,
    );
    check_delete(
        Diff::new(entry!(0x00df_fb30,deletion::adjust_and_delete_00dffb30(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00e4_6b80),
    );
    check_delete(
        Diff::new(entry!(0x00df_fb40,deletion::adjust_and_delete_00dffb40(Ptr,u32) -> u32)),
        0xc,
        Base::Body(0x00e4_6b80),
    );
    check_delete(
        Diff::new(entry!(0x00df_fb50,deletion::adjust_and_delete_00dffb50(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00e4_6b80),
    );
    check_delete(
        Diff::new(entry!(0x00df_fb60,deletion::adjust_and_delete_00dffb60(Ptr,u32) -> u32)),
        0x30,
        Base::Body(0x00e4_6b80),
    );
    check_delete(
        Diff::new(entry!(0x00df_fb70,deletion::adjust_and_delete_00dffb70(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00e4_6b80),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0980,deletion::adjust_and_delete_00e00980(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00e4_8740),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0c00,deletion::adjust_and_delete_00e00c00(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00e4_8a80),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0c10,deletion::adjust_and_delete_00e00c10(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00e4_8a80),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0c20,deletion::adjust_and_delete_00e00c20(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00e4_8a80),
    );
    check_delete(
        Diff::new(entry!(0x00e0_0c30,deletion::adjust_and_delete_00e00c30(Ptr,u32) -> u32)),
        0xc,
        Base::Body(0x00e4_8a80),
    );
    check_delete(
        Diff::new(entry!(0x00e0_1040,deletion::adjust_and_delete_00e01040(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00e4_90d0),
    );
    check_delete(
        Diff::new(entry!(0x00e0_12b0,deletion::adjust_and_delete_00e012b0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00e4_9f40),
    );
    check_delete(
        Diff::new(entry!(0x00e0_12c0,deletion::adjust_and_delete_00e012c0(Ptr,u32) -> u32)),
        0xc,
        Base::Body(0x00e4_9f40),
    );
    check_delete(
        Diff::new(entry!(0x00e0_12d0,deletion::adjust_and_delete_00e012d0(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00e4_9f40),
    );
    check_delete(
        Diff::new(entry!(0x00e0_12e0,deletion::adjust_and_delete_00e012e0(Ptr,u32) -> u32)),
        0x14,
        Base::Body(0x00e4_9f40),
    );
    check_delete(
        Diff::new(entry!(0x00e3_dc40,deletion::adjust_and_delete_00e3dc40(Ptr,u32) -> u32)),
        0x10,
        Base::Body(0x00e3_dc50),
    );
    check_delete(
        Diff::new(entry!(0x00e4_50a0,deletion::adjust_and_delete_00e450a0(Ptr,u32) -> u32)),
        0x8,
        Base::Body(0x00e4_4e70),
    );
}
