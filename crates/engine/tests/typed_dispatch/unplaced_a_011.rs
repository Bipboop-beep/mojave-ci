//! Differential tests for the non-pathing functions of batch `unplaced-a-011`
//! (`engine_typed::dispatch::unplaced_a_011`).

#[path = "../bs_test_support/unplaced.rs"]
mod support;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::{
    ai, animation, audio, bs_core, cell_refs, crt,
    dispatch::{self, unplaced_a_011},
    extra_data, forms, game_update, interface, pathing, scene,
};
use support::{alloc_filled, CallCount};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const TICKS: u32 = 0x0045_7fe0;
const FREE_LIST_NODE: u32 = 0x004a_49e0;
const POINTER_INIT: u32 = 0x0063_3c90;
const BS_AUDIO_QUEUE: u32 = 0x00ad_8510;
const UPPERCASE_BUFFER: u32 = 0x0073_0490;
const HACKING_CHECK: u32 = 0x0076_a3b0;
const RACE_SEX_DTOR: u32 = 0x007f_ed10;
const TEXT_TABLE: u32 = 0x011f_32f4;
const INITIAL_LOAD_FLAG: u32 = 0x011a_0294;

#[test]
fn hacking_chain_node_methods() {
    Diff::new(entry!(
        0x0076_b780,
        unplaced_a_011::first_word_equals(Ptr, u32) -> bool
    ))
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 9, 0x6b6b_6b6b]), Input::Of(&[0, 9])])
    .setup(|e, c| {
        let this = alloc_filled(e, 0x10);
        e.mem.set_u32(this, c.word(0));
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0076_b900,
        unplaced_a_011::chain_node_copy_construct(Ptr, u32) -> Ptr
    ))
    .family(&dispatch::DISPATCH)
    .family(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[0x1122_3344, 0])])
    .setup(|e, c| {
        let this = alloc_filled(e, 0x10);
        let src = alloc_filled(e, 0x10);
        e.mem.set_u32(src, c.word(0));
        vec![this, src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0076_b930,
        unplaced_a_011::chain_node_construct(Ptr) -> Ptr
    ))
    .family(&dispatch::DISPATCH)
    .family(&cell_refs::CELL_REFS)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| vec![alloc_filled(e, 0x10)])
    .run()
    .assert_same();

    let deletes = CallCount::default();
    let counts = deletes.clone();
    Diff::new(entry!(0x0076_b7a0, unplaced_a_011::chain_node_clear(Ptr)))
        .family(&dispatch::DISPATCH)
        .family(&extra_data::EXTRA_DATA)
        .family(&cell_refs::CELL_REFS)
        .goes_by_address(&[OPERATOR_DELETE])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(move |e, c| {
            let record = counts.expect(if c.word(0) == 0 { 0 } else { 2 });
            e.register_double(OPERATOR_DELETE, move |_, _| {
                record();
                Ret::default()
            });
            let this = alloc_filled(e, 0x10);
            if c.word(0) == 0 {
                e.mem.set_u32(this + 0xc, 0);
            } else {
                let n1 = alloc_filled(e, 0x10);
                let n2 = alloc_filled(e, 0x10);
                e.mem.set_u32(this + 0xc, n1);
                e.mem.set_u32(n1 + 0xc, n2);
                e.mem.set_u32(n2 + 0xc, 0);
            }
            vec![this]
        })
        .run()
        .assert_same();

    deletes.assert_complete();

    Diff::new(entry!(
        0x0076_b8a0,
        unplaced_a_011::chain_node_destruct(Ptr)
    ))
    .family(&dispatch::DISPATCH)
    .family(&extra_data::EXTRA_DATA)
    .family(&cell_refs::CELL_REFS)
    .goes_by_address(&[OPERATOR_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register_double(OPERATOR_DELETE, |_, _| Ret::default());
        let this = alloc_filled(e, 0x10);
        if c.word(0) == 0 {
            e.mem.set_u32(this + 0xc, 0);
        } else {
            let n1 = alloc_filled(e, 0x10);
            e.mem.set_u32(this + 0xc, n1);
            e.mem.set_u32(n1 + 0xc, 0);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0076_b870,
        unplaced_a_011::chain_node_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&dispatch::DISPATCH)
    .family(&extra_data::EXTRA_DATA)
    .family(&cell_refs::CELL_REFS)
    .goes_by_address(&[OPERATOR_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register_double(OPERATOR_DELETE, |_, _| Ret::default());
        let this = alloc_filled(e, 0x10);
        let child = alloc_filled(e, 0x10);
        e.mem.set_u32(this + 0xc, child);
        e.mem.set_u32(child + 0xc, 0);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0076_b6a0,
        unplaced_a_011::hacking_chain_push_and_assign(Ptr, Ptr)
    ))
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .family_with_doubles(&interface::INTERFACE)
    .family(&crt::CRT)
    .family(&extra_data::EXTRA_DATA)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        let do_push = mode == 2;
        e.register_double(MEMORY_MANAGER_ALLOCATE, |e, a| {
            alloc_filled(e, a[1]).into_ret()
        });
        e.register_double(HACKING_CHECK, move |_, _| do_push.into_ret());
        let this = alloc_filled(e, 0x10);
        let other = alloc_filled(e, 0x10);
        e.mem.set_u32(this, 0x3333);
        e.mem.set_u32(this + 0xc, 0x7777);
        e.mem.set_u32(other, if mode == 0 { 0 } else { 0x5555 });
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn hud_list_and_menu_constructors() {
    Diff::new(entry!(
        0x0076_baa0,
        unplaced_a_011::hud_list_insert_alt_and_sort(u32)
    ))
    .family(&dispatch::DISPATCH)
    .family(&forms::FORMS)
    .family(&scene::SCENE)
    .family(&crt::CRT)
    .family_with_doubles(&engine_typed::draw_f::DRAW_F)
    .family(&interface::INTERFACE)
    .inputs(&[Input::Of(&[0x1234, 0x5678]), Input::Flag])
    .setup(|e, c| {
        let list = 0x011d_970c;
        e.map(0x011d_9000, 0x1000);
        let item = alloc_filled(e, 0x218);
        e.mem.set_u32(item + 0x214, c.word(0));
        if c.word(1) != 0 {
            let old = alloc_filled(e, 0x218);
            e.mem.set_u32(old + 0x214, 0x3000);
            e.mem.set_u32(list, old);
        }
        e.register(OPERATOR_DELETE, |_, _| Ret::default());
        e.register_double(MEMORY_MANAGER_ALLOCATE, |e, a| {
            alloc_filled(e, a[1]).into_ret()
        });
        e.register(0x005a_e380, |e, a| {
            let n = 1u32 + u32::from(e.mem.u32(a[0] + 4) != 0);
            n.into_ret()
        });
        vec![item]
    })
    .goes_by_address(&[0x005a_e380])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0076_bad0,
        unplaced_a_011::hud_list_insert_and_sort(u32)
    ))
    .family(&dispatch::DISPATCH)
    .family_with_doubles(&ai::AI)
    .family(&scene::SCENE)
    .family(&crt::CRT)
    .family_with_doubles(&engine_typed::draw_f::DRAW_F)
    .family(&interface::INTERFACE)
    .inputs(&[Input::Of(&[0x4321, 0x9876]), Input::Flag])
    .setup(|e, c| {
        let list = 0x011d_970c;
        e.map(0x011d_9000, 0x1000);
        let item = alloc_filled(e, 0x218);
        e.mem.set_u32(item + 0x214, c.word(0));
        if c.word(1) != 0 {
            let old = alloc_filled(e, 0x218);
            e.mem.set_u32(old + 0x214, 0x3000);
            e.mem.set_u32(list, old);
        }
        e.register(OPERATOR_DELETE, |_, _| Ret::default());
        e.register_double(MEMORY_MANAGER_ALLOCATE, |e, a| {
            alloc_filled(e, a[1]).into_ret()
        });
        e.register(0x005a_e380, |e, a| {
            let n = 1u32 + u32::from(e.mem.u32(a[0] + 4) != 0);
            n.into_ret()
        });
        vec![item]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0076_bb00,
        unplaced_a_011::hud_list_compare(Ptr, Ptr) -> i32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let (a_val, b_val) = match c.word(0) {
            0 => (5i32, -3i32),
            1 => (-3, 5),
            2 => (7, 7),
            _ => (i32::MIN, i32::MAX),
        };
        let a = alloc_filled(e, 0x220);
        let b = alloc_filled(e, 0x220);
        e.mem.set_i32(a + 0x214, a_val);
        e.mem.set_i32(b + 0x214, b_val);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0076_bda0,
        unplaced_a_011::hud_member_construct(Ptr) -> Ptr
    ))
    .family(&dispatch::DISPATCH)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .family(&bs_core::BS_CORE)
    .inputs(&[Input::Of(&[0x101, 0x202])])
    .setup(|e, c| {
        let tick = c.word(0);
        e.register_double(TICKS, move |_, _| tick.into_ret());
        vec![alloc_filled(e, 0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0076_bb40,
        unplaced_a_011::hud_main_menu_construct(Ptr) -> Ptr
    ))
    .control_words(ROUNDING_BY_THREAD)
    .family(&dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .family(&crt::CRT)
    .family_with_doubles(&ai::AI)
    .family(&pathing::PATHING)
    .family(&interface::INTERFACE)
    .family(&extra_data::EXTRA_DATA)
    .family(&scene::SCENE)
    .family(&cell_refs::CELL_REFS)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .family(&bs_core::BS_CORE)
    .inputs(&[Input::Of(&[0, 1, 0x100])])
    .setup(|e, c| {
        e.map(0x011d_9000, 0x1000);
        e.map(0x011d_8000, 0x1000);
        e.mem.set_u32(0x011d_8a3c, c.word(0));
        e.register_double(TICKS, |_, _| 0x4242u32.into_ret());
        e.map(0x011f_6000, 0x1000);
        e.mem.set_u32(0x011f_6394 + 0x14, 1007);
        vec![alloc_filled(e, 0x280)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x007c_b330,
        unplaced_a_011::start_menu_construct(Ptr) -> Ptr
    ))
    .control_words(ROUNDING_BY_THREAD)
    .family(&dispatch::DISPATCH)
    .family(&crt::CRT)
    .family_with_doubles(&audio::AUDIO)
    .family(&interface::INTERFACE)
    .family_with_doubles(&ai::AI)
    .family_with_doubles(&animation::ANIMATION)
    .family_with_doubles(&game_update::GAME_UPDATE)
    .family(&forms::FORMS)
    .family_with_doubles(&engine_typed::draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0x0abc, 0x1234])])
    .setup(|e, c| {
        for lock in [
            super::tile_graph::ENTER_CRITICAL_SECTION,
            super::tile_graph::LEAVE_CRITICAL_SECTION,
        ] {
            e.register(lock, |_, _| Ret::default());
        }
        // Every option list prepends itself to the shared list box collection.
        e.map(0x011d_8000, 0x1000);
        e.map(0x011d_a000, 0x1000);
        e.register_double(MEMORY_MANAGER_ALLOCATE, |e, a| {
            alloc_filled(e, a[1]).into_ret()
        });
        e.map(0x011f_3000, 0x1000);
        e.map(0x0107_0000, 0x1000);
        e.mem.write(0x0107_0244, b"_enabled\0");
        e.mem.set_u32(0x011d_aab4, 0x7777);
        // Set up `TEXT_TABLE` so `add_user_trait` (`00a00940`) runs natively and finds `trait_id`.
        let trait_id = c.word(0);
        let map_vt = e.mem.alloc(0x10);
        let hash_fn = 0x00fe_1100u32;
        let eq_fn = 0x00fe_1104u32;
        e.mem.set_u32(map_vt + 4, hash_fn);
        e.mem.set_u32(map_vt + 8, eq_fn);
        e.register(hash_fn, |_, _| 0u32.into_ret());
        e.register(eq_fn, |_, _| 1u32.into_ret());
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, 0x0107_0244);
        e.mem.set_u32(node + 8, trait_id);
        let buckets = e.mem.alloc(4);
        e.mem.set_u32(buckets, node);
        e.mem.set_u32(TEXT_TABLE, map_vt);
        e.mem.set_u32(TEXT_TABLE + 4, 1);
        e.mem.set_u32(TEXT_TABLE + 8, buckets);
        for addr in [POINTER_INIT, BS_AUDIO_QUEUE] {
            e.register_double(addr, |_, a| a[0].into_ret());
        }
        e.map(0x011f_6000, 0x1000);
        e.mem.set_u32(0x011f_6d98, 0x0a0d);
        vec![alloc_filled(e, 0x1d8)]
    })
    .goes_by_address(&[0x0047_0440])
    .run()
    .assert_same();
}

#[test]
fn small_misc_unplaced_a_011_functions() {
    Diff::new(entry!(
        0x007a_cb30,
        unplaced_a_011::rendered_race_sex_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&dispatch::DISPATCH)
    .family_with_doubles(&interface::INTERFACE)
    .goes_by_address(&[OPERATOR_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register_double(RACE_SEX_DTOR, |_, _| Ret::default());
        e.register_double(OPERATOR_DELETE, |_, _| Ret::default());
        vec![alloc_filled(e, 0x10), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x007b_52a0, unplaced_a_011::bs_string_to_upper(Ptr)))
        .family(&dispatch::DISPATCH)
        .family_with_doubles(&interface::INTERFACE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register_double(UPPERCASE_BUFFER, |_, _| Ret::default());
            let this = alloc_filled(e, 8);
            match c.word(0) {
                0 => {
                    e.mem.set_u32(this, 0);
                    e.mem.set_u16(this + 4, 17);
                }
                1 => {
                    e.mem.set_u32(this, 0x4000);
                    e.mem.set_u16(this + 4, 17);
                }
                _ => {
                    e.mem.set_u32(this, 0x4000);
                    e.mem.set_u16(this + 4, 0xffff);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x007b_5300,
        unplaced_a_011::list_node_item(Ptr, Ptr) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 0x8000, 0xdead_beef])])
    .setup(|e, c| {
        if c.word(0) == 0 {
            vec![0x1234, 0]
        } else {
            let node = alloc_filled(e, 0xc);
            e.mem.set_u32(node + 4, c.word(0));
            vec![0x1234, node]
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x007b_5370,
        unplaced_a_011::list_tail_item_ptr(Ptr) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0x6000, 0x7010])])
    .setup(|e, c| {
        let list = alloc_filled(e, 0xc);
        e.mem.set_u32(list + 4, c.word(0));
        vec![list]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x007b_5390,
        unplaced_a_011::list_pop_head(Ptr) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .family_with_doubles(&forms::FORMS)
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, c| {
        e.register_double(FREE_LIST_NODE, |_, _| Ret::default());
        let list = alloc_filled(e, 0xc);
        let first = alloc_filled(e, 0xc);
        e.mem.set_u32(first + 4, 0);
        e.mem.set_u32(first + 8, 0x1111_2222);
        if c.word(0) == 1 {
            e.mem.set_u32(first, 0);
            e.mem.set_u32(list, first);
            e.mem.set_u32(list + 4, first);
            e.mem.set_u32(list + 8, 1);
        } else {
            let second = alloc_filled(e, 0xc);
            e.mem.set_u32(first, second);
            e.mem.set_u32(second, 0);
            e.mem.set_u32(second + 4, first);
            e.mem.set_u32(second + 8, 0x3333_4444);
            e.mem.set_u32(list, first);
            e.mem.set_u32(list + 4, second);
            e.mem.set_u32(list + 8, 2);
        }
        vec![list]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x007d_6e60,
        unplaced_a_011::initial_load_flag() -> u8
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0x00, 0x5a, 0xff])])
    .setup(|e, c| {
        e.map(INITIAL_LOAD_FLAG, 4);
        e.set_global::<u8>(INITIAL_LOAD_FLAG, c.word(0) as u8);
        e.set_global::<u8>(INITIAL_LOAD_FLAG + 1, 0x6b);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x007d_6e90,
        unplaced_a_011::vcall_slot_14_zero_zero(Ptr) -> u32
    ))
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 0x4444_5555])])
    .setup(|e, c| {
        let ret_val = c.word(0);
        let vt = e.mem.alloc(0x20);
        e.mem.set_u32(vt + 0x14, 0x0620_0014);
        e.register_double(0x0620_0014, move |_, _| ret_val.into_ret());
        let this = alloc_filled(e, 8);
        e.mem.set_u32(this, vt);
        vec![this]
    })
    .run()
    .assert_same();
}
