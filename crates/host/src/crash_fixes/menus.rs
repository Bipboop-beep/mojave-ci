//! The crash and leak fixes of the menus: item lists, the repair menu and the HUD ([`super`]).
//!
//! Written clean-room from behaviour specs; every address and offset below was checked in
//! FalloutNV.exe 1.4.0.525.

use super::Part;
use engine::engine_typed::interface::item_list_box;
use engine::prelude::*;
use engine::units::fallout_interface::hudmainmenu::{
    fn_0077f420, fn_0077f490, hud_main_menu_create_checked, hud_main_menu_set_target_type,
    hud_main_menu_set_worldspace_text,
};

/// `HUDMainMenu::Create` (Xbox PDB). Its normal tile check is after layout, too late
/// to prevent `Tile::SetInt` from reading a missing tile's trait array at +0x14.
pub const HUD_CREATE: u32 = 0x0076_bfe0;
pub const HUD_SET_WORLDSPACE_TEXT: u32 = 0x0077_2c30;
pub const HUD_SET_TARGET_TYPE: u32 = 0x0077_2d10;
pub const HUD_PLAYER_HIT: u32 = 0x0077_f420;
pub const HUD_TARGET_HIT: u32 = 0x0077_f490;
const HUD_MENU: u32 = 0x011d_96c0;
pub const MISSING_HUD_TILE: Part = Part {
    name: "missing HUD tile",
    env: "NV_CRASH_FIX_MISSING_HUD_TILE",
    addresses: &[HUD_CREATE, HUD_SET_WORLDSPACE_TEXT, HUD_SET_TARGET_TYPE, HUD_PLAYER_HIT, HUD_TARGET_HIT],
    summary: "if a required HUD tile is missing, log its name and close the incomplete HUD; skip target, location and hit indicator updates while the HUD is absent",
    install: install_missing_hud_tile,
};

fn install_missing_hud_tile(e: &mut Engine) {
    e.register(HUD_CREATE, |e, _| {
        hud_main_menu_create_checked(e).addr().into_ret()
    });
    e.register(HUD_SET_TARGET_TYPE, hud_set_target_type);
    e.register(HUD_SET_WORLDSPACE_TEXT, |e, a| {
        // PositionPlayer can supply a name even without a HUD. The game's no-name
        // path initializes the hold trait but skips the HUD +0x68 read (00772c9c).
        let name = if e.mem.u32(HUD_MENU) == 0 { 0 } else { a[0] };
        hud_main_menu_set_worldspace_text(e, Ptr::new(name));
        Ret::default()
    });
    // Hit notifications write their timers at HUD +0x24c and +0x250 before
    // testing visibility (0077f433 and 0077f4a3). Neither has work without a HUD.
    e.register(HUD_PLAYER_HIT, |e, a| {
        if e.mem.u32(HUD_MENU) != 0 {
            fn_0077f420(e, a[0] as u8);
        }
        Ret::default()
    });
    e.register(HUD_TARGET_HIT, |e, a| {
        if e.mem.u32(HUD_MENU) != 0 {
            fn_0077f490(e, a[0] as u8);
        }
        Ret::default()
    });
}

/// Player updates continue after Create closes an incomplete HUD. The game's null-HUD
/// branch (00772d30) still reads the enemy tile at HUD +0x120 (00772fac). Skip only
/// the tile work, keeping the blocked target's flag writes at 0077302b and 0077303a.
fn hud_set_target_type(e: &mut Engine, a: &[u32]) -> Ret {
    let enabled = a[1] as u8 != 0;
    if e.mem.u32(HUD_MENU) == 0 {
        e.mem.set_u8(0x011d_96ba, 0);
        e.mem.set_u8(0x011d_96b9, u8::from(enabled));
    } else {
        hud_main_menu_set_target_type(e, Ptr::new(a[0]), enabled);
    }
    Ret::default()
}

/// The repair menu's item freed with the list behind it.
pub const REPAIR_TARGET: Part = Part {
    name: "repair target kept while the repair menu is open",
    env: "NV_CRASH_FIX_REPAIR_TARGET",
    addresses: &[],
    summary: "an item list rebuilt behind the open repair menu no longer frees the item being repaired, so the menu keeps the right item and values and the repair no longer stops the game",
    install: install_repair_target,
};

fn install_repair_target(e: &mut Engine) {
    e.set_repair_target_guard(true);
}

/// An item list with an item whose form has no name.
pub const NAMELESS_ITEM: Part = Part {
    name: "item list with a nameless item",
    env: "NV_CRASH_FIX_NAMELESS_ITEM",
    addresses: &[],
    summary: "a container, barter or Pip-Boy list with an item whose form has no name lists it blank instead of stopping the game",
    install: install_nameless_item,
};

/// The list's fill from a container (`00719ef0`) is the interface family's native code: the fix
/// acts there, behind the run's switch, and nothing is registered at the fill
/// ([`item_list_box::set_nameless_item_guard`]). The fill casts each item's form to `TESFullName`
/// and reads its name through the cast twice (`00408da0` at `0x71a019` and `0x71a02d`) with no
/// test of it; with the switch, a missing name component reads as the empty string in both places
/// and the item is listed, blank. The part needs the interface family on (as in play): with the
/// family turned off (`NV_TYPED`, an engineering switch) the fill is the translation, which has no
/// guard, and the part does nothing.
fn install_nameless_item(e: &mut Engine) {
    item_list_box::set_nameless_item_guard(e, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::rc::Rc;

    const LIST_REMOVE_ALL: u32 = 0x0073_0950;
    const LIST_DESTRUCTOR: u32 = 0x0073_08e0;
    const REPAIR_MENU: u32 = 0x011d_a75c;
    const REPAIR_TARGET_ENTRY: u32 = 0x011d_a760;

    /// A test engine with `part` installed or not, the pages of the globals mapped and every
    /// call logged.
    fn engine(part: &Part, fixed: bool) -> Engine {
        let mut e = Engine::new();
        if fixed {
            (part.install)(&mut e);
        }
        // The globals read, and the empty string (`01011584`), the player (`011dea3c`), the item
        // tiles' keep flag (`011d8909`) and the drop position (`011f426c`) the game's functions
        // read.
        for page in [
            HUD_MENU,
            REPAIR_MENU,
            0x0101_1584,
            0x011d_ea3c,
            0x011d_8909,
            0x011f_426c,
        ] {
            e.map(page & !0xfff, 0x1000);
        }
        e.call_log = Some(vec![]);
        e
    }

    /// The stop's text, or `None` when `f` ran to its end.
    fn stop(f: impl FnOnce()) -> Option<String> {
        let out = catch_unwind(AssertUnwindSafe(f)).err()?;
        Some(
            out.downcast_ref::<String>()
                .cloned()
                .or_else(|| out.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default(),
        )
    }

    /// A call's answer, not looked at.
    fn answered(_: Ret) {}

    fn calls(e: &Engine) -> Vec<u32> {
        e.call_log.as_ref().unwrap().iter().map(|c| c.0).collect()
    }

    fn calls_to(e: &Engine, callee: u32) -> usize {
        calls(e).iter().filter(|&&c| c == callee).count()
    }

    /// Whether the run called nothing but `at` (the test's own call).
    fn only(e: &Engine, at: u32) -> bool {
        calls(e).iter().all(|&c| c == at)
    }

    /// An entry at memory nobody mapped: what any read through it stops at.
    const GONE: u32 = 0x0f00_0000;

    #[test]
    fn target_updates_without_a_hud_keep_the_flags_but_skip_the_tiles() {
        for (target, enabled) in [(0u32, true), (GONE, false)] {
            let mut vanilla = engine(&MISSING_HUD_TILE, false);
            let args = args![target, enabled];
            let stopped = stop(|| answered(vanilla.call(HUD_SET_TARGET_TYPE, &args)));
            assert!(stopped.unwrap().contains("00000120"));

            let mut e = engine(&MISSING_HUD_TILE, true);
            e.mem.set_u8(0x011d_96ba, 1);
            e.mem.set_u8(0x011d_96b9, u8::from(!enabled));
            e.call(HUD_SET_TARGET_TYPE, &args);
            assert!(only(&e, HUD_SET_TARGET_TYPE));
            assert_eq!(e.mem.u8(0x011d_96ba), 0);
            assert_eq!(e.mem.u8(0x011d_96b9), u8::from(enabled));
        }
    }

    #[test]
    fn location_and_hit_updates_do_not_access_a_closed_hud() {
        for (address, fault) in [
            (HUD_SET_WORLDSPACE_TEXT, "00000068"),
            (HUD_PLAYER_HIT, "0000024c"),
            (HUD_TARGET_HIT, "00000250"),
        ] {
            for fixed in [false, true] {
                let mut e = engine(&MISSING_HUD_TILE, fixed);
                e.register_double(0x00a0_1860, |_, _| 42u32.into_ret());
                e.register_double(0x0082_5c00, |_, _| 123u32.into_ret());
                let stopped = stop(|| answered(e.call(address, &args![1u32])));
                if !fixed {
                    assert!(stopped.unwrap().contains(fault));
                } else {
                    assert_eq!(stopped, None);
                    if address == HUD_SET_WORLDSPACE_TEXT {
                        assert_eq!(e.mem.u32(0x011d_9af4), 42);
                    } else {
                        assert!(only(&e, address));
                    }
                }
            }
        }
    }

    #[test]
    fn hud_updates_resume_when_the_hud_is_recreated() {
        let mut e = engine(&MISSING_HUD_TILE, true);
        e.call(HUD_SET_TARGET_TYPE, &args![0u32, false]);
        let menu = e.mem.alloc(0x278);
        e.mem.set_u32(HUD_MENU, menu);
        e.mem.set_u32(menu + 0x120, 0x4000);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_f64(0x0101_2070, 1.0);
        e.register_double(0x00a0_11b0, |_, a| {
            assert_eq!(a, &[0x4000, 0xff4]);
            Ret::default()
        });
        e.call(HUD_SET_TARGET_TYPE, &args![0u32, true]);
        assert_eq!(calls_to(&e, 0x00a0_11b0), 1);

        e.mem.set_u32(menu + 0x68, 0x5000);
        e.mem.set_u32(0x011d_9af8, 1);
        e.register_double(0x00a0_11b0, |_, a| {
            assert_eq!(a, &[0x5000, 0xfa9]);
            1.0f64.into_ret()
        });
        e.call(HUD_SET_WORLDSPACE_TEXT, &args![1u32]);
        assert_eq!(calls_to(&e, 0x00a0_11b0), 2);

        e.register_double(0x0082_5c00, |_, _| 123u32.into_ret());
        e.call(HUD_PLAYER_HIT, &args![1u32]);
        e.call(HUD_TARGET_HIT, &args![1u32]);
        assert_eq!(e.mem.u32(menu + 0x24c), 123);
        assert_eq!(e.mem.u32(menu + 0x250), 123);
    }

    const ITEM_DELETE: u32 = 0x0044_59e0;
    const LIST_HAS_FLAG: u32 = 0x0072_42c0;
    const FREE: u32 = 0x0040_1030;
    /// The list's deleting destructor (`ListBox<ItemChange_P>`, Xbox PDB): the destructor, then
    /// the block freed when asked.
    const LIST_DELETING_DESTRUCTOR: u32 = 0x0073_1580;

    /// A list of three items whose data blocks are `data`, owning them; the repair menu open on
    /// `target` when given; emptied by calling `at` (with flags 0 for the deleting destructor:
    /// no free). The tiles are none, the nodes are freed by the test's free, the rest of "remove
    /// all" answers nothing. The data blocks deleted, in order.
    fn empty_list(fixed: bool, target: Option<usize>, at: u32) -> (Vec<u32>, Vec<u32>, u32) {
        let mut e = engine(&REPAIR_TARGET, fixed);
        let data: Vec<u32> = (0..3).map(|_| e.mem.alloc(0xc)).collect();
        let items: Vec<u32> = data
            .iter()
            .map(|&d| {
                let item = e.mem.alloc(8);
                e.mem.set_u32(item + 4, d);
                item
            })
            .collect();
        let list = e.mem.alloc(0x30);
        e.mem.set_u32(list + 4, items[0]);
        let mut next = 0;
        for &item in items[1..].iter().rev() {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(node + 4, next);
            next = node;
        }
        e.mem.set_u32(list + 8, next);
        if let Some(t) = target {
            let menu = e.mem.alloc(0x10);
            e.set_global(REPAIR_MENU, menu);
            e.set_global(REPAIR_TARGET_ENTRY, data[t]);
        }
        let deleted = Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = deleted.clone();
        e.register_double(ITEM_DELETE, move |_, a| {
            log.borrow_mut().push(a[0]);
            Ret::default()
        });
        e.register(LIST_HAS_FLAG, |_, _| 1u32.into_ret());
        // The item's free, the node's next and delete, the list's height and highlight, and the
        // destructor's own two (`007211c0`, `0046ffb0`).
        for stub in [
            FREE,
            0x006e_cd40,
            0x0047_02f0,
            0x0071_ad30,
            0x0071_a740,
            0x0072_11c0,
            0x0046_ffb0,
        ] {
            e.register(stub, |_, _| Ret::default());
        }
        e.call(at, &args![list, 0u32]);
        assert_eq!(e.mem.u32(list + 4), 0, "the list ends empty");
        let kept = target.map_or(0, |t| e.mem.u32(data[t]));
        let deleted = deleted.borrow().clone();
        (deleted, data, kept)
    }

    /// The repair target as the first, middle and last entry: the game's deletes all three;
    /// fixed every other entry's data is deleted and the target's stays.
    #[test]
    fn emptying_a_list_behind_the_repair_menu_keeps_its_target() {
        for target in 0..3 {
            let (deleted, data, _) = empty_list(false, Some(target), LIST_REMOVE_ALL);
            let mut sorted = deleted.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, data);
            let (deleted, data, _) = empty_list(true, Some(target), LIST_REMOVE_ALL);
            let mut want = data.clone();
            want.remove(target);
            let mut sorted = deleted.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, want, "target {target}");
        }
    }

    /// With no repair menu open, emptying deletes every entry's data, fixed or not, and in the
    /// same order.
    #[test]
    fn emptying_a_list_with_no_repair_target_is_the_games() {
        let (game, _, _) = empty_list(false, None, LIST_REMOVE_ALL);
        let (fixed, _, _) = empty_list(true, None, LIST_REMOVE_ALL);
        assert_eq!(game.len(), 3);
        assert_eq!(game, fixed);
    }

    /// A list destroyed behind the open repair menu keeps the target too, by the destructor or by
    /// the deleting destructor, which reaches the destructor by its address.
    #[test]
    fn destroying_a_list_behind_the_repair_menu_keeps_its_target() {
        for at in [LIST_DESTRUCTOR, LIST_DELETING_DESTRUCTOR] {
            let (deleted, data, _) = empty_list(true, Some(1), at);
            let mut sorted = deleted.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, vec![data[0], data[2]], "{at:08x}");
            let (deleted, _, _) = empty_list(false, Some(1), at);
            assert_eq!(deleted.len(), 3, "{at:08x}");
        }
    }

    /// The list's fill from a container (the interface family's native code) and what it calls
    /// here: `__RTDynamicCast`, the iterator's delete, the item's "has mods", the inventory walk
    /// and its next item, the allocator, a new item and its copy, and the list's add.
    const LIST_FILL: u32 = 0x0071_9ef0;
    const DYNAMIC_CAST: u32 = 0x00ec_43fb;
    const ITERATOR_DELETE: u32 = 0x004b_f630;
    const ITEM_HAS_MODS: u32 = 0x004b_d820;
    const INVENTORY_WALK: u32 = 0x0057_5510;
    const NEXT_ITEM: u32 = 0x004c_a330;
    const ALLOCATE: u32 = 0x0040_1000;
    const ITEM_CONSTRUCTOR: u32 = 0x0076_b630;
    const ITEM_COPY: u32 = 0x004b_c810;
    const LIST_ADD_ITEM: u32 = 0x0071_a320;

    /// A list filled from one item whose name component is `name` (`None`: none), split or not:
    /// the texts the list was given, or the stop's text.
    fn fill(
        fixed: bool,
        name: Option<&str>,
        count: i32,
        split: bool,
    ) -> Result<Vec<String>, String> {
        let mut e = engine(&NAMELESS_ITEM, fixed);
        // Set either way: a key an earlier test's engine left at the same kernel address must not
        // decide this run (the part's install sets it on when fixed).
        item_list_box::set_nameless_item_guard(&e, fixed);
        let this = e.mem.alloc(0x30);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x1c, 0x00c6_001c);
        e.mem.set_u32(this + 0xc, 1);
        e.mem.set_u32(this + 0x18, 1);
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, count as u32);
        let form = e.mem.alloc(0x10);
        e.mem.set_u32(item + 8, form);
        let full_name = match name {
            None => 0,
            Some(text) => {
                let chars = e.mem.alloc(0x40);
                for (i, b) in text.bytes().enumerate() {
                    e.mem.set_u8(chars + i as u32, b);
                }
                let full_name = e.mem.alloc(0xc);
                e.mem.set_u32(full_name + 4, chars);
                e.mem.set_u16(full_name + 8, text.len() as u16);
                full_name
            }
        };
        e.register_double(DYNAMIC_CAST, move |_, _| full_name.into_ret());
        for stub in [0x00c6_001c, ITERATOR_DELETE, ITEM_COPY] {
            e.register(stub, |_, _| Ret::default());
        }
        e.register(ITEM_HAS_MODS, |_, _| 0u32.into_ret());
        e.register(INVENTORY_WALK, |e, a| {
            e.mem.set_u32(a[2], 1);
            e.mem.set_u32(a[3], 1);
            Ret::default()
        });
        let handed = Rc::new(Cell::new(false));
        let once = handed.clone();
        e.register_double(NEXT_ITEM, move |_, _| {
            if once.replace(true) {
                0u32.into_ret()
            } else {
                item.into_ret()
            }
        });
        e.register(ALLOCATE, |e, _| e.mem.alloc(0xc).into_ret());
        e.register(ITEM_CONSTRUCTOR, |_, a| a[0].into_ret());
        let texts = Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = texts.clone();
        e.register_double(LIST_ADD_ITEM, move |e, a| {
            let mut text = String::new();
            let mut at = a[2];
            while e.mem.u8(at) != 0 {
                text.push(e.mem.u8(at) as char);
                at += 1;
            }
            log.borrow_mut().push(text);
            0u32.into_ret()
        });
        let args = args![this, 1u32, 0u32, 0u32, 0u32, u32::from(split), 0u32];
        let stopped = stop(|| answered(e.call(LIST_FILL, &args)));
        // The switch is the run's: off again before this engine (and its run's key) goes.
        item_list_box::set_nameless_item_guard(&e, false);
        let out = texts.borrow().clone();
        match stopped {
            None => Ok(out),
            Some(text) => Err(text),
        }
    }

    /// An item whose form has no name component: the game's fill stops reading the name at
    /// address 4; fixed it is listed blank, once per unit when split.
    #[test]
    fn a_nameless_item_is_listed_blank() {
        for split in [false, true] {
            let stopped = fill(false, None, 1, split).unwrap_err();
            assert!(stopped.contains("00000004"), "{stopped}");
        }
        assert_eq!(fill(true, None, 1, false), Ok(vec![String::new()]));
        assert_eq!(fill(true, None, 3, true), Ok(vec![String::new(); 3]));
    }

    /// A named item is listed by its name, fixed or not.
    #[test]
    fn a_named_item_is_listed_as_the_game_lists_it() {
        for split in [false, true] {
            let game = fill(false, Some("Stimpak"), 2, split);
            assert_eq!(fill(true, Some("Stimpak"), 2, split), game);
            let want = if split { 2 } else { 1 };
            assert_eq!(game, Ok(vec!["Stimpak".to_string(); want]));
        }
    }

    /// The part registers nothing: the fill stays the interface family's native code, and the
    /// family keeps its direct calls (a body registered at the fill would send the whole family by
    /// address). Its switch is its run's own: another run's fill is the game's.
    #[test]
    fn the_nameless_item_part_is_a_switch_of_its_run() {
        assert!(NAMELESS_ITEM.addresses.is_empty());
        let other = Engine::new();
        item_list_box::set_nameless_item_guard(&other, false);
        let mut e = Engine::new();
        let family = engine::engine_typed::interface::FAMILY;
        let before = e.typed_direct(family, LIST_FILL);
        (NAMELESS_ITEM.install)(&mut e);
        assert_eq!(e.typed_direct(family, LIST_FILL), before);
        assert!(item_list_box::nameless_item_guard_on(&e));
        assert!(
            !item_list_box::nameless_item_guard_on(&other),
            "another run's switch"
        );
        let stopped = fill(false, None, 1, false).unwrap_err();
        assert!(stopped.contains("00000004"), "{stopped}");
        item_list_box::set_nameless_item_guard(&e, false);
        assert!(!item_list_box::nameless_item_guard_on(&e));
    }
}
