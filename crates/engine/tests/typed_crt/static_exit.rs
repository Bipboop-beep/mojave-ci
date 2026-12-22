//! Global cleanup callbacks reached by the CRT exit table.
use super::{thread_data::interlocked, *};
use engine_typed::{
    crt::static_exit, dispatch, draw_f, forms, interface, scene, scripts, speedtree,
};

const PAGE: u32 = 0x1000;
const SENTINEL: u32 = 0x0109_b220;
const DECREMENT: u32 = 0x00fd_f1c4;
const DROP: u32 = 0x0400_0120;
const EMPTY: u32 = 0x0400_0200;

pub(super) fn map_page(e: &mut Engine, address: u32) {
    e.map(address & !(PAGE - 1), PAGE);
}
fn with_counter(e: &mut Engine) {
    e.map(LOG, 2 * PAGE);
    e.register(DECREMENT, |e, a| interlocked(e, a, 0xf1c4, u32::MAX));
    e.register(DROP, |e, a| {
        log(e, DROP, a[0]);
        ret(0)
    });
    map_page(e, SENTINEL);
    e.mem.set_u32(SENTINEL, EMPTY);
}
fn vtable(e: &mut Engine, object: u32, slot: u32) {
    let table = e.mem.alloc(slot + 4);
    e.mem.set_u32(object, table);
    e.mem.set_u32(table + slot, DROP);
}
fn object(e: &mut Engine, adjust: u32, kind: u32) -> u32 {
    if kind == 0 {
        return 0;
    }
    let base = e.mem.alloc(adjust + 8);
    let this = base + adjust;
    vtable(e, this, 4);
    e.mem.set_u32(this + 4, if kind == 3 { 0 } else { kind });
    base
}
fn string(e: &mut Engine, kind: u32) -> u32 {
    if kind == 0 {
        return EMPTY;
    }
    let base = e.mem.alloc(12);
    e.mem.set_u32(base, kind);
    base + 8
}

trait ExitDiff {
    fn with_reference(self, slot: u32, adjust: u32) -> Self;
    fn with_references(self, end: u32, count: u32, strings: bool) -> Self;
    fn with_setting(self, global: u32, getter: u32, singleton: u32) -> Self;
    fn with_vector(self, base: u32, bytes: u32) -> Self;
    fn with_lock(self) -> Self;
    fn with_stage(self) -> Self;
    fn with_global(self, global: u32) -> Self;
    fn with_spline_map(self) -> Self;
    fn with_empty(self) -> Self;
}

impl ExitDiff for Diff {
    fn with_reference(self, slot: u32, adjust: u32) -> Self {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                with_counter(e);
                map_page(e, slot);
                let held = object(e, adjust, c.word(0));
                e.mem.set_u32(slot, held);
                vec![]
            })
    }

    fn with_references(self, end: u32, count: u32, strings: bool) -> Self {
        self.common()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(move |e, c| {
                with_counter(e);
                map_page(e, end - 4);
                if (end - 4) / PAGE != (end - 4 * count) / PAGE {
                    map_page(e, end - 4 * count);
                }
                for i in 1..=count {
                    let kind = (i - 1 + c.word(0)) % 3;
                    let stored = if strings {
                        string(e, kind)
                    } else {
                        object(e, 0, kind)
                    };
                    e.mem.set_u32(end - i * 4, stored);
                }
                vec![]
            })
    }

    fn with_setting(self, global: u32, getter: u32, singleton: u32) -> Self {
        self.common()
            .inputs(&[])
            .goes_by_address(&[0x0040_4950, 0x0044_f570])
            .setup(move |e, _| {
                const SLOT: u32 = 0x0400_1000;
                const LOADER: u32 = SLOT + 4;
                map_page(e, global);
                map_page(e, singleton);
                map_page(e, SLOT);
                e.mem.set_u32(SLOT, singleton);
                vtable(e, LOADER, 8);
                e.register(getter, |e, _| {
                    e.mem.set_u32(e.mem.u32(SLOT), LOADER);
                    ret(0)
                });
                e.register(DROP, |_, _| ret(0));
                e.register(0x0040_4950, |_, _| ret(0));
                vec![]
            })
    }

    fn with_vector(self, base: u32, bytes: u32) -> Self {
        self.common()
            .family(&dispatch::DISPATCH)
            .family(&draw_f::DRAW_F)
            .family(&scene::SCENE)
            .family(&interface::INTERFACE)
            .family(&scripts::SCRIPTS)
            .family(&forms::FORMS)
            // TESForm tests its temporary flag in place, including in its destructor.
            .ignore_calls(&[0x0040_77c0])
            .inputs(&[])
            .setup(move |e, _| {
                let start = base & !(PAGE - 1);
                let stop = (base + bytes - 1) & !(PAGE - 1);
                e.map(start, stop - start + PAGE);
                e.register(0x00aa_4060, |_, _| ret(0));
                const SCRIPT_PAIR: u32 = 0x011c_bf60;
                const REGISTRIES_READY: u32 = 0x011c_54b8;
                const FORMS: u32 = 0x011c_54bc;
                if base == SCRIPT_PAIR {
                    for global in [REGISTRIES_READY, 0x011c_3f2c, 0x011d_df38, 0x011d_e45c] {
                        map_page(e, global);
                    }
                    e.mem.set_u8(REGISTRIES_READY, 1);
                    e.mem.set_u32(FORMS, 3);
                }
                for destructor in [0x0044_f4f0, 0x00af_c720, 0x00b6_6f20] {
                    e.register(destructor, |_, _| ret(0));
                }
                vec![]
            })
    }

    fn with_lock(self) -> Self {
        self.common().inputs(&[]).setup(|e, _| {
            e.register(0x00fd_f058, |_, _| ret(0));
            vec![]
        })
    }

    fn with_stage(self) -> Self {
        const STAGE: u32 = 0x0126_f730;
        const REF_COUNT: u32 = 0x60;
        self.common()
            .inputs(&[Input::Of(&[0, 1, 2, u32::MAX])])
            .setup(|e, c| {
                map_page(e, STAGE);
                if c.word(0) != 0 {
                    let addr = e.mem.alloc(REF_COUNT + 4);
                    e.mem.set_u32(STAGE, addr);
                    e.mem.set_u32(addr + REF_COUNT, c.word(0));
                }
                e.register(0x00e7_ecd0, |_, _| ret(0));
                vec![]
            })
    }

    fn with_global(self, global: u32) -> Self {
        const STORAGE: u32 = 0x010b_7f08;
        self.common()
            .family(&engine_typed::havok::HAVOK)
            .family(&speedtree::SPEEDTREE)
            .family(&draw_f::DRAW_F)
            .family(&forms::FORMS)
            // The forms family's string tidy sets the length and terminator inline.
            .ignore_calls(&[0x0044_a880, 0x0044_a970, 0x0044_a8c0])
            .inputs(&[Input::Flag])
            .setup(move |e, c| {
                map_page(e, global);
                map_page(e, STORAGE);
                e.mem.set_u32(STORAGE, DROP);
                if c.word(0) != 0 {
                    for off in [0, 4, 8, 12] {
                        let allocation = e.mem.alloc(0x20);
                        e.mem.set_u32(global + off, allocation);
                    }
                }
                for callee in [
                    DROP,
                    0x00fd_f050,
                    0x00fd_f07c,
                    0x004e_d900,
                    0x00a0_d2a0,
                    0x00a1_e900,
                    0x00a1_ec70,
                    0x00a4_7600,
                    0x00aa_10f0,
                    0x00ae_83e0,
                    0x00ae_91f0,
                    0x00b5_80a0,
                    0x00b6_0420,
                    0x00b7_fbe0,
                    0x00c4_6420,
                    0x00aa_4060,
                ] {
                    e.register(callee, |_, _| ret(0));
                }
                vec![]
            })
    }

    fn with_spline_map(self) -> Self {
        const MAP: u32 = 0x011f_8e2c;
        const HEAD: u32 = 0x18;
        const NIL: u32 = 0x2d;
        const NODE_SIZE: u32 = 0x30;
        const DEALLOCATE: u32 = 0x00aa_4060;
        self.common()
            .family(&speedtree::SPEEDTREE)
            .family(&draw_f::DRAW_F)
            .inputs(&[])
            .setup(|e, _| {
                map_page(e, MAP);
                let proxy = e.mem.alloc(4);
                let head = e.mem.alloc(NODE_SIZE);
                e.mem.set_u32(MAP, proxy);
                e.mem.set_u32(proxy, MAP);
                e.mem.set_u32(MAP + HEAD, head);
                for at in [0, 4, 8] {
                    e.mem.set_u32(head + at, head);
                }
                e.mem.set_u8(head + NIL, 1);
                e.register(DEALLOCATE, |_, _| ret(0));
                vec![]
            })
    }

    fn with_empty(self) -> Self {
        self.common().inputs(&[]).setup(|_, _| vec![])
    }
}

#[test]
fn vector() {
    Diff::new(entry!(0x00fc_9090, static_exit::destroy_array_1()))
        .with_vector(0x011c_5d10, 0x18 * 0x14)
        .goes_by_address(&[0x0040_37d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_9a10, static_exit::destroy_array_2()))
        .with_vector(0x011c_7804, 0x4 * 0x3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_9a60, static_exit::destroy_array_3()))
        .with_vector(0x011c_7860, 0x4 * 0x3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_b260, static_exit::destroy_array_4()))
        .with_vector(0x011c_b3e0, 0x8 * 0xe)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_b280, static_exit::destroy_array_5()))
        .with_vector(0x011c_b450, 0x8 * 0xe)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_b8c0, static_exit::destroy_array_6()))
        .with_vector(0x011c_bf60, 0x54 * 0x2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_7ad0, static_exit::destroy_array_7()))
        .with_vector(0x011d_8828, 0x1c * 0x3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_7f30, static_exit::destroy_array_8()))
        .with_vector(0x011d_a1b0, 0xc * 0x5)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_8c20, static_exit::destroy_array_9()))
        .with_vector(0x011d_d9e8, 0x24 * 0x14)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c3c0, static_exit::destroy_array_10()))
        .with_vector(0x011f_8190, 0x4 * 0x12)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cb40, static_exit::destroy_array_11()))
        .with_vector(0x011f_9548, 0x4 * 0x23)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ccd0, static_exit::destroy_array_12()))
        .with_vector(0x011f_a024, 0x4 * 0xa)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cd00, static_exit::destroy_array_13()))
        .with_vector(0x011f_da48, 0x4 * 0xd0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cd20, static_exit::destroy_array_14()))
        .with_vector(0x011f_dd88, 0x4 * 0x9c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cd40, static_exit::destroy_array_15()))
        .with_vector(0x011f_ebd8, 0x4 * 0x16)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cd60, static_exit::destroy_array_16()))
        .with_vector(0x011f_ec30, 0x4 * 0x16)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cd80, static_exit::destroy_array_17()))
        .with_vector(0x011f_dff8, 0x4 * 0x2f7)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cdd0, static_exit::destroy_array_18()))
        .with_vector(0x011f_f4a0, 0x4 * 0x3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cdf0, static_exit::destroy_array_19()))
        .with_vector(0x011f_f4ac, 0x4 * 0x6)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cf30, static_exit::destroy_array_20()))
        .with_vector(0x0120_05c8, 0x4 * 0x2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cf50, static_exit::destroy_array_21()))
        .with_vector(0x0120_05d0, 0x4 * 0x4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cf70, static_exit::destroy_array_22()))
        .with_vector(0x0120_05e0, 0x4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d0d0, static_exit::destroy_array_23()))
        .with_vector(0x0120_0c48, 0x4 * 0x32)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d0f0, static_exit::destroy_array_24()))
        .with_vector(0x0120_0d10, 0x4 * 0x32)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d110, static_exit::destroy_array_25()))
        .with_vector(0x0120_0dd8, 0x4 * 0x39)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d130, static_exit::destroy_array_26()))
        .with_vector(0x0120_1080, 0x4 * 0x11)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d150, static_exit::destroy_array_27()))
        .with_vector(0x0120_10c4, 0x4 * 0xa)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d170, static_exit::destroy_array_28()))
        .with_vector(0x0120_0ec0, 0x4 * 0x70)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d310, static_exit::destroy_array_29()))
        .with_vector(0x0120_2230, 0x4 * 0x21)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d330, static_exit::destroy_array_30()))
        .with_vector(0x0120_22c0, 0x4 * 0x1a)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d350, static_exit::destroy_array_31()))
        .with_vector(0x0120_2350, 0x4 * 0x1e)
        .run()
        .assert_same();
}

#[test]
fn global_from_00fda000() {
    Diff::new(entry!(0x00fd_a000, static_exit::destroy_base_1()))
        .with_global(0x011f_32f4)
        .goes_by_address(&[0x00a0_d2a0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a020, static_exit::drop_map_1()))
        .with_global(0x011f_3308)
        .goes_by_address(&[0x00aa_10f0])
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a0a0, static_exit::destroy_global_1()))
        .with_global(0x011f_3318)
        .goes_by_address(&[0x00aa_10f0])
        .goes_by_address(&[0x004e_d900])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a0f0, static_exit::destroy_global_2()))
        .with_global(0x011f_3324)
        .goes_by_address(&[0x00aa_10f0])
        .goes_by_address(&[0x004e_d900])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a150, static_exit::destroy_global_3()))
        .with_global(0x011f_3348)
        .goes_by_address(&[0x00aa_10f0])
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a170, static_exit::destroy_global_4()))
        .with_global(0x011f_3350)
        .goes_by_address(&[0x00aa_10f0])
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a190, static_exit::drop_map_2()))
        .with_global(0x011f_3358)
        .goes_by_address(&[0x00aa_10f0])
        .goes_by_address(&[0x00ae_91f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a7c0, static_exit::destroy_global_5()))
        .with_global(0x011f_34e0)
        .goes_by_address(&[0x00a1_e900])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a7e0, static_exit::destroy_global_6()))
        .with_global(0x011f_34f4)
        .goes_by_address(&[0x00a1_ec70])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a800, static_exit::reset_array()))
        .with_global(0x011f_3508)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_af60, static_exit::release_handle_1()))
        .with_global(0x011f_4798)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b100, static_exit::free_array()))
        .with_global(0x011f_5e44)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b270, static_exit::destroy_block_1()))
        .with_global(0x011a_c040)
        .goes_by_address(&[0x00aa_10f0, 0x00a4_7600])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c410, static_exit::delete_ints()))
        .with_global(0x011f_8bdc)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c490, static_exit::tidy_string_1()))
        .with_global(0x011f_8ba4)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c4b0, static_exit::tidy_string_2()))
        .with_global(0x011f_8b84)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c4d0, static_exit::delete_words_1()))
        .with_global(0x011f_8c68)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c530, static_exit::delete_words_2()))
        .with_global(0x011f_8c18)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c590, static_exit::delete_words_3()))
        .with_global(0x011f_8c50)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c5f0, static_exit::delete_words_4()))
        .with_global(0x011f_8c80)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c660, static_exit::delete_block()))
        .with_global(0x011f_8d84)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c720, static_exit::reset_vtable_1()))
        .with_global(0x011f_8ebc)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cc30, static_exit::destroy_global_7()))
        .with_global(0x011f_9670)
        .goes_by_address(&[0x00aa_10f0])
        .goes_by_address(&[0x00b5_80a0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cc40, static_exit::destroy_global_8()))
        .with_global(0x011f_965c)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cc80, static_exit::destroy_global_9()))
        .with_global(0x011f_9f08)
        .family_with_doubles(&engine_typed::shader::SHADER)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cc90, static_exit::destroy_global_10()))
        .with_global(0x011f_9f1c)
        .goes_by_address(&[0x00b6_0420])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ce40, static_exit::drop_buffer_1()))
        .with_global(0x011a_da00)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ce80, static_exit::drop_buffer_2()))
        .with_global(0x011a_da10)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cfc0, static_exit::destroy_block_2()))
        .with_global(0x011a_e5d8)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d640, static_exit::destroy_three()))
        .goes_by_address(&[0x00c4_6420])
        .with_global(0x0120_2e20)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_dd20, static_exit::reset_vtable_2()))
        .with_global(0x0126_782c)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_dd30, static_exit::reset_vtable_3()))
        .with_global(0x0126_7b0c)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
}

#[test]
fn global_from_00fddd40() {
    Diff::new(entry!(0x00fd_dd40, static_exit::destroy_base_2()))
        .with_global(0x0126_7b54)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e150, static_exit::release_handle_2()))
        .with_global(0x0126_8108)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e190, static_exit::release_handle_3()))
        .with_global(0x0126_81d8)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e250, static_exit::release_handle_4()))
        .with_global(0x0126_835c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e270, static_exit::release_handle_5()))
        .with_global(0x0126_87c8)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e280, static_exit::reset_vtable_4()))
        .with_global(0x0126_87fc)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e290, static_exit::reset_vtable_5()))
        .with_global(0x0126_8b0c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e2a0, static_exit::reset_vtable_6()))
        .with_global(0x0126_9b78)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e2b0, static_exit::reset_vtable_7()))
        .with_global(0x011b_7c00)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e2c0, static_exit::reset_vtable_8()))
        .with_global(0x0126_a420)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e2d0, static_exit::reset_vtable_9()))
        .with_global(0x011b_dee0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e3c0, static_exit::reset_vtable_10()))
        .with_global(0x0126_fa68)
        .run()
        .assert_same();
}

#[test]
fn lock() {
    Diff::new(entry!(0x00fd_a140, static_exit::delete_lock_1()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a3b0, static_exit::delete_lock_2()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ae40, static_exit::delete_lock_3()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ae60, static_exit::delete_lock_4()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_af00, static_exit::delete_lock_5()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_af50, static_exit::delete_lock_6()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_af70, static_exit::delete_lock_7()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b0c0, static_exit::delete_lock_8()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b260, static_exit::delete_lock_9()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b2a0, static_exit::delete_lock_10()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b2b0, static_exit::delete_lock_11()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c370, static_exit::delete_lock_12()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c3f0, static_exit::delete_lock_13()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c480, static_exit::delete_lock_14()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d410, static_exit::delete_lock_15()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d430, static_exit::delete_lock_16()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_dcd0, static_exit::delete_lock_17()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e140, static_exit::delete_lock_18()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e160, static_exit::delete_lock_19()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e1a0, static_exit::delete_lock_20()))
        .with_lock()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e330, static_exit::delete_lock_21()))
        .with_lock()
        .run()
        .assert_same();
}

#[test]
fn setting_from_00fda210() {
    Diff::new(entry!(0x00fd_a210, static_exit::drop_ini_setting_1()))
        .with_setting(0x011f_3368, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a2b0, static_exit::drop_ini_setting_2()))
        .with_setting(0x011f_33bc, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a330, static_exit::drop_ini_setting_3()))
        .with_setting(0x011f_33c8, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a3c0, static_exit::drop_ini_setting_4()))
        .with_setting(0x011f_3414, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a440, static_exit::drop_ini_setting_5()))
        .with_setting(0x011f_3420, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a4c0, static_exit::drop_ini_setting_6()))
        .with_setting(0x011f_342c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a540, static_exit::drop_ini_setting_7()))
        .with_setting(0x011f_3438, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a5c0, static_exit::drop_ini_setting_8()))
        .with_setting(0x011f_3444, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a640, static_exit::drop_ini_setting_9()))
        .with_setting(0x011f_3450, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a6c0, static_exit::drop_ini_setting_10()))
        .with_setting(0x011f_345c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a740, static_exit::drop_ini_setting_11()))
        .with_setting(0x011f_3468, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a830, static_exit::drop_ini_setting_12()))
        .with_setting(0x011f_35d0, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a8b0, static_exit::drop_ini_setting_13()))
        .with_setting(0x011f_35dc, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a930, static_exit::drop_ini_setting_14()))
        .with_setting(0x011f_35e8, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_a9b0, static_exit::drop_ini_setting_15()))
        .with_setting(0x011f_35f4, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_aa30, static_exit::drop_ini_setting_16()))
        .with_setting(0x011f_3600, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_aab0, static_exit::drop_ini_setting_17()))
        .with_setting(0x011f_360c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ab30, static_exit::drop_ini_setting_18()))
        .with_setting(0x011f_3618, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_abb0, static_exit::drop_ini_setting_19()))
        .with_setting(0x011f_3624, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ac30, static_exit::drop_ini_setting_20()))
        .with_setting(0x011f_3638, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_acb0, static_exit::drop_ini_setting_21()))
        .with_setting(0x011f_3644, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b2c0, static_exit::drop_ini_setting_22()))
        .with_setting(0x011f_6d9c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b340, static_exit::drop_ini_setting_23()))
        .with_setting(0x011f_6da8, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b3c0, static_exit::drop_ini_setting_24()))
        .with_setting(0x011f_6db4, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b440, static_exit::drop_ini_setting_25()))
        .with_setting(0x011f_6dc0, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b4c0, static_exit::drop_ini_setting_26()))
        .with_setting(0x011f_6dcc, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b540, static_exit::drop_ini_setting_27()))
        .with_setting(0x011f_6dd8, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b5c0, static_exit::drop_ini_setting_28()))
        .with_setting(0x011f_6de4, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b650, static_exit::drop_ini_setting_29()))
        .with_setting(0x011f_6dfc, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b6d0, static_exit::drop_pref_setting_1()))
        .with_setting(0x011f_6e14, 0x004d_e4a0, 0x011f_35a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b750, static_exit::drop_pref_setting_2()))
        .with_setting(0x011f_6e20, 0x004d_e4a0, 0x011f_35a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b7d0, static_exit::drop_pref_setting_3()))
        .with_setting(0x011f_6e2c, 0x004d_e4a0, 0x011f_35a0)
        .run()
        .assert_same();
}

#[test]
fn setting_from_00fdb850() {
    Diff::new(entry!(0x00fd_b850, static_exit::drop_pref_setting_4()))
        .with_setting(0x011f_6e38, 0x004d_e4a0, 0x011f_35a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b8d0, static_exit::drop_pref_setting_5()))
        .with_setting(0x011f_6e44, 0x004d_e4a0, 0x011f_35a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b950, static_exit::drop_pref_setting_6()))
        .with_setting(0x011f_6e50, 0x004d_e4a0, 0x011f_35a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b9d0, static_exit::drop_ini_setting_30()))
        .with_setting(0x011f_6e5c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ba50, static_exit::drop_ini_setting_31()))
        .with_setting(0x011f_6e68, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bad0, static_exit::drop_ini_setting_32()))
        .with_setting(0x011f_6e74, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bb50, static_exit::drop_ini_setting_33()))
        .with_setting(0x011f_6e80, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bbd0, static_exit::drop_ini_setting_34()))
        .with_setting(0x011f_6e8c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bc50, static_exit::drop_ini_setting_35()))
        .with_setting(0x011f_6e98, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bcd0, static_exit::drop_ini_setting_36()))
        .with_setting(0x011f_6ea4, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bd50, static_exit::drop_ini_setting_37()))
        .with_setting(0x011f_6eb0, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bdd0, static_exit::drop_ini_setting_38()))
        .with_setting(0x011f_6ebc, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_be50, static_exit::drop_ini_setting_39()))
        .with_setting(0x011f_6ec8, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bed0, static_exit::drop_ini_setting_40()))
        .with_setting(0x011f_6ed4, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bf50, static_exit::drop_ini_setting_41()))
        .with_setting(0x011f_6ee0, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_bff0, static_exit::drop_ini_setting_42()))
        .with_setting(0x011f_7130, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c070, static_exit::drop_ini_setting_43()))
        .with_setting(0x011f_713c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c0f0, static_exit::drop_ini_setting_44()))
        .with_setting(0x011f_7148, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c170, static_exit::drop_ini_setting_45()))
        .with_setting(0x011f_7154, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c1f0, static_exit::drop_ini_setting_46()))
        .with_setting(0x011f_7160, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c270, static_exit::drop_ini_setting_47()))
        .with_setting(0x011f_716c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d440, static_exit::drop_ini_setting_48()))
        .with_setting(0x0120_2da8, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d4c0, static_exit::drop_ini_setting_49()))
        .with_setting(0x0120_2db4, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d540, static_exit::drop_ini_setting_50()))
        .with_setting(0x0120_2dc0, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d5c0, static_exit::drop_ini_setting_51()))
        .with_setting(0x0120_2dcc, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d6d0, static_exit::drop_ini_setting_52()))
        .with_setting(0x0120_3120, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d750, static_exit::drop_ini_setting_53()))
        .with_setting(0x0120_312c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d7d0, static_exit::drop_ini_setting_54()))
        .with_setting(0x0120_3138, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d850, static_exit::drop_ini_setting_55()))
        .with_setting(0x0120_3144, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d8d0, static_exit::drop_ini_setting_56()))
        .with_setting(0x0120_3150, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d950, static_exit::drop_ini_setting_57()))
        .with_setting(0x0120_315c, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d9d0, static_exit::drop_ini_setting_58()))
        .with_setting(0x0120_3168, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
}

#[test]
fn setting_from_00fdda50() {
    Diff::new(entry!(0x00fd_da50, static_exit::drop_ini_setting_59()))
        .with_setting(0x0120_3174, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_dad0, static_exit::drop_ini_setting_60()))
        .with_setting(0x0120_3188, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_db50, static_exit::drop_ini_setting_61()))
        .with_setting(0x0120_3194, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_dbd0, static_exit::drop_ini_setting_62()))
        .with_setting(0x0120_31a0, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_dc50, static_exit::drop_ini_setting_63()))
        .with_setting(0x0120_31ac, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e3d0, static_exit::drop_ini_setting_64()))
        .with_setting(0x0126_fac8, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e450, static_exit::drop_ini_setting_65()))
        .with_setting(0x0126_fad4, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e4d0, static_exit::drop_ini_setting_66()))
        .with_setting(0x0126_fae0, 0x0044_f570, 0x011f_96a0)
        .run()
        .assert_same();
}

#[test]
fn reference_from_00fdad30() {
    Diff::new(entry!(0x00fd_ad30, static_exit::release_reference_1()))
        .with_reference(0x011f_36a4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ada0, static_exit::release_reference_2()))
        .with_reference(0x011f_36d4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ae10, static_exit::release_reference_3()))
        .with_reference(0x011f_3f40, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ae70, static_exit::release_reference_4()))
        .with_reference(0x011f_4410, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_aea0, static_exit::release_reference_5()))
        .with_reference(0x011f_4438, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_aed0, static_exit::release_reference_6()))
        .with_reference(0x011f_4444, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_afb0, static_exit::release_reference_7()))
        .with_reference(0x011f_49ac, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b000, static_exit::release_reference_8()))
        .with_reference(0x011f_4a14, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b030, static_exit::release_reference_9()))
        .with_reference(0x011f_4a64, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b060, static_exit::release_reference_10()))
        .with_reference(0x011f_4a7c, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b090, static_exit::release_reference_11()))
        .with_reference(0x011f_5ae8, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b0d0, static_exit::release_reference_12()))
        .with_reference(0x011f_5d28, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b110, static_exit::release_reference_13()))
        .with_reference(0x011f_5e7c, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b140, static_exit::release_reference_14()))
        .with_reference(0x011f_5e74, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b1a0, static_exit::release_reference_15()))
        .with_reference(0x011f_5ed4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b1d0, static_exit::release_reference_16()))
        .with_reference(0x011f_5f3c, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b200, static_exit::release_reference_17()))
        .with_reference(0x011f_5f50, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b230, static_exit::release_reference_18()))
        .with_reference(0x011f_6004, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c380, static_exit::release_reference_19()))
        .with_reference(0x011f_8188, 0x158)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c750, static_exit::release_reference_20()))
        .with_reference(0x011f_9154, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c7b0, static_exit::release_reference_21()))
        .with_reference(0x011f_950c, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c7e0, static_exit::release_reference_22()))
        .with_reference(0x011f_9510, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c810, static_exit::release_reference_23()))
        .with_reference(0x011f_9514, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c840, static_exit::release_reference_24()))
        .with_reference(0x011f_9518, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c870, static_exit::release_reference_25()))
        .with_reference(0x011f_951c, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c8a0, static_exit::release_reference_26()))
        .with_reference(0x011f_9520, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c8d0, static_exit::release_reference_27()))
        .with_reference(0x011f_9524, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c900, static_exit::release_reference_28()))
        .with_reference(0x011f_9528, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c930, static_exit::release_reference_29()))
        .with_reference(0x011f_952c, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c960, static_exit::release_reference_30()))
        .with_reference(0x011f_9530, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c990, static_exit::release_reference_31()))
        .with_reference(0x011f_9534, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c9c0, static_exit::release_reference_32()))
        .with_reference(0x011f_9538, 0)
        .run()
        .assert_same();
}

#[test]
fn reference_from_00fdc9f0() {
    Diff::new(entry!(0x00fd_c9f0, static_exit::release_reference_33()))
        .with_reference(0x011f_953c, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ca20, static_exit::release_reference_34()))
        .with_reference(0x011f_9540, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ca50, static_exit::release_reference_35()))
        .with_reference(0x011f_9544, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ca80, static_exit::release_reference_36()))
        .with_reference(0x011f_95d4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cab0, static_exit::release_reference_37()))
        .with_reference(0x011f_95e4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cae0, static_exit::release_reference_38()))
        .with_reference(0x011f_95e8, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cb10, static_exit::release_reference_39()))
        .with_reference(0x011f_9508, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cb60, static_exit::release_reference_40()))
        .with_reference(0x011f_95d8, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cb90, static_exit::release_reference_41()))
        .with_reference(0x011f_95ec, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cbc0, static_exit::release_reference_42()))
        .with_reference(0x011f_95f0, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cca0, static_exit::release_reference_43()))
        .with_reference(0x011f_a008, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cda0, static_exit::release_reference_44()))
        .with_reference(0x011f_edc4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ce10, static_exit::release_reference_45()))
        .with_reference(0x011f_ffe0, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cef0, static_exit::release_reference_46()))
        .with_reference(0x0120_03f4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cf90, static_exit::release_reference_47()))
        .with_reference(0x0120_07c4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_cfe0, static_exit::release_reference_48()))
        .with_reference(0x0120_0810, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d010, static_exit::release_reference_49()))
        .with_reference(0x0120_0814, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d040, static_exit::release_reference_50()))
        .with_reference(0x0120_0818, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d070, static_exit::release_reference_51()))
        .with_reference(0x0120_083c, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d0a0, static_exit::release_reference_52()))
        .with_reference(0x0120_0840, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d190, static_exit::release_reference_53()))
        .with_reference(0x0120_1f40, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d1c0, static_exit::release_reference_54()))
        .with_reference(0x0120_1f44, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d1f0, static_exit::release_reference_55()))
        .with_reference(0x0120_1f48, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d220, static_exit::release_reference_56()))
        .with_reference(0x0120_1f58, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d250, static_exit::release_reference_57()))
        .with_reference(0x0120_1fc4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d280, static_exit::release_reference_58()))
        .with_reference(0x0120_1fd0, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d2b0, static_exit::release_reference_59()))
        .with_reference(0x0120_21e0, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d2e0, static_exit::release_reference_60()))
        .with_reference(0x0120_21e4, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d3b0, static_exit::release_reference_61()))
        .with_reference(0x0120_24f8, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d3e0, static_exit::release_reference_62()))
        .with_reference(0x0120_24f0, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_d690, static_exit::release_reference_63()))
        .with_reference(0x0120_2e14, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_dce0, static_exit::release_reference_64()))
        .with_reference(0x0120_43c0, 0)
        .run()
        .assert_same();
}

#[test]
fn reference_from_00fdde30() {
    Diff::new(entry!(0x00fd_de30, static_exit::release_reference_65()))
        .with_reference(0x0126_7be0, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e220, static_exit::release_reference_66()))
        .with_reference(0x0126_82f0, 0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e390, static_exit::release_reference_67()))
        .with_reference(0x0126_f910, 0)
        .run()
        .assert_same();
}

#[test]
fn references() {
    Diff::new(entry!(0x00fd_ad60, static_exit::drop_string_1()))
        .with_references(0x011f_36c4 + 4, 1, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_ad80, static_exit::drop_string_2()))
        .with_references(0x011f_36cc + 4, 1, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_add0, static_exit::drop_string_3()))
        .with_references(0x011f_3ec0 + 4, 1, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_adf0, static_exit::drop_string_4()))
        .with_references(0x011f_3ec4 + 4, 1, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_af10, static_exit::release_objects_1()))
        .with_references(0x011f_453c, 10, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_af80, static_exit::release_strings_1()))
        .with_references(0x011f_49d8, 10, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_afe0, static_exit::drop_string_5()))
        .with_references(0x011f_49e0 + 4, 1, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_b170, static_exit::release_strings_2()))
        .with_references(0x011f_5eac, 4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e170, static_exit::drop_string_6()))
        .with_references(0x0126_8174 + 4, 1, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e1b0, static_exit::drop_string_7()))
        .with_references(0x0126_826c + 4, 1, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e1d0, static_exit::drop_string_8()))
        .with_references(0x0126_8290 + 4, 1, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e2e0, static_exit::release_objects_2()))
        .with_references(0x0126_f508, 256, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_e370, static_exit::drop_string_9()))
        .with_references(0x0126_f750 + 4, 1, true)
        .run()
        .assert_same();
}

#[test]
fn empty() {
    Diff::new(entry!(0x00fd_b640, static_exit::empty_1()))
        .with_empty()
        .run()
        .assert_same();
    Diff::new(entry!(0x00fd_c7a0, static_exit::empty_2()))
        .with_empty()
        .run()
        .assert_same();
}

#[test]
fn spline_map() {
    Diff::new(entry!(0x00fd_c690, static_exit::destroy_spline_map()))
        .with_spline_map()
        .run()
        .assert_same();
}

#[test]
fn stage() {
    Diff::new(entry!(0x00fd_e350, static_exit::release_stage()))
        .with_stage()
        .goes_by_address(&[0x00e7_ecd0])
        .run()
        .assert_same();
}
