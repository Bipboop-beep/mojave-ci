//! Differential tests for distant-terrain functions converted in batch `unplaced-a-012`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::distant_terrain::{unplaced_a_012, DISTANT_TERRAIN};
use engine_typed::{cell_refs, crt, dispatch, extra_data, forms, scene};

const TREE_BLOCK_COUNT: u32 = 0x011d_8598;
const TASK_MANAGER: u32 = 0x0120_2d98;
const TASK_VTABLE: u32 = 0x0340_0000;
const TASK_SLOT_20: u32 = 0x0340_1000;
const TASK_OBJ_ADDR: u32 = 0x0341_0000;

const BASE_CTOR: u32 = 0x0052_8cb0;
const BASE_DTOR: u32 = 0x0044_cbf0;
const MEMBER_04_CTOR: u32 = 0x006f_9870;
const MEMBER_14_CTOR: u32 = 0x006f_9680;
const MEMBER_24_CTOR: u32 = 0x006f_96b0;
const MEMBER_34_CTOR: u32 = 0x0043_8660;
const MEMBER_34_DTOR: u32 = 0x0043_8690;
const MEMBER_24_DTOR: u32 = 0x006f_9b80;
const MEMBER_14_DTOR: u32 = 0x006f_9940;
const MEMBER_04_DTOR: u32 = 0x006f_98a0;
const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
const ALLOCATE: u32 = 0x0040_1000;
const TASK_CTOR: u32 = 0x006f_9360;
const SET_TASK: u32 = 0x006f_74f0;
const CLEAR_GROUPS: u32 = 0x006f_86e0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;

const HELD_AT_2C: u32 = 0x0056_c7f0;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const TARGET_VTABLE: u32 = 0x0342_0000;
const TARGET_SLOT_F0: u32 = 0x0342_1000;

const TARGET_LEVEL: u32 = 0x0059_bb30;
const HAND_OVER_PAYLOAD: u32 = 0x006f_6270;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn tree_block_ctor_handles_allocated_and_null_task() {
    Diff::new(entry!(
        0x006f_7540,
        unplaced_a_012::tree_block_ctor(Ptr, u32, u32, i16, i16) -> Ptr
    ))
    .family_with_doubles(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .family_with_doubles(&forms::FORMS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&scene::SCENE)
    .family_with_doubles(&crt::CRT)
    .family_with_doubles(&cell_refs::CELL_REFS)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let alloc_fails = case.word(0) == 1;
        for addr in [
            BASE_CTOR,
            MEMBER_04_CTOR,
            MEMBER_14_CTOR,
            MEMBER_24_CTOR,
            MEMBER_34_CTOR,
            SCOPE_ENTER,
            SCOPE_LEAVE,
            TASK_SLOT_20,
        ] {
            e.register(addr, nothing);
        }
        e.map(0x011d_8000, 0x1000);
        e.mem.set_u32(TREE_BLOCK_COUNT, 7);
        e.map(TASK_OBJ_ADDR, 0x1000);
        e.mem.set_u32(TASK_OBJ_ADDR, TASK_VTABLE);
        let mut slots = vec![0u32; 9];
        slots[8] = TASK_SLOT_20;
        e.put_vtable(TASK_VTABLE, &slots);
        e.register_double(ALLOCATE, move |_, _| {
            if alloc_fails {
                ret(0)
            } else {
                ret(TASK_OBJ_ADDR)
            }
        });
        e.register(TASK_CTOR, |_, a| ret(a[0]));
        e.register_double(SET_TASK, move |e, a| {
            // Even when allocation fails, put a valid vtable object at `this` so slot +0x20 runs cleanly.
            e.mem
                .set_u32(a[0], if a[1] != 0 { a[1] } else { TASK_OBJ_ADDR });
            Ret::default()
        });
        let target_holder = e.mem.alloc(4);
        e.mem.set_u32(target_holder, 0x0abc_def0);
        let first = e.mem.alloc(4);
        e.mem.set_u32(first, target_holder);
        let this = e.mem.alloc(0x50);
        e.mem.write(this, &[0x6b; 0x50]);
        vec![this, first, 0x77, 0xffff_fffe, 0x0003]
    })
    .run()
    .assert_same();
}

#[test]
fn tree_block_dtor_covers_with_and_without_held_task() {
    Diff::new(entry!(0x006f_76b0, unplaced_a_012::tree_block_dtor(Ptr)))
        .family_with_doubles(&DISTANT_TERRAIN)
        .family(&leaf::LEAVES)
        .family_with_doubles(&cell_refs::CELL_REFS)
        .family_with_doubles(&extra_data::EXTRA_DATA)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            for addr in [
                CLEAR_GROUPS,
                ARRAY_CLEAR,
                SET_TASK,
                MEMBER_34_DTOR,
                MEMBER_24_DTOR,
                MEMBER_14_DTOR,
                MEMBER_04_DTOR,
                BASE_DTOR,
            ] {
                e.register(addr, nothing);
            }
            e.map(0x011d_8000, 0x1000);
            e.mem.set_u32(TREE_BLOCK_COUNT, 5);
            e.map(0x0120_2000, 0x1000);
            e.mem.set_u32(TASK_MANAGER, 0x0444_0000);
            let this = e.mem.alloc(0x50);
            e.mem.write(this, &[0x6b; 0x50]);
            let task = e.mem.alloc(16);
            e.mem.set_u32(task + 12, 6);
            e.mem.set_u8(0x0120_2df0, 1);
            e.mem
                .set_u32(this, if case.word(0) == 1 { task } else { 0 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tree_block_release_array_clears_member_at_34() {
    Diff::new(entry!(
        0x006f_7780,
        unplaced_a_012::tree_block_release_array(Ptr)
    ))
    .family(&DISTANT_TERRAIN)
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(ARRAY_CLEAR, nothing);
        let this = e.mem.alloc(0x50);
        e.mem.write(this, &[0x6b; 0x50]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn chunk_blend_reset_covers_null_and_present_target() {
    Diff::new(entry!(0x006f_f380, unplaced_a_012::chunk_blend_reset(Ptr)))
        .family(&DISTANT_TERRAIN)
        .family_with_doubles(&scene::SCENE)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let mut slots = vec![0u32; 0x3d];
            slots[0x3c] = TARGET_SLOT_F0;
            e.put_vtable(TARGET_VTABLE, &slots);
            e.register(TARGET_SLOT_F0, nothing);
            let target = e.mem.alloc(0x100);
            e.mem.write(target, &[0x6b; 0x100]);
            e.mem.set_f32(target + 0xf0, -0.375);
            e.mem.set_f32(target + 0xf4, 0.125);
            e.mem.set_f32(target + 0xf8, 0.8125);
            e.mem.set_u32(target, TARGET_VTABLE);
            let has_target = case.word(0) == 1;
            e.register_double(HELD_AT_2C, move |_, _| {
                ret(if has_target { target } else { 0 })
            });
            let this = e.mem.alloc(0x60);
            e.mem.write(this, &[0x6b; 0x60]);
            e.mem.set_u32(this + 0x10, 0x0555_1000);
            e.mem.set_u8(this + 0x54, 1);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn tree_node_visit_level_dispatches_payload_recurses_and_stops() {
    let payload_calls = Arc::new(AtomicUsize::new(0));
    let payload_calls_setup = payload_calls.clone();
    Diff::new(entry!(
        0x006f_f4c0,
        unplaced_a_012::tree_node_visit_level(Ptr)
    ))
    .family_with_doubles(&DISTANT_TERRAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, case| {
        let mode = case.word(0);
        let manager = e.mem.alloc(0x28);
        let world = e.mem.alloc(8);
        e.mem.set_u32(manager, world);
        e.mem.set_u32(manager + 0x24, 3);
        e.register(TARGET_LEVEL, |e, a| ret(e.mem.u32(a[0] + 0x24)));
        let pc = payload_calls_setup.clone();
        e.register_double(HAND_OVER_PAYLOAD, move |_, _| {
            pc.fetch_add(1, Ordering::Relaxed);
            Ret::default()
        });

        let root = e.mem.alloc(0x30);
        e.mem.write(root, &[0x6b; 0x30]);
        e.mem.set_u32(root, manager);
        e.mem.set_u16(root + 8, 17);
        e.mem.set_u16(root + 0xa, 29);
        e.mem.set_u32(root + 0x20, 0);
        e.mem.set_u32(root + 0x24, 0);
        e.mem.set_u32(root + 0x28, 0);
        e.mem.set_u32(root + 0x2c, 0);

        match mode {
            0 => {
                // Exact level match with payload.
                let payload = e.mem.alloc(8);
                e.mem.set_u32(root + 4, 3);
                e.mem.set_u32(root + 0x14, payload);
            }
            1 => {
                // Exact level match but null payload -> falls to else, level == target -> stops.
                e.mem.set_u32(root + 4, 3);
                e.mem.set_u32(root + 0x14, 0);
            }
            2 => {
                // Above target level: recurses into two populated children (one matching, one below).
                let child_hit = e.mem.alloc(0x30);
                let child_stop = e.mem.alloc(0x30);
                let payload = e.mem.alloc(8);
                e.mem.write(child_hit, &[0x6b; 0x30]);
                e.mem.write(child_stop, &[0x6b; 0x30]);
                e.mem.set_u32(child_hit, manager);
                e.mem.set_u32(child_hit + 4, 3);
                e.mem.set_u16(child_hit + 8, 0x8005);
                e.mem.set_u16(child_hit + 0xa, 11);
                e.mem.set_u32(child_hit + 0x14, payload);
                e.mem.set_u32(child_stop, manager);
                e.mem.set_u32(child_stop + 4, 1);
                e.mem.set_u32(child_stop + 0x14, 0);
                e.mem.set_u32(root + 4, 0x8000_0005);
                e.mem.set_u32(root + 0x14, 0);
                e.mem.set_u32(root + 0x20, child_hit);
                e.mem.set_u32(root + 0x28, child_stop);
            }
            _ => {
                // Below target level -> stops immediately.
                e.mem.set_u32(root + 4, 1);
                e.mem.set_u32(root + 0x14, 0);
            }
        }
        vec![root]
    })
    .run()
    .assert_same();
    // Both direct match (mode 0) and recursive child match (mode 2) invoked payload handover.
    assert!(payload_calls.load(Ordering::Relaxed) >= 4);
}
