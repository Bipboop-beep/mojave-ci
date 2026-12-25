//! Tests for `mod_fit_worn`.

use super::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// `ItemModMenu::pMe`.
const ITEM_MOD_MENU: u32 = 0x011d_9f54;
/// What the menu's rebuild (`InitItemModMenu` with its `Update`) calls, answered 0: the
/// item's health, tile traits, the form's type, settings' strings, the armour rating and its
/// rounding, the icon, the mod slots, the mod group list, the string comparison, the sort,
/// the gamepad test, the interface calls and the tutorial.
const REBUILD_STUBS: [u32; 22] = [
    0x004b_cdb0,
    0x00a0_12d0,
    0x0070_0320,
    0x0040_1170,
    0x0040_3df0,
    0x00a0_1350,
    0x004b_e060,
    0x00ec_62c0,
    0x0064_6360,
    0x0047_6b20,
    0x004b_e200,
    0x004b_d820,
    0x0096_a2d0,
    0x004d_4ca0,
    0x0040_8b20,
    0x0046_ffb0,
    0x00a0_3da0,
    0x0073_14c0,
    0x004b_71d0,
    0x0070_46f0,
    0x004b_7210,
    0x0071_8630,
];
/// The menu's and its list's virtual calls in the rebuild (test vtables): the menu's `+0x10`,
/// the list's `+0x1c` and `+0x20`.
const MENU_SLOT_10: u32 = 0x00c4_0010;
const LIST_SLOT_1C: u32 = 0x00c3_001c;
const LIST_SLOT_20: u32 = 0x00c3_0020;
/// `100.0`, the full health the rebuild divides by.
const FULL_HEALTH: u32 = 0x0101_7a40;
type Log = Vec<(u32, Vec<u32>)>;
/// What `ItemModItem` calls on the way to fitting a mod to a single weapon (the translation's
/// own test, `fitting_a_mod_to_a_single_weapon`).
const ITEM_OBJECT: u32 = 0x0044_ddc0;
const WORD_AT_ZERO: u32 = 0x0055_9450;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
const OPERATOR_NEW: u32 = 0x0040_1000;
const EXTRA_CONSTRUCTOR: u32 = 0x0041_0360;
const EXTRA_GET_COUNT: u32 = 0x0041_8770;
const EXTRA_GET_MOD_FLAGS: u32 = 0x0042_e560;
const WEAPON_MOD: u32 = 0x004b_d570;
const WEAPON_MOD_EFFECT: u32 = 0x004b_d880;
const ITEM_MOD_STUBS: [u32; 9] = [
    0x0041_2380, // DuplicateExtraListForContainer
    0x0041_9ad0, // SetCount
    0x0063_f7b0, // the simple list's head removal
    0x0042_e380, // SetWeaponModSlot
    0x005a_e3d0, // the simple list's add
    0x0090_5330, // the simple list's removal
    0x0041_9f80, // the extra list's clear
    0x00c5_0000, // the new extra list's deleting destructor (test vtable)
    0x004d_5c60, // MiscStatManager::Increment
];
/// The player's removal and equipment update, and the list's highlighted item (test vtables).
const PLAYER_REMOVE: u32 = 0x00c2_0000;
const PLAYER_UPDATE_EQUIPMENT: u32 = 0x00c2_1000;
const LIST_HIGHLIGHTED: u32 = 0x00c3_0000;
/// `Actor::QueueUnEquipObject` and `Actor::QueueEquipObject`.
const QUEUE_UNEQUIP: u32 = 0x0088_c790;
const QUEUE_EQUIP: u32 = 0x0088_c650;

fn stub(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register(address, |_, _| Ret::default());
    }
}

fn answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

fn calls_to(e: &Engine, callee: u32) -> usize {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == callee)
        .count()
}

/// Clicks an enabled mod entry (`0x8000`) of the menu modifying a single weapon (`0x7000`).
/// The removal deletes the mod's extra list; `GetWorn` reads it, and after the removal answers
/// "yes" (a released block taken again), or always `always` when given. Answers, for each worn
/// question, whether it read the released block, the calls of the equipment update and the
/// inventory rebuild, and every call the click made, in order.
fn click(fixes: bool, always: Option<bool>) -> (Vec<bool>, usize, usize, Log) {
    let mut e = Engine::new();
    if fixes {
        install(&mut e);
    }
    for page in [
        0,
        ITEM_MOD_MENU,
        PLAYER,
        ENABLED_ALPHA,
        FULL_HEALTH,
        // The words the native fitting and rebuild read in place: the item being
        // modified, the mod's and the weapon's entries, the inventory lists, the audio
        // object, the interface manager and the settings strings.
        0x0000_7000,
        0x0000_8000,
        0x0000_8100,
        0x0000_9000,
        0x0000_9100,
        0x0000_9200,
        0x011d_8000,
        0x011d_2000,
        0x011c_3000,
        0x011f_6000,
    ] {
        e.map(page & !0xfff, 0x1000);
    }
    // The mod's entry names the weapon mod object the slot search matches.
    e.mem.set_u32(0x8008, 0x8100);
    e.mem.set_f64(FULL_HEALTH, 100.0);
    let this = e.mem.alloc(0x90);
    let menu_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this, menu_vtable);
    e.mem.set_u32(menu_vtable + 0x10, MENU_SLOT_10);
    e.set_global(ITEM_MOD_MENU, this);
    let list_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this + MOD_LIST, list_vtable);
    e.mem.set_u32(list_vtable + 4, LIST_HIGHLIGHTED);
    e.mem.set_u32(list_vtable + 0x1c, LIST_SLOT_1C);
    e.mem.set_u32(list_vtable + 0x20, LIST_SLOT_20);
    stub(&mut e, &REBUILD_STUBS);
    stub(&mut e, &[MENU_SLOT_10, LIST_SLOT_1C, LIST_SLOT_20]);
    let player = e.mem.alloc(0x10);
    let player_vtable = e.mem.alloc(0x400);
    e.mem.set_u32(player, player_vtable);
    e.mem
        .set_u32(player_vtable + REMOVE_ITEM_SLOT, PLAYER_REMOVE);
    e.mem.set_u32(
        player_vtable + UPDATE_EQUIPMENT_SLOT,
        PLAYER_UPDATE_EQUIPMENT,
    );
    e.set_global(PLAYER, player);
    e.set_global(MOD_ITEM, 0x7000u32);
    stub(&mut e, &[QUEUE_UNEQUIP, QUEUE_EQUIP]);
    // An enabled entry, the mod's.
    let slot = e.mem.alloc(4);
    answer(&mut e, WORD_AT_FOUR_007B5370, slot);
    e.register_double(GET_FLOAT_TRAIT, |_, _| Ret {
        st0: 255.0,
        ..Ret::default()
    });
    answer(&mut e, LIST_SELECTED_ITEM, 0x8000);
    // ItemModItem fits it (the translation's test of a single weapon).
    e.register(ITEM_OBJECT, |_, a| (a[0] + 0x100).into_ret());
    answer(&mut e, GET_INVENTORY_CHANGES, 0x9000);
    answer(&mut e, GET_OBJECT_IN_LIST, 0x9100);
    answer(&mut e, WORD_AT_ZERO, 0);
    answer(&mut e, OPERATOR_NEW, 0x9200);
    answer(&mut e, EXTRA_GET_COUNT, 1);
    answer(&mut e, EXTRA_GET_MOD_FLAGS, 1);
    e.register(WEAPON_MOD, |_, a| {
        (if a[1] == 2 { 0x8100u32 } else { 0 }).into_ret()
    });
    answer(&mut e, WEAPON_MOD_EFFECT, 0);
    let new_extra = e.mem.alloc(8);
    let new_extra_vtable = e.mem.alloc(8);
    e.mem.set_u32(new_extra, new_extra_vtable);
    e.mem.set_u32(new_extra_vtable, 0x00c5_0000);
    answer(&mut e, EXTRA_CONSTRUCTOR, new_extra);
    stub(&mut e, &ITEM_MOD_STUBS);
    // The removal releases the mod's list; the worn question reads it.
    let released = Rc::new(Cell::new(false));
    let reads = Rc::new(RefCell::new(Vec::new()));
    let r = released.clone();
    e.register_double(PLAYER_REMOVE, move |_, _| {
        r.set(true);
        Ret::default()
    });
    let (r, log) = (released.clone(), reads.clone());
    e.register_double(ITEM_GET_WORN, move |_, a| {
        assert_eq!(a[..2], [0x8000, 0]);
        log.borrow_mut().push(r.get());
        Ret {
            eax: u32::from(always.unwrap_or(r.get())),
            ..Ret::default()
        }
    });
    stub(
        &mut e,
        &[
            AUDIO_INSTANCE,
            AUDIO_GET_SOUND,
            SOUND_PLAY,
            SOUND_HANDLE_DESTRUCTOR,
            LIST_HIGHLIGHTED,
            LIST_REMOVE_ITEM,
            PLAYER_UPDATE_EQUIPMENT,
            UPDATE_INVENTORY_MENU,
        ],
    );
    e.call_log = Some(vec![]);
    e.call(DO_CLICK, &args![this, LIST_ID, 0u32]);
    assert_eq!(calls_to(&e, PLAYER_REMOVE), 1, "the mod is removed");
    assert_eq!(
        calls_to(&e, LIST_REMOVE_ITEM),
        1,
        "its entry leaves the list"
    );
    let reads = reads.borrow().clone();
    (
        reads,
        calls_to(&e, PLAYER_UPDATE_EQUIPMENT),
        calls_to(&e, UPDATE_INVENTORY_MENU),
        e.call_log.take().unwrap(),
    )
}

fn fit(fixes: bool) -> (Vec<bool>, usize, usize) {
    let (reads, updates, rebuilds, _) = click(fixes, None);
    (reads, updates, rebuilds)
}

/// The fixes preset asks before the removal: no released block is read, and the answer, the
/// original's usual "no", rebuilds nothing.
#[test]
fn fixes_ask_before_the_removal_and_rebuild_nothing() {
    assert_eq!(fit(true), (vec![false], 0, 0));
}

/// Vanilla is the translation: asked after the removal, through the released block, whose
/// "yes" updates the equipment and rebuilds the inventory list (the crash's first half).
#[test]
fn vanilla_asks_after_the_removal() {
    assert_eq!(fit(false), (vec![true], 1, 1));
}

/// The fix's copy of the click makes the translation's calls, addresses and arguments in
/// order (the lookups, the fitting, the removal, the sound, the list removal, the menu's
/// rebuild and, on a "yes", the equipment update and the inventory rebuild); only the worn
/// question moves, to just before the removal.
#[test]
fn fixes_make_the_translations_calls_with_only_the_question_moved() {
    let at = |log: &Log, callee: u32| log.iter().position(|(a, _)| *a == callee).unwrap();
    for worn in [false, true] {
        let (_, _, _, fixed) = click(true, Some(worn));
        let (_, _, _, vanilla) = click(false, Some(worn));
        assert_eq!(at(&fixed, ITEM_GET_WORN) + 1, at(&fixed, PLAYER_REMOVE));
        assert!(at(&vanilla, ITEM_GET_WORN) > at(&vanilla, LIST_REMOVE_ITEM));
        let without_question = |log: &Log| {
            let mut log = log.clone();
            log.remove(at(&log, ITEM_GET_WORN));
            log
        };
        assert_eq!(without_question(&fixed), without_question(&vanilla));
        // The whole click is in the sequence.
        for callee in [
            WORD_AT_FOUR_007B5370,
            GET_FLOAT_TRAIT,
            LIST_SELECTED_ITEM,
            GET_INVENTORY_CHANGES,
            PLAYER_REMOVE,
            SOUND_PLAY,
            LIST_REMOVE_ITEM,
            0x0073_14c0,
            0x0071_8630,
        ] {
            at(&vanilla, callee);
        }
        assert_eq!(
            vanilla.iter().any(|(a, _)| *a == UPDATE_INVENTORY_MENU),
            worn
        );
    }
}

/// The other clicks are the translation's: the close button without a weapon to re-equip
/// returns to the inventory.
#[test]
fn other_clicks_run_the_translation() {
    const PLAY_MENU_SOUND: u32 = 0x0071_7280;
    const SET_INVENTORY_MENU_VISIBLE: u32 = 0x0070_48f0;
    let mut e = Engine::new();
    install(&mut e);
    e.map(ITEM_MOD_MENU & !0xfff, 0x1000);
    let this = e.mem.alloc(0x90);
    stub(&mut e, &[PLAY_MENU_SOUND, SET_INVENTORY_MENU_VISIBLE]);
    e.call_log = Some(vec![]);
    e.call(DO_CLICK, &args![this, 0xci32, 0u32]);
    assert_eq!(calls_to(&e, SET_INVENTORY_MENU_VISIBLE), 1);
    assert_eq!(calls_to(&e, ITEM_GET_WORN), 0);
}
