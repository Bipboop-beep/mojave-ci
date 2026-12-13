//! Compiler-generated registrations during CRT startup.
use super::{runtime::atexit_world, *};
use engine_typed::{anim_keys, crt::static_init};

trait InitDiff {
    fn with_start_animation(self) -> Self;
    fn with_register_byte(self) -> Self;
    fn with_exit(self) -> Self;
}

impl InitDiff for Diff {
    fn with_start_animation(self) -> Self {
        const START_UP_COUNT: u32 = 0x011f_36a0;
        const STARTUP_COUNT: u32 = 0x011f_6108;
        const COUNTER_PAGE: u32 = 0x011f_3000;
        const TABLE_PAGE: u32 = 0x011f_6000;
        const PAGE_SIZE: u32 = 0x1000;
        self.common()
            .family(&anim_keys::ANIM_KEYS)
            .inputs(&[Input::Of(&[0, 7, u32::MAX])])
            .setup(|e, c| {
                e.map(COUNTER_PAGE, PAGE_SIZE);
                e.map(TABLE_PAGE, PAGE_SIZE);
                e.mem.set_u32(START_UP_COUNT, c.word(0));
                e.mem.set_u32(STARTUP_COUNT, 2);
                vec![]
            })
    }

    fn with_register_byte(self) -> Self {
        const REGISTER: u32 = 0x0040_3a70;
        const RESULT: u32 = 0x0500_0000;
        const PAGE_SIZE: u32 = 0x1000;
        const GLOBALS: u32 = 0x011d_b000;
        const GLOBALS_SIZE: u32 = 2 * PAGE_SIZE;
        // 00403a70 leaves only 0 or 1 in AL (00403a74, 00403a96, 00403a9a) above whatever its
        // shift left in EAX, and the initializers store AL as it is (00f966a2).
        self.common()
            .inputs(&[Input::Of(&[0xabcd_ef00, 0x1234_5601, 0xdead_be01])])
            .goes_by_address(&[REGISTER])
            .setup(|e, c| {
                e.map(GLOBALS, GLOBALS_SIZE);
                e.map(RESULT, PAGE_SIZE);
                e.mem.set_u32(RESULT, c.word(0));
                e.register(REGISTER, |e, _| ret(e.mem.u32(RESULT)));
                vec![]
            })
    }

    fn with_exit(self) -> Self {
        const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
        const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
        self.common().inputs(&[Input::Of(&[0, 4])]).setup(|e, c| {
            atexit_world(e, c.word(0));
            e.register(INITIALIZE_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, _| Ret::default());
            vec![]
        })
    }
}

#[test]
fn start_animation_from_00f35420() {
    Diff::new(entry!(0x00f3_5420, static_init::start_animation_unit_1()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_59e0, static_init::start_animation_unit_2()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_5fd0, static_init::start_animation_unit_3()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_64f0, static_init::start_animation_unit_4()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_6fc0, static_init::start_animation_unit_5()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_73c0, static_init::start_animation_unit_6()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_7690, static_init::start_animation_unit_7()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_7ec0, static_init::start_animation_unit_8()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_8220, static_init::start_animation_unit_9()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_8e00, static_init::start_animation_unit_10()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_9530, static_init::start_animation_unit_11()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_98b0, static_init::start_animation_unit_12()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_9c10, static_init::start_animation_unit_13()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_9ee0, static_init::start_animation_unit_14()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_a280, static_init::start_animation_unit_15()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_b7a0, static_init::start_animation_unit_16()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_bc40, static_init::start_animation_unit_17()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_bea0, static_init::start_animation_unit_18()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_cba0, static_init::start_animation_unit_19()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_d020, static_init::start_animation_unit_20()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_d560, static_init::start_animation_unit_21()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_db50, static_init::start_animation_unit_22()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_e8e0, static_init::start_animation_unit_23()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_edc0, static_init::start_animation_unit_24()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_f180, static_init::start_animation_unit_25()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_f410, static_init::start_animation_unit_26()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_f8d0, static_init::start_animation_unit_27()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f3_fc30, static_init::start_animation_unit_28()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_2230, static_init::start_animation_unit_29()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_2e10, static_init::start_animation_unit_30()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_3190, static_init::start_animation_unit_31()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_3470, static_init::start_animation_unit_32()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00f44170() {
    Diff::new(entry!(0x00f4_4170, static_init::start_animation_unit_33()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_4530, static_init::start_animation_unit_34()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_4790, static_init::start_animation_unit_35()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_4a30, static_init::start_animation_unit_36()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_4d10, static_init::start_animation_unit_37()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_51e0, static_init::start_animation_unit_38()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_5770, static_init::start_animation_unit_39()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_59d0, static_init::start_animation_unit_40()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_5c90, static_init::start_animation_unit_41()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_7e00, static_init::start_animation_unit_42()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_8090, static_init::start_animation_unit_43()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_8450, static_init::start_animation_unit_44()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_86b0, static_init::start_animation_unit_45()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_8b60, static_init::start_animation_unit_46()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_8dc0, static_init::start_animation_unit_47()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_92f0, static_init::start_animation_unit_48()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_95c0, static_init::start_animation_unit_49()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_9820, static_init::start_animation_unit_50()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_9f10, static_init::start_animation_unit_51()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_a200, static_init::start_animation_unit_52()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_a7f0, static_init::start_animation_unit_53()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_ad00, static_init::start_animation_unit_54()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_af80, static_init::start_animation_unit_55()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_b6c0, static_init::start_animation_unit_56()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_bb40, static_init::start_animation_unit_57()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_c1b0, static_init::start_animation_unit_58()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_c600, static_init::start_animation_unit_59()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_cb90, static_init::start_animation_unit_60()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_d030, static_init::start_animation_unit_61()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_d990, static_init::start_animation_unit_62()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_dbf0, static_init::start_animation_unit_63()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_de50, static_init::start_animation_unit_64()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00f4e310() {
    Diff::new(entry!(0x00f4_e310, static_init::start_animation_unit_65()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_e790, static_init::start_animation_unit_66()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_e9f0, static_init::start_animation_unit_67()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_ed20, static_init::start_animation_unit_68()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_ef80, static_init::start_animation_unit_69()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_f240, static_init::start_animation_unit_70()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_f5a0, static_init::start_animation_unit_71()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_fa50, static_init::start_animation_unit_72()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_0830, static_init::start_animation_unit_73()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_0b70, static_init::start_animation_unit_74()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_0dd0, static_init::start_animation_unit_75()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_1030, static_init::start_animation_unit_76()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_1450, static_init::start_animation_unit_77()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_16b0, static_init::start_animation_unit_78()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_1950, static_init::start_animation_unit_79()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_1da0, static_init::start_animation_unit_80()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_21e0, static_init::start_animation_unit_81()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_2440, static_init::start_animation_unit_82()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_26a0, static_init::start_animation_unit_83()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_29e0, static_init::start_animation_unit_84()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_2c70, static_init::start_animation_unit_85()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_2ef0, static_init::start_animation_unit_86()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_3160, static_init::start_animation_unit_87()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_3420, static_init::start_animation_unit_88()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_4340, static_init::start_animation_unit_89()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_4850, static_init::start_animation_unit_90()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_4af0, static_init::start_animation_unit_91()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_4e90, static_init::start_animation_unit_92()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_51f0, static_init::start_animation_unit_93()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_56b0, static_init::start_animation_unit_94()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_5d30, static_init::start_animation_unit_95()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_6090, static_init::start_animation_unit_96()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00f56310() {
    Diff::new(entry!(0x00f5_6310, static_init::start_animation_unit_97()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_6570, static_init::start_animation_unit_98()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_67d0, static_init::start_animation_unit_99()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_6a80, static_init::start_animation_unit_100()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_79c0, static_init::start_animation_unit_101()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_7c20, static_init::start_animation_unit_102()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_7eb0, static_init::start_animation_unit_103()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_8110, static_init::start_animation_unit_104()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_8370, static_init::start_animation_unit_105()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_8a10, static_init::start_animation_unit_106()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_8d10, static_init::start_animation_unit_107()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_9030, static_init::start_animation_unit_108()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_9410, static_init::start_animation_unit_109()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_d7d0, static_init::start_animation_unit_110()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_0d80, static_init::start_animation_unit_111()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_1920, static_init::start_animation_unit_112()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_2160, static_init::start_animation_unit_113()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_23e0, static_init::start_animation_unit_114()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_2e30, static_init::start_animation_unit_115()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_3720, static_init::start_animation_unit_116()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_39a0, static_init::start_animation_unit_117()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_46b0, static_init::start_animation_unit_118()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_4df0, static_init::start_animation_unit_119()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_5050, static_init::start_animation_unit_120()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_55a0, static_init::start_animation_unit_121()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_5800, static_init::start_animation_unit_122()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_5d00, static_init::start_animation_unit_123()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_5fa0, static_init::start_animation_unit_124()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_6220, static_init::start_animation_unit_125()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_64a0, static_init::start_animation_unit_126()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_75b0, static_init::start_animation_unit_127()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_9500, static_init::start_animation_unit_128()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00f89990() {
    Diff::new(entry!(0x00f8_9990, static_init::start_animation_unit_129()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_a070, static_init::start_animation_unit_130()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_ac10, static_init::start_animation_unit_131()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_b410, static_init::start_animation_unit_132()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_b840, static_init::start_animation_unit_133()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_c4d0, static_init::start_animation_unit_134()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_c730, static_init::start_animation_unit_135()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_cb70, static_init::start_animation_unit_136()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_d720, static_init::start_animation_unit_137()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_da60, static_init::start_animation_unit_138()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_dce0, static_init::start_animation_unit_139()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_df40, static_init::start_animation_unit_140()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_e1e0, static_init::start_animation_unit_141()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_e440, static_init::start_animation_unit_142()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_e6e0, static_init::start_animation_unit_143()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_e940, static_init::start_animation_unit_144()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_eba0, static_init::start_animation_unit_145()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_ee30, static_init::start_animation_unit_146()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_f090, static_init::start_animation_unit_147()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_f320, static_init::start_animation_unit_148()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_f580, static_init::start_animation_unit_149()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_f920, static_init::start_animation_unit_150()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_fc90, static_init::start_animation_unit_151()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f8_ff50, static_init::start_animation_unit_152()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_01b0, static_init::start_animation_unit_153()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_0460, static_init::start_animation_unit_154()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_0940, static_init::start_animation_unit_155()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_0c40, static_init::start_animation_unit_156()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_0ec0, static_init::start_animation_unit_157()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_11b0, static_init::start_animation_unit_158()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_1450, static_init::start_animation_unit_159()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_1750, static_init::start_animation_unit_160()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00f91aa0() {
    Diff::new(entry!(0x00f9_1aa0, static_init::start_animation_unit_161()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_1d00, static_init::start_animation_unit_162()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_1f60, static_init::start_animation_unit_163()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_2200, static_init::start_animation_unit_164()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_2460, static_init::start_animation_unit_165()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_2700, static_init::start_animation_unit_166()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_2980, static_init::start_animation_unit_167()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_3020, static_init::start_animation_unit_168()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_3280, static_init::start_animation_unit_169()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_37a0, static_init::start_animation_unit_170()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_3a00, static_init::start_animation_unit_171()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_3c80, static_init::start_animation_unit_172()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_3fb0, static_init::start_animation_unit_173()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_4590, static_init::start_animation_unit_174()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_4a30, static_init::start_animation_unit_175()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_51a0, static_init::start_animation_unit_176()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_5760, static_init::start_animation_unit_177()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_5f60, static_init::start_animation_unit_178()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_61c0, static_init::start_animation_unit_179()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_6420, static_init::start_animation_unit_180()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_6680, static_init::start_animation_unit_181()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_6900, static_init::start_animation_unit_182()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_6c00, static_init::start_animation_unit_183()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_6e90, static_init::start_animation_unit_184()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_70f0, static_init::start_animation_unit_185()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7370, static_init::start_animation_unit_186()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_75f0, static_init::start_animation_unit_187()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7870, static_init::start_animation_unit_188()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7af0, static_init::start_animation_unit_189()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7d50, static_init::start_animation_unit_190()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7fd0, static_init::start_animation_unit_191()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8250, static_init::start_animation_unit_192()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00f98530() {
    Diff::new(entry!(0x00f9_8530, static_init::start_animation_unit_193()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_87b0, static_init::start_animation_unit_194()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8a30, static_init::start_animation_unit_195()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8cb0, static_init::start_animation_unit_196()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8f30, static_init::start_animation_unit_197()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_91b0, static_init::start_animation_unit_198()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_9430, static_init::start_animation_unit_199()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_96b0, static_init::start_animation_unit_200()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_9930, static_init::start_animation_unit_201()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_9bb0, static_init::start_animation_unit_202()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_9e30, static_init::start_animation_unit_203()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_a0b0, static_init::start_animation_unit_204()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_a310, static_init::start_animation_unit_205()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_a570, static_init::start_animation_unit_206()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_a7d0, static_init::start_animation_unit_207()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_aa40, static_init::start_animation_unit_208()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_adc0, static_init::start_animation_unit_209()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_b040, static_init::start_animation_unit_210()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_b2a0, static_init::start_animation_unit_211()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_b520, static_init::start_animation_unit_212()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_b780, static_init::start_animation_unit_213()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_b9e0, static_init::start_animation_unit_214()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_bc60, static_init::start_animation_unit_215()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_bf60, static_init::start_animation_unit_216()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_c1e0, static_init::start_animation_unit_217()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_c460, static_init::start_animation_unit_218()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_c7a0, static_init::start_animation_unit_219()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_ca20, static_init::start_animation_unit_220()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_cca0, static_init::start_animation_unit_221()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_cf20, static_init::start_animation_unit_222()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_d1a0, static_init::start_animation_unit_223()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_d420, static_init::start_animation_unit_224()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00f9d6a0() {
    Diff::new(entry!(0x00f9_d6a0, static_init::start_animation_unit_225()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_d920, static_init::start_animation_unit_226()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_db40, static_init::start_animation_unit_227()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_e0a0, static_init::start_animation_unit_228()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_e350, static_init::start_animation_unit_229()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_e730, static_init::start_animation_unit_230()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_efa0, static_init::start_animation_unit_231()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_f240, static_init::start_animation_unit_232()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_f5a0, static_init::start_animation_unit_233()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_fa20, static_init::start_animation_unit_234()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_fc80, static_init::start_animation_unit_235()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_fee0, static_init::start_animation_unit_236()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_01b0, static_init::start_animation_unit_237()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_0410, static_init::start_animation_unit_238()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_09e0, static_init::start_animation_unit_239()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_0c40, static_init::start_animation_unit_240()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_0ef0, static_init::start_animation_unit_241()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_11f0, static_init::start_animation_unit_242()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_1450, static_init::start_animation_unit_243()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_1790, static_init::start_animation_unit_244()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_1b20, static_init::start_animation_unit_245()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_1d40, static_init::start_animation_unit_246()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_2260, static_init::start_animation_unit_247()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_3610, static_init::start_animation_unit_248()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_38c0, static_init::start_animation_unit_249()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_3b40, static_init::start_animation_unit_250()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_3f30, static_init::start_animation_unit_251()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_4290, static_init::start_animation_unit_252()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_4ad0, static_init::start_animation_unit_253()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_4d30, static_init::start_animation_unit_254()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_4fc0, static_init::start_animation_unit_255()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_52e0, static_init::start_animation_unit_256()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00fa5640() {
    Diff::new(entry!(0x00fa_5640, static_init::start_animation_unit_257()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_59c0, static_init::start_animation_unit_258()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_5bc0, static_init::start_animation_unit_259()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_5e80, static_init::start_animation_unit_260()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_6240, static_init::start_animation_unit_261()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_6560, static_init::start_animation_unit_262()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_6800, static_init::start_animation_unit_263()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_6a60, static_init::start_animation_unit_264()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_6cc0, static_init::start_animation_unit_265()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_7020, static_init::start_animation_unit_266()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_7220, static_init::start_animation_unit_267()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_76e0, static_init::start_animation_unit_268()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_7940, static_init::start_animation_unit_269()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_7c60, static_init::start_animation_unit_270()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_7fb0, static_init::start_animation_unit_271()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_8290, static_init::start_animation_unit_272()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_8670, static_init::start_animation_unit_273()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_94d0, static_init::start_animation_unit_274()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_9730, static_init::start_animation_unit_275()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_9b00, static_init::start_animation_unit_276()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_9d70, static_init::start_animation_unit_277()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_9fd0, static_init::start_animation_unit_278()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_a230, static_init::start_animation_unit_279()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_a4f0, static_init::start_animation_unit_280()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_a8f0, static_init::start_animation_unit_281()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_ac40, static_init::start_animation_unit_282()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_b030, static_init::start_animation_unit_283()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_b380, static_init::start_animation_unit_284()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_b670, static_init::start_animation_unit_285()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_bba0, static_init::start_animation_unit_286()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_bf80, static_init::start_animation_unit_287()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_c210, static_init::start_animation_unit_288()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00fac4e0() {
    Diff::new(entry!(0x00fa_c4e0, static_init::start_animation_unit_289()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_c850, static_init::start_animation_unit_290()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_cb20, static_init::start_animation_unit_291()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_cd80, static_init::start_animation_unit_292()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_cfe0, static_init::start_animation_unit_293()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_d240, static_init::start_animation_unit_294()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_d4a0, static_init::start_animation_unit_295()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_d700, static_init::start_animation_unit_296()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_d960, static_init::start_animation_unit_297()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_db60, static_init::start_animation_unit_298()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_deb0, static_init::start_animation_unit_299()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_e110, static_init::start_animation_unit_300()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_e510, static_init::start_animation_unit_301()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_e7d0, static_init::start_animation_unit_302()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_ea30, static_init::start_animation_unit_303()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_ec30, static_init::start_animation_unit_304()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_ef10, static_init::start_animation_unit_305()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_f230, static_init::start_animation_unit_306()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_f4f0, static_init::start_animation_unit_307()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_f810, static_init::start_animation_unit_308()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_fa70, static_init::start_animation_unit_309()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fa_fd90, static_init::start_animation_unit_310()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_0050, static_init::start_animation_unit_311()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_0250, static_init::start_animation_unit_312()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_04b0, static_init::start_animation_unit_313()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_07d0, static_init::start_animation_unit_314()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_0a30, static_init::start_animation_unit_315()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_0c90, static_init::start_animation_unit_316()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_1330, static_init::start_animation_unit_317()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_1590, static_init::start_animation_unit_318()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_17f0, static_init::start_animation_unit_319()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_1a50, static_init::start_animation_unit_320()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn start_animation_from_00fb1d10() {
    Diff::new(entry!(0x00fb_1d10, static_init::start_animation_unit_321()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_1f70, static_init::start_animation_unit_322()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_21d0, static_init::start_animation_unit_323()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_2490, static_init::start_animation_unit_324()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_26f0, static_init::start_animation_unit_325()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_2950, static_init::start_animation_unit_326()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_2c10, static_init::start_animation_unit_327()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_2e70, static_init::start_animation_unit_328()))
        .with_start_animation()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3160, static_init::start_animation_unit_329()))
        .with_start_animation()
        .run()
        .assert_same();
}

#[test]
fn exit_from_00f3e9b0() {
    Diff::new(entry!(0x00f3_e9b0, static_init::construct_array_1()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_16c0, static_init::construct_array_2()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f4_1820, static_init::construct_array_3()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_19f0, static_init::construct_array_4()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_1a20, static_init::construct_array_5()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_4bf0, static_init::construct_array_6()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_ec20, static_init::construct_array_7()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3340, static_init::initialize_lock_1()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3700, static_init::initialize_lock_2()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_54e0, static_init::initialize_lock_3()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5500, static_init::register_exit_1()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5670, static_init::initialize_lock_4()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_56b0, static_init::register_exit_2()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5750, static_init::register_exit_3()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5780, static_init::register_exit_4()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5800, static_init::initialize_lock_5()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5890, static_init::initialize_lock_6()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5910, static_init::initialize_lock_7()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5990, static_init::register_exit_5()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5ae0, static_init::register_exit_6()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5bf0, static_init::register_exit_7()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5c40, static_init::register_exit_8()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5db0, static_init::register_exit_9()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6090, static_init::initialize_lock_8()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6150, static_init::register_exit_10()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6180, static_init::register_exit_11()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6340, static_init::register_exit_12()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_64d0, static_init::register_exit_13()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_6520, static_init::register_exit_14()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_65d0, static_init::register_exit_15()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_65e0, static_init::initialize_lock_9()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_85c0, static_init::initialize_lock_10()))
        .with_exit()
        .run()
        .assert_same();
}

#[test]
fn exit_from_00fb8770() {
    Diff::new(entry!(0x00fb_8770, static_init::initialize_lock_11()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9510, static_init::register_exit_16()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_95f0, static_init::register_exit_17()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9600, static_init::register_exit_18()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9610, static_init::register_exit_19()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9620, static_init::register_exit_20()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9630, static_init::register_exit_21()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9640, static_init::register_exit_22()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9650, static_init::register_exit_23()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9660, static_init::register_exit_24()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9670, static_init::register_exit_25()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9680, static_init::register_exit_26()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9690, static_init::register_exit_27()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_96a0, static_init::register_exit_28()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_96b0, static_init::register_exit_29()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_96c0, static_init::register_exit_30()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_96d0, static_init::register_exit_31()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_96e0, static_init::construct_array_8()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9710, static_init::register_exit_32()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9720, static_init::register_exit_33()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9730, static_init::register_exit_34()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9760, static_init::register_exit_35()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9770, static_init::register_exit_36()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9780, static_init::register_exit_37()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9790, static_init::register_exit_38()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9950, static_init::register_exit_39()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_99a0, static_init::construct_array_9()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9b60, static_init::construct_array_10()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9b90, static_init::construct_array_11()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9bc0, static_init::construct_array_12()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9bf0, static_init::construct_array_13()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9c20, static_init::construct_array_14()))
        .with_exit()
        .run()
        .assert_same();
}

#[test]
fn exit_from_00fb9c70() {
    Diff::new(entry!(0x00fb_9c70, static_init::register_exit_40()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9ce0, static_init::construct_array_15()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9d10, static_init::construct_array_16()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a020, static_init::register_exit_41()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a030, static_init::register_exit_42()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a100, static_init::register_exit_43()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a2d0, static_init::register_exit_44()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a480, static_init::construct_array_17()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a4b0, static_init::construct_array_18()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a4e0, static_init::construct_array_19()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a6d0, static_init::register_exit_45()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a700, static_init::register_exit_46()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a750, static_init::register_exit_47()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a760, static_init::register_exit_48()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a770, static_init::register_exit_49()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a780, static_init::register_exit_50()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a790, static_init::register_exit_51()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a7a0, static_init::construct_array_20()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a7d0, static_init::construct_array_21()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a800, static_init::construct_array_22()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a830, static_init::construct_array_23()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a860, static_init::construct_array_24()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a890, static_init::construct_array_25()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a940, static_init::register_exit_52()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a950, static_init::register_exit_53()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a960, static_init::register_exit_54()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a970, static_init::register_exit_55()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_aaf0, static_init::register_exit_56()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ab20, static_init::register_exit_57()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ac50, static_init::register_exit_58()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ac60, static_init::register_exit_59()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ac90, static_init::construct_array_26()))
        .with_exit()
        .run()
        .assert_same();
}

#[test]
fn exit_from_00fbace0() {
    Diff::new(entry!(0x00fb_ace0, static_init::construct_array_27()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ad90, static_init::construct_array_28()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_b110, static_init::initialize_lock_12()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_b130, static_init::register_exit_60()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_b7c0, static_init::initialize_lock_13()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_c7c0, static_init::initialize_lock_14()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cd40, static_init::register_exit_61()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d590, static_init::initialize_lock_15()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d6d0, static_init::initialize_lock_16()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d9c0, static_init::initialize_lock_17()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_dc70, static_init::register_exit_62()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ffd0, static_init::register_exit_63()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_7190, static_init::register_exit_64()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_72c0, static_init::register_exit_65()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_73e0, static_init::initialize_lock_18()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_7400, static_init::register_exit_66()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_78bc, static_init::register_exit_67()))
        .with_exit()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_793c, static_init::register_exit_68()))
        .with_exit()
        .run()
        .assert_same();
}

#[test]
fn register_byte_from_00f96690() {
    Diff::new(entry!(0x00f9_6690, static_init::register_byte_1()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7100, static_init::register_byte_2()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7380, static_init::register_byte_3()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7600, static_init::register_byte_4()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7880, static_init::register_byte_5()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7d60, static_init::register_byte_6()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_7fe0, static_init::register_byte_7()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8260, static_init::register_byte_8()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8280, static_init::register_byte_9()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_82a0, static_init::register_byte_10()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_82c0, static_init::register_byte_11()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8540, static_init::register_byte_12()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_87c0, static_init::register_byte_13()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8a40, static_init::register_byte_14()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8cc0, static_init::register_byte_15()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_8f40, static_init::register_byte_16()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_91c0, static_init::register_byte_17()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_9440, static_init::register_byte_18()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_96c0, static_init::register_byte_19()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_9940, static_init::register_byte_20()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_9bc0, static_init::register_byte_21()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_9e40, static_init::register_byte_22()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_b9f0, static_init::register_byte_23()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_bf70, static_init::register_byte_24()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_c1f0, static_init::register_byte_25()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_c470, static_init::register_byte_26()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_c530, static_init::register_byte_27()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_c7b0, static_init::register_byte_28()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_ca30, static_init::register_byte_29()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_ccb0, static_init::register_byte_30()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_cf30, static_init::register_byte_31()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_d1b0, static_init::register_byte_32()))
        .with_register_byte()
        .run()
        .assert_same();
}

#[test]
fn register_byte_from_00f9d430() {
    Diff::new(entry!(0x00f9_d430, static_init::register_byte_33()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_d6b0, static_init::register_byte_34()))
        .with_register_byte()
        .run()
        .assert_same();
    Diff::new(entry!(0x00f9_d930, static_init::register_byte_35()))
        .with_register_byte()
        .run()
        .assert_same();
}
