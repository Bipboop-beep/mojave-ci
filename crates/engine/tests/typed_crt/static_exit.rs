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

fn check_reference(d: Diff, slot: u32, adjust: u32) {
    d.common()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(move |e, c| {
            with_counter(e);
            map_page(e, slot);
            let held = object(e, adjust, c.word(0));
            e.mem.set_u32(slot, held);
            vec![]
        })
        .run()
        .assert_same();
}
fn check_references(d: Diff, end: u32, count: u32, strings: bool) {
    d.common()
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
        .run()
        .assert_same();
}

fn check_setting(d: Diff, global: u32, getter: u32, singleton: u32) {
    d.common()
        .inputs(&[])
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
        .run()
        .assert_same();
}

fn check_vector(d: Diff, base: u32, bytes: u32) {
    d.common()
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
            for destructor in [
                0x0048_9070,
                0x0044_f4f0,
                0x0083_b7d0,
                0x00af_c720,
                0x00b6_6f20,
                0x00b7_9930,
            ] {
                e.register(destructor, |_, _| ret(0));
            }
            vec![]
        })
        .run()
        .assert_same();
}

fn check_lock(d: Diff) {
    d.common()
        .inputs(&[])
        .setup(|e, _| {
            e.register(0x00fd_f058, |_, _| ret(0));
            vec![]
        })
        .run()
        .assert_same();
}

fn check_stage(d: Diff) {
    const STAGE: u32 = 0x0126_f730;
    const REF_COUNT: u32 = 0x60;
    d.common()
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
        .run()
        .assert_same();
}

fn check_global(d: Diff, global: u32) {
    const STORAGE: u32 = 0x010b_7f08;
    d.common()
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
        .run()
        .assert_same();
}
fn check_spline_map(d: Diff) {
    const MAP: u32 = 0x011f_8e2c;
    const HEAD: u32 = 0x18;
    const NIL: u32 = 0x2d;
    const NODE_SIZE: u32 = 0x30;
    const DEALLOCATE: u32 = 0x00aa_4060;
    d.common()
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
        .run()
        .assert_same();
}
fn check_empty(d: Diff) {
    d.common()
        .inputs(&[])
        .setup(|_, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn vector() {
    check_vector(
        Diff::new(entry!(0x00fc_9090, static_exit::destroy_array_00fc9090())),
        0x011c_5d10,
        0x18 * 0x14,
    );
    check_vector(
        Diff::new(entry!(0x00fc_9a10, static_exit::destroy_array_00fc9a10())),
        0x011c_7804,
        0x4 * 0x3,
    );
    check_vector(
        Diff::new(entry!(0x00fc_9a60, static_exit::destroy_array_00fc9a60())),
        0x011c_7860,
        0x4 * 0x3,
    );
    check_vector(
        Diff::new(entry!(0x00fc_b260, static_exit::destroy_array_00fcb260())),
        0x011c_b3e0,
        0x8 * 0xe,
    );
    check_vector(
        Diff::new(entry!(0x00fc_b280, static_exit::destroy_array_00fcb280())),
        0x011c_b450,
        0x8 * 0xe,
    );
    check_vector(
        Diff::new(entry!(0x00fc_b8c0, static_exit::destroy_array_00fcb8c0())),
        0x011c_bf60,
        0x54 * 0x2,
    );
    check_vector(
        Diff::new(entry!(0x00fd_7ad0, static_exit::destroy_array_00fd7ad0())),
        0x011d_8828,
        0x1c * 0x3,
    );
    check_vector(
        Diff::new(entry!(0x00fd_7f30, static_exit::destroy_array_00fd7f30())),
        0x011d_a1b0,
        0xc * 0x5,
    );
    check_vector(
        Diff::new(entry!(0x00fd_8c20, static_exit::destroy_array_00fd8c20())),
        0x011d_d9e8,
        0x24 * 0x14,
    );
    check_vector(
        Diff::new(entry!(0x00fd_c3c0, static_exit::destroy_array_00fdc3c0())),
        0x011f_8190,
        0x4 * 0x12,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cb40, static_exit::destroy_array_00fdcb40())),
        0x011f_9548,
        0x4 * 0x23,
    );
    check_vector(
        Diff::new(entry!(0x00fd_ccd0, static_exit::destroy_array_00fdccd0())),
        0x011f_a024,
        0x4 * 0xa,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cd00, static_exit::destroy_array_00fdcd00())),
        0x011f_da48,
        0x4 * 0xd0,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cd20, static_exit::destroy_array_00fdcd20())),
        0x011f_dd88,
        0x4 * 0x9c,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cd40, static_exit::destroy_array_00fdcd40())),
        0x011f_ebd8,
        0x4 * 0x16,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cd60, static_exit::destroy_array_00fdcd60())),
        0x011f_ec30,
        0x4 * 0x16,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cd80, static_exit::destroy_array_00fdcd80())),
        0x011f_dff8,
        0x4 * 0x2f7,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cdd0, static_exit::destroy_array_00fdcdd0())),
        0x011f_f4a0,
        0x4 * 0x3,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cdf0, static_exit::destroy_array_00fdcdf0())),
        0x011f_f4ac,
        0x4 * 0x6,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cf30, static_exit::destroy_array_00fdcf30())),
        0x0120_05c8,
        0x4 * 0x2,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cf50, static_exit::destroy_array_00fdcf50())),
        0x0120_05d0,
        0x4 * 0x4,
    );
    check_vector(
        Diff::new(entry!(0x00fd_cf70, static_exit::destroy_array_00fdcf70())),
        0x0120_05e0,
        0x4,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d0d0, static_exit::destroy_array_00fdd0d0())),
        0x0120_0c48,
        0x4 * 0x32,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d0f0, static_exit::destroy_array_00fdd0f0())),
        0x0120_0d10,
        0x4 * 0x32,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d110, static_exit::destroy_array_00fdd110())),
        0x0120_0dd8,
        0x4 * 0x39,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d130, static_exit::destroy_array_00fdd130())),
        0x0120_1080,
        0x4 * 0x11,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d150, static_exit::destroy_array_00fdd150())),
        0x0120_10c4,
        0x4 * 0xa,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d170, static_exit::destroy_array_00fdd170())),
        0x0120_0ec0,
        0x4 * 0x70,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d310, static_exit::destroy_array_00fdd310())),
        0x0120_2230,
        0x4 * 0x21,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d330, static_exit::destroy_array_00fdd330())),
        0x0120_22c0,
        0x4 * 0x1a,
    );
    check_vector(
        Diff::new(entry!(0x00fd_d350, static_exit::destroy_array_00fdd350())),
        0x0120_2350,
        0x4 * 0x1e,
    );
}

#[test]
fn global_from_00fda000() {
    check_global(
        Diff::new(entry!(0x00fd_a000, static_exit::destroy_base_00fda000())),
        0x011f_32f4,
    );
    check_global(
        Diff::new(entry!(0x00fd_a020, static_exit::drop_map_00fda020())),
        0x011f_3308,
    );
    check_global(
        Diff::new(entry!(0x00fd_a0a0, static_exit::destroy_global_00fda0a0())),
        0x011f_3318,
    );
    check_global(
        Diff::new(entry!(0x00fd_a0f0, static_exit::destroy_global_00fda0f0())),
        0x011f_3324,
    );
    check_global(
        Diff::new(entry!(0x00fd_a150, static_exit::destroy_global_00fda150())),
        0x011f_3348,
    );
    check_global(
        Diff::new(entry!(0x00fd_a170, static_exit::destroy_global_00fda170())),
        0x011f_3350,
    );
    check_global(
        Diff::new(entry!(0x00fd_a190, static_exit::drop_map_00fda190())),
        0x011f_3358,
    );
    check_global(
        Diff::new(entry!(0x00fd_a7c0, static_exit::destroy_global_00fda7c0())),
        0x011f_34e0,
    );
    check_global(
        Diff::new(entry!(0x00fd_a7e0, static_exit::destroy_global_00fda7e0())),
        0x011f_34f4,
    );
    check_global(
        Diff::new(entry!(0x00fd_a800, static_exit::reset_array_00fda800())),
        0x011f_3508,
    );
    check_global(
        Diff::new(entry!(0x00fd_af60, static_exit::release_handle_00fdaf60())),
        0x011f_4798,
    );
    check_global(
        Diff::new(entry!(0x00fd_b100, static_exit::free_array_00fdb100())),
        0x011f_5e44,
    );
    check_global(
        Diff::new(entry!(0x00fd_b270, static_exit::destroy_block_00fdb270())),
        0x011a_c040,
    );
    check_global(
        Diff::new(entry!(0x00fd_c410, static_exit::delete_ints_00fdc410())),
        0x011f_8bdc,
    );
    check_global(
        Diff::new(entry!(0x00fd_c490, static_exit::tidy_string_00fdc490())),
        0x011f_8ba4,
    );
    check_global(
        Diff::new(entry!(0x00fd_c4b0, static_exit::tidy_string_00fdc4b0())),
        0x011f_8b84,
    );
    check_global(
        Diff::new(entry!(0x00fd_c4d0, static_exit::delete_words_00fdc4d0())),
        0x011f_8c68,
    );
    check_global(
        Diff::new(entry!(0x00fd_c530, static_exit::delete_words_00fdc530())),
        0x011f_8c18,
    );
    check_global(
        Diff::new(entry!(0x00fd_c590, static_exit::delete_words_00fdc590())),
        0x011f_8c50,
    );
    check_global(
        Diff::new(entry!(0x00fd_c5f0, static_exit::delete_words_00fdc5f0())),
        0x011f_8c80,
    );
    check_global(
        Diff::new(entry!(0x00fd_c660, static_exit::delete_block_00fdc660())),
        0x011f_8d84,
    );
    check_global(
        Diff::new(entry!(0x00fd_c720, static_exit::reset_vtable_00fdc720())),
        0x011f_8ebc,
    );
    check_global(
        Diff::new(entry!(0x00fd_cc30, static_exit::destroy_global_00fdcc30())),
        0x011f_9670,
    );
    check_global(
        Diff::new(entry!(0x00fd_cc40, static_exit::destroy_global_00fdcc40())),
        0x011f_965c,
    );
    check_global(
        Diff::new(entry!(0x00fd_cc80, static_exit::destroy_global_00fdcc80())),
        0x011f_9f08,
    );
    check_global(
        Diff::new(entry!(0x00fd_cc90, static_exit::destroy_global_00fdcc90())),
        0x011f_9f1c,
    );
    check_global(
        Diff::new(entry!(0x00fd_ce40, static_exit::drop_buffer_00fdce40())),
        0x011a_da00,
    );
    check_global(
        Diff::new(entry!(0x00fd_ce80, static_exit::drop_buffer_00fdce80())),
        0x011a_da10,
    );
    check_global(
        Diff::new(entry!(0x00fd_cfc0, static_exit::destroy_block_00fdcfc0())),
        0x011a_e5d8,
    );
    check_global(
        Diff::new(entry!(0x00fd_d640, static_exit::destroy_three_00fdd640())),
        0x0120_2e20,
    );
    check_global(
        Diff::new(entry!(0x00fd_dd20, static_exit::reset_vtable_00fddd20())),
        0x0126_782c,
    );
    check_global(
        Diff::new(entry!(0x00fd_dd30, static_exit::reset_vtable_00fddd30())),
        0x0126_7b0c,
    );
}

#[test]
fn global_from_00fddd40() {
    check_global(
        Diff::new(entry!(0x00fd_dd40, static_exit::destroy_base_00fddd40())),
        0x0126_7b54,
    );
    check_global(
        Diff::new(entry!(0x00fd_e150, static_exit::release_handle_00fde150())),
        0x0126_8108,
    );
    check_global(
        Diff::new(entry!(0x00fd_e190, static_exit::release_handle_00fde190())),
        0x0126_81d8,
    );
    check_global(
        Diff::new(entry!(0x00fd_e250, static_exit::release_handle_00fde250())),
        0x0126_835c,
    );
    check_global(
        Diff::new(entry!(0x00fd_e270, static_exit::release_handle_00fde270())),
        0x0126_87c8,
    );
    check_global(
        Diff::new(entry!(0x00fd_e280, static_exit::reset_vtable_00fde280())),
        0x0126_87fc,
    );
    check_global(
        Diff::new(entry!(0x00fd_e290, static_exit::reset_vtable_00fde290())),
        0x0126_8b0c,
    );
    check_global(
        Diff::new(entry!(0x00fd_e2a0, static_exit::reset_vtable_00fde2a0())),
        0x0126_9b78,
    );
    check_global(
        Diff::new(entry!(0x00fd_e2b0, static_exit::reset_vtable_00fde2b0())),
        0x011b_7c00,
    );
    check_global(
        Diff::new(entry!(0x00fd_e2c0, static_exit::reset_vtable_00fde2c0())),
        0x0126_a420,
    );
    check_global(
        Diff::new(entry!(0x00fd_e2d0, static_exit::reset_vtable_00fde2d0())),
        0x011b_dee0,
    );
    check_global(
        Diff::new(entry!(0x00fd_e3c0, static_exit::reset_vtable_00fde3c0())),
        0x0126_fa68,
    );
}

#[test]
fn lock() {
    check_lock(Diff::new(entry!(
        0x00fd_a140,
        static_exit::delete_lock_00fda140()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_a3b0,
        static_exit::delete_lock_00fda3b0()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_ae40,
        static_exit::delete_lock_00fdae40()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_ae60,
        static_exit::delete_lock_00fdae60()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_af00,
        static_exit::delete_lock_00fdaf00()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_af50,
        static_exit::delete_lock_00fdaf50()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_af70,
        static_exit::delete_lock_00fdaf70()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_b0c0,
        static_exit::delete_lock_00fdb0c0()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_b260,
        static_exit::delete_lock_00fdb260()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_b2a0,
        static_exit::delete_lock_00fdb2a0()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_b2b0,
        static_exit::delete_lock_00fdb2b0()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_c370,
        static_exit::delete_lock_00fdc370()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_c3f0,
        static_exit::delete_lock_00fdc3f0()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_c480,
        static_exit::delete_lock_00fdc480()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_d410,
        static_exit::delete_lock_00fdd410()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_d430,
        static_exit::delete_lock_00fdd430()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_dcd0,
        static_exit::delete_lock_00fddcd0()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_e140,
        static_exit::delete_lock_00fde140()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_e160,
        static_exit::delete_lock_00fde160()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_e1a0,
        static_exit::delete_lock_00fde1a0()
    )));
    check_lock(Diff::new(entry!(
        0x00fd_e330,
        static_exit::delete_lock_00fde330()
    )));
}

#[test]
fn setting_from_00fda210() {
    check_setting(
        Diff::new(entry!(
            0x00fd_a210,
            static_exit::drop_ini_setting_00fda210()
        )),
        0x011f_3368,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a2b0,
            static_exit::drop_ini_setting_00fda2b0()
        )),
        0x011f_33bc,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a330,
            static_exit::drop_ini_setting_00fda330()
        )),
        0x011f_33c8,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a3c0,
            static_exit::drop_ini_setting_00fda3c0()
        )),
        0x011f_3414,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a440,
            static_exit::drop_ini_setting_00fda440()
        )),
        0x011f_3420,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a4c0,
            static_exit::drop_ini_setting_00fda4c0()
        )),
        0x011f_342c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a540,
            static_exit::drop_ini_setting_00fda540()
        )),
        0x011f_3438,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a5c0,
            static_exit::drop_ini_setting_00fda5c0()
        )),
        0x011f_3444,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a640,
            static_exit::drop_ini_setting_00fda640()
        )),
        0x011f_3450,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a6c0,
            static_exit::drop_ini_setting_00fda6c0()
        )),
        0x011f_345c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a740,
            static_exit::drop_ini_setting_00fda740()
        )),
        0x011f_3468,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a830,
            static_exit::drop_ini_setting_00fda830()
        )),
        0x011f_35d0,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a8b0,
            static_exit::drop_ini_setting_00fda8b0()
        )),
        0x011f_35dc,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a930,
            static_exit::drop_ini_setting_00fda930()
        )),
        0x011f_35e8,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_a9b0,
            static_exit::drop_ini_setting_00fda9b0()
        )),
        0x011f_35f4,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_aa30,
            static_exit::drop_ini_setting_00fdaa30()
        )),
        0x011f_3600,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_aab0,
            static_exit::drop_ini_setting_00fdaab0()
        )),
        0x011f_360c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_ab30,
            static_exit::drop_ini_setting_00fdab30()
        )),
        0x011f_3618,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_abb0,
            static_exit::drop_ini_setting_00fdabb0()
        )),
        0x011f_3624,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_ac30,
            static_exit::drop_ini_setting_00fdac30()
        )),
        0x011f_3638,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_acb0,
            static_exit::drop_ini_setting_00fdacb0()
        )),
        0x011f_3644,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b2c0,
            static_exit::drop_ini_setting_00fdb2c0()
        )),
        0x011f_6d9c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b340,
            static_exit::drop_ini_setting_00fdb340()
        )),
        0x011f_6da8,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b3c0,
            static_exit::drop_ini_setting_00fdb3c0()
        )),
        0x011f_6db4,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b440,
            static_exit::drop_ini_setting_00fdb440()
        )),
        0x011f_6dc0,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b4c0,
            static_exit::drop_ini_setting_00fdb4c0()
        )),
        0x011f_6dcc,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b540,
            static_exit::drop_ini_setting_00fdb540()
        )),
        0x011f_6dd8,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b5c0,
            static_exit::drop_ini_setting_00fdb5c0()
        )),
        0x011f_6de4,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b650,
            static_exit::drop_ini_setting_00fdb650()
        )),
        0x011f_6dfc,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b6d0,
            static_exit::drop_pref_setting_00fdb6d0()
        )),
        0x011f_6e14,
        0x004d_e4a0,
        0x011f_35a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b750,
            static_exit::drop_pref_setting_00fdb750()
        )),
        0x011f_6e20,
        0x004d_e4a0,
        0x011f_35a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b7d0,
            static_exit::drop_pref_setting_00fdb7d0()
        )),
        0x011f_6e2c,
        0x004d_e4a0,
        0x011f_35a0,
    );
}

#[test]
fn setting_from_00fdb850() {
    check_setting(
        Diff::new(entry!(
            0x00fd_b850,
            static_exit::drop_pref_setting_00fdb850()
        )),
        0x011f_6e38,
        0x004d_e4a0,
        0x011f_35a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b8d0,
            static_exit::drop_pref_setting_00fdb8d0()
        )),
        0x011f_6e44,
        0x004d_e4a0,
        0x011f_35a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b950,
            static_exit::drop_pref_setting_00fdb950()
        )),
        0x011f_6e50,
        0x004d_e4a0,
        0x011f_35a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_b9d0,
            static_exit::drop_ini_setting_00fdb9d0()
        )),
        0x011f_6e5c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_ba50,
            static_exit::drop_ini_setting_00fdba50()
        )),
        0x011f_6e68,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bad0,
            static_exit::drop_ini_setting_00fdbad0()
        )),
        0x011f_6e74,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bb50,
            static_exit::drop_ini_setting_00fdbb50()
        )),
        0x011f_6e80,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bbd0,
            static_exit::drop_ini_setting_00fdbbd0()
        )),
        0x011f_6e8c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bc50,
            static_exit::drop_ini_setting_00fdbc50()
        )),
        0x011f_6e98,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bcd0,
            static_exit::drop_ini_setting_00fdbcd0()
        )),
        0x011f_6ea4,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bd50,
            static_exit::drop_ini_setting_00fdbd50()
        )),
        0x011f_6eb0,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bdd0,
            static_exit::drop_ini_setting_00fdbdd0()
        )),
        0x011f_6ebc,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_be50,
            static_exit::drop_ini_setting_00fdbe50()
        )),
        0x011f_6ec8,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bed0,
            static_exit::drop_ini_setting_00fdbed0()
        )),
        0x011f_6ed4,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bf50,
            static_exit::drop_ini_setting_00fdbf50()
        )),
        0x011f_6ee0,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_bff0,
            static_exit::drop_ini_setting_00fdbff0()
        )),
        0x011f_7130,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_c070,
            static_exit::drop_ini_setting_00fdc070()
        )),
        0x011f_713c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_c0f0,
            static_exit::drop_ini_setting_00fdc0f0()
        )),
        0x011f_7148,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_c170,
            static_exit::drop_ini_setting_00fdc170()
        )),
        0x011f_7154,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_c1f0,
            static_exit::drop_ini_setting_00fdc1f0()
        )),
        0x011f_7160,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_c270,
            static_exit::drop_ini_setting_00fdc270()
        )),
        0x011f_716c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d440,
            static_exit::drop_ini_setting_00fdd440()
        )),
        0x0120_2da8,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d4c0,
            static_exit::drop_ini_setting_00fdd4c0()
        )),
        0x0120_2db4,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d540,
            static_exit::drop_ini_setting_00fdd540()
        )),
        0x0120_2dc0,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d5c0,
            static_exit::drop_ini_setting_00fdd5c0()
        )),
        0x0120_2dcc,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d6d0,
            static_exit::drop_ini_setting_00fdd6d0()
        )),
        0x0120_3120,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d750,
            static_exit::drop_ini_setting_00fdd750()
        )),
        0x0120_312c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d7d0,
            static_exit::drop_ini_setting_00fdd7d0()
        )),
        0x0120_3138,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d850,
            static_exit::drop_ini_setting_00fdd850()
        )),
        0x0120_3144,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d8d0,
            static_exit::drop_ini_setting_00fdd8d0()
        )),
        0x0120_3150,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d950,
            static_exit::drop_ini_setting_00fdd950()
        )),
        0x0120_315c,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_d9d0,
            static_exit::drop_ini_setting_00fdd9d0()
        )),
        0x0120_3168,
        0x0044_f570,
        0x011f_96a0,
    );
}

#[test]
fn setting_from_00fdda50() {
    check_setting(
        Diff::new(entry!(
            0x00fd_da50,
            static_exit::drop_ini_setting_00fdda50()
        )),
        0x0120_3174,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_dad0,
            static_exit::drop_ini_setting_00fddad0()
        )),
        0x0120_3188,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_db50,
            static_exit::drop_ini_setting_00fddb50()
        )),
        0x0120_3194,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_dbd0,
            static_exit::drop_ini_setting_00fddbd0()
        )),
        0x0120_31a0,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_dc50,
            static_exit::drop_ini_setting_00fddc50()
        )),
        0x0120_31ac,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_e3d0,
            static_exit::drop_ini_setting_00fde3d0()
        )),
        0x0126_fac8,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_e450,
            static_exit::drop_ini_setting_00fde450()
        )),
        0x0126_fad4,
        0x0044_f570,
        0x011f_96a0,
    );
    check_setting(
        Diff::new(entry!(
            0x00fd_e4d0,
            static_exit::drop_ini_setting_00fde4d0()
        )),
        0x0126_fae0,
        0x0044_f570,
        0x011f_96a0,
    );
}

#[test]
fn reference_from_00fdad30() {
    check_reference(
        Diff::new(entry!(
            0x00fd_ad30,
            static_exit::release_reference_00fdad30()
        )),
        0x011f_36a4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_ada0,
            static_exit::release_reference_00fdada0()
        )),
        0x011f_36d4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_ae10,
            static_exit::release_reference_00fdae10()
        )),
        0x011f_3f40,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_ae70,
            static_exit::release_reference_00fdae70()
        )),
        0x011f_4410,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_aea0,
            static_exit::release_reference_00fdaea0()
        )),
        0x011f_4438,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_aed0,
            static_exit::release_reference_00fdaed0()
        )),
        0x011f_4444,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_afb0,
            static_exit::release_reference_00fdafb0()
        )),
        0x011f_49ac,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b000,
            static_exit::release_reference_00fdb000()
        )),
        0x011f_4a14,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b030,
            static_exit::release_reference_00fdb030()
        )),
        0x011f_4a64,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b060,
            static_exit::release_reference_00fdb060()
        )),
        0x011f_4a7c,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b090,
            static_exit::release_reference_00fdb090()
        )),
        0x011f_5ae8,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b0d0,
            static_exit::release_reference_00fdb0d0()
        )),
        0x011f_5d28,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b110,
            static_exit::release_reference_00fdb110()
        )),
        0x011f_5e7c,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b140,
            static_exit::release_reference_00fdb140()
        )),
        0x011f_5e74,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b1a0,
            static_exit::release_reference_00fdb1a0()
        )),
        0x011f_5ed4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b1d0,
            static_exit::release_reference_00fdb1d0()
        )),
        0x011f_5f3c,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b200,
            static_exit::release_reference_00fdb200()
        )),
        0x011f_5f50,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_b230,
            static_exit::release_reference_00fdb230()
        )),
        0x011f_6004,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c380,
            static_exit::release_reference_00fdc380()
        )),
        0x011f_8188,
        0x158,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c750,
            static_exit::release_reference_00fdc750()
        )),
        0x011f_9154,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c7b0,
            static_exit::release_reference_00fdc7b0()
        )),
        0x011f_950c,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c7e0,
            static_exit::release_reference_00fdc7e0()
        )),
        0x011f_9510,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c810,
            static_exit::release_reference_00fdc810()
        )),
        0x011f_9514,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c840,
            static_exit::release_reference_00fdc840()
        )),
        0x011f_9518,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c870,
            static_exit::release_reference_00fdc870()
        )),
        0x011f_951c,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c8a0,
            static_exit::release_reference_00fdc8a0()
        )),
        0x011f_9520,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c8d0,
            static_exit::release_reference_00fdc8d0()
        )),
        0x011f_9524,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c900,
            static_exit::release_reference_00fdc900()
        )),
        0x011f_9528,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c930,
            static_exit::release_reference_00fdc930()
        )),
        0x011f_952c,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c960,
            static_exit::release_reference_00fdc960()
        )),
        0x011f_9530,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c990,
            static_exit::release_reference_00fdc990()
        )),
        0x011f_9534,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_c9c0,
            static_exit::release_reference_00fdc9c0()
        )),
        0x011f_9538,
        0,
    );
}

#[test]
fn reference_from_00fdc9f0() {
    check_reference(
        Diff::new(entry!(
            0x00fd_c9f0,
            static_exit::release_reference_00fdc9f0()
        )),
        0x011f_953c,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_ca20,
            static_exit::release_reference_00fdca20()
        )),
        0x011f_9540,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_ca50,
            static_exit::release_reference_00fdca50()
        )),
        0x011f_9544,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_ca80,
            static_exit::release_reference_00fdca80()
        )),
        0x011f_95d4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cab0,
            static_exit::release_reference_00fdcab0()
        )),
        0x011f_95e4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cae0,
            static_exit::release_reference_00fdcae0()
        )),
        0x011f_95e8,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cb10,
            static_exit::release_reference_00fdcb10()
        )),
        0x011f_9508,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cb60,
            static_exit::release_reference_00fdcb60()
        )),
        0x011f_95d8,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cb90,
            static_exit::release_reference_00fdcb90()
        )),
        0x011f_95ec,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cbc0,
            static_exit::release_reference_00fdcbc0()
        )),
        0x011f_95f0,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cca0,
            static_exit::release_reference_00fdcca0()
        )),
        0x011f_a008,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cda0,
            static_exit::release_reference_00fdcda0()
        )),
        0x011f_edc4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_ce10,
            static_exit::release_reference_00fdce10()
        )),
        0x011f_ffe0,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cef0,
            static_exit::release_reference_00fdcef0()
        )),
        0x0120_03f4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cf90,
            static_exit::release_reference_00fdcf90()
        )),
        0x0120_07c4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_cfe0,
            static_exit::release_reference_00fdcfe0()
        )),
        0x0120_0810,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d010,
            static_exit::release_reference_00fdd010()
        )),
        0x0120_0814,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d040,
            static_exit::release_reference_00fdd040()
        )),
        0x0120_0818,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d070,
            static_exit::release_reference_00fdd070()
        )),
        0x0120_083c,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d0a0,
            static_exit::release_reference_00fdd0a0()
        )),
        0x0120_0840,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d190,
            static_exit::release_reference_00fdd190()
        )),
        0x0120_1f40,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d1c0,
            static_exit::release_reference_00fdd1c0()
        )),
        0x0120_1f44,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d1f0,
            static_exit::release_reference_00fdd1f0()
        )),
        0x0120_1f48,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d220,
            static_exit::release_reference_00fdd220()
        )),
        0x0120_1f58,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d250,
            static_exit::release_reference_00fdd250()
        )),
        0x0120_1fc4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d280,
            static_exit::release_reference_00fdd280()
        )),
        0x0120_1fd0,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d2b0,
            static_exit::release_reference_00fdd2b0()
        )),
        0x0120_21e0,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d2e0,
            static_exit::release_reference_00fdd2e0()
        )),
        0x0120_21e4,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d3b0,
            static_exit::release_reference_00fdd3b0()
        )),
        0x0120_24f8,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d3e0,
            static_exit::release_reference_00fdd3e0()
        )),
        0x0120_24f0,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_d690,
            static_exit::release_reference_00fdd690()
        )),
        0x0120_2e14,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_dce0,
            static_exit::release_reference_00fddce0()
        )),
        0x0120_43c0,
        0,
    );
}

#[test]
fn reference_from_00fdde30() {
    check_reference(
        Diff::new(entry!(
            0x00fd_de30,
            static_exit::release_reference_00fdde30()
        )),
        0x0126_7be0,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_e220,
            static_exit::release_reference_00fde220()
        )),
        0x0126_82f0,
        0,
    );
    check_reference(
        Diff::new(entry!(
            0x00fd_e390,
            static_exit::release_reference_00fde390()
        )),
        0x0126_f910,
        0,
    );
}

#[test]
fn references() {
    check_references(
        Diff::new(entry!(0x00fd_ad60, static_exit::drop_string_00fdad60())),
        0x011f_36c4 + 4,
        1,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_ad80, static_exit::drop_string_00fdad80())),
        0x011f_36cc + 4,
        1,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_add0, static_exit::drop_string_00fdadd0())),
        0x011f_3ec0 + 4,
        1,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_adf0, static_exit::drop_string_00fdadf0())),
        0x011f_3ec4 + 4,
        1,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_af10, static_exit::release_objects_00fdaf10())),
        0x011f_453c,
        10,
        false,
    );
    check_references(
        Diff::new(entry!(0x00fd_af80, static_exit::release_strings_00fdaf80())),
        0x011f_49d8,
        10,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_afe0, static_exit::drop_string_00fdafe0())),
        0x011f_49e0 + 4,
        1,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_b170, static_exit::release_strings_00fdb170())),
        0x011f_5eac,
        4,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_e170, static_exit::drop_string_00fde170())),
        0x0126_8174 + 4,
        1,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_e1b0, static_exit::drop_string_00fde1b0())),
        0x0126_826c + 4,
        1,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_e1d0, static_exit::drop_string_00fde1d0())),
        0x0126_8290 + 4,
        1,
        true,
    );
    check_references(
        Diff::new(entry!(0x00fd_e2e0, static_exit::release_objects_00fde2e0())),
        0x0126_f508,
        256,
        false,
    );
    check_references(
        Diff::new(entry!(0x00fd_e370, static_exit::drop_string_00fde370())),
        0x0126_f750 + 4,
        1,
        true,
    );
}

#[test]
fn empty() {
    check_empty(Diff::new(entry!(
        0x00fd_b640,
        static_exit::empty_00fdb640()
    )));
    check_empty(Diff::new(entry!(
        0x00fd_c7a0,
        static_exit::empty_00fdc7a0()
    )));
}

#[test]
fn spline_map() {
    check_spline_map(Diff::new(entry!(
        0x00fd_c690,
        static_exit::destroy_spline_map_00fdc690()
    )));
}

#[test]
fn stage() {
    check_stage(Diff::new(entry!(
        0x00fd_e350,
        static_exit::release_stage_00fde350()
    )));
}
