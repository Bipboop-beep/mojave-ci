//! Native fallbacks for calls that built-in hooks can intercept.
//! Both game threads can use these integer and pointer operations.
//!
//! The host can redirect file reads, xNVSE can observe cell state and diagnostics,
//! and JIP can intercept the muzzle-flash lookup. Callers dispatch by address so
//! installing one of these hooks leaves the other families' direct calls intact.
//!
//! The submodules hold the functions of `overridable.tsv` (a fix of the host or a built-in extender
//! may register over each), one module per unit. No `typed_call!` names a member: each is called by
//! address, so whatever is registered there runs.

mod actor;
mod actor_magic;
mod actor_p4;
mod actor_p6;
mod bgsbodypart;
mod bgsimpactdataset;
mod bgssaveloadgame;
mod bipedanim;
mod bsfacegenmanager;
mod calendar;
mod combatcontroller;
mod combatformulas;
mod combatgroup;
mod combatprocedureswitchweapon;
mod companionwheelmenu;
mod containermenu;
mod explosion;
mod extradatalist;
mod fadermanager;
mod form_support;
mod highprocess_p5;
mod hitdata;
mod hudmainmenu;
pub(crate) mod inventorychanges;
mod inventorymenu;
mod itemmodmenu;
mod loadingmenu;
mod mobileobject;
mod playercharacter_p3;
mod racesexmenu;
mod recipemenu;
mod run_00474cb0;
mod run_0050de20;
mod run_00525a90;
mod run_00595310;
mod run_005e3630;
mod run_00601750;
mod run_006151d0;
mod run_008d4cc0;
pub mod startmenu;
mod tesanimgroup;
mod tescontainer;
mod tesdatahandler;
mod tesform;
mod tesnpc;
mod tesobject;
mod tesobjectdoor;
mod tesobjectweap;
mod tesscriptcompiler;
mod tesscriptfunctions;
mod tesscriptfunctions_p3;
mod tesscriptfunctions_p6;
mod testopic;
mod tile;

use crate::crt::{misc5, misc6, ni_file};
use crate::interface::{control, menu_navigation};
use crate::render::texture_palette;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub const FAMILY: FamilyId = FamilyId::new(42);

pub static WRAPPED: Family = Family {
    name: "wrapped",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

// Typed from 0043c3b0
pub fn file_entry_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xc;
    const MASK: u32 = 0x7fff_ffff;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 004512a0
pub fn set_cell_state(e: &mut Engine, cell: Ptr, state: u8) {
    const FIELD: u32 = 0x26;
    e.mem.set_u8(cell.addr().wrapping_add(FIELD), state);
}

// Typed from 005b5e40
pub fn debug_print(_e: &mut Engine) -> u32 {
    0
}

// Typed from 008d9300
pub fn high_process_get_current_muzzle_flash(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x3d4;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

fn retry_allocation(e: &mut Engine, size: u32, attempt: impl Fn(&mut Engine) -> u32) -> u32 {
    const MAX_WAIT: u32 = 0x0126_fdfc;
    let mut delay = 0u32;
    loop {
        let result = attempt(e);
        if result != 0 || size == 0 || e.mem.u32(MAX_WAIT) == 0 {
            return result;
        }
        e.call(0x00fd_f104, &args![delay]);
        delay = delay.wrapping_add(1000);
        if delay > e.mem.u32(MAX_WAIT) {
            return 0;
        }
    }
}

// Typed from 00ed0d70
pub fn realloc_crt(e: &mut Engine, block: u32, size: u32) -> u32 {
    retry_allocation(e, size, |e| e.call(0x00ec_cf5d, &args![block, size]).u32())
}

// Typed from 00ed0dbe
pub fn recalloc_crt(e: &mut Engine, block: u32, count: u32, size: u32) -> u32 {
    retry_allocation(e, size, |e| {
        e.call(0x00ee_1700, &args![block, count, size]).u32()
    })
}

fn funcs() -> Vec<(u32, AbiFn)> {
    let mut funcs = vec![
        entry!(0x00ec_89e9, misc5::isalnum(u32) -> u32),
        entry!(0x00ed_0d70, realloc_crt(u32, u32) -> u32),
        entry!(0x00ed_0dbe, recalloc_crt(u32, u32, u32) -> u32),
        entry!(0x00ed_dd7d, misc6::calloc(u32, u32) -> u32),
        entry!(0x00ee_1700, misc6::recalloc(u32, u32, u32) -> u32),
        entry!(0x00aa_14d0, ni_file::open_buffered_file(u32, u32, u32, u32) -> u32),
        entry!(0x00aa_15f0, ni_file::file_size(u32) -> u32),
        entry!(0x00aa_16d0, ni_file::seek(u32, i32, i32)),
        entry!(0x00a6_1890, texture_palette::tex_map_remove(Ptr<_>, u32)),
        entry!(
            0x00a6_1a60,
            texture_palette::entry_map_find(Ptr<_>, u32, u32, u32) -> bool
        ),
        entry!(0x0043_c3b0, file_entry_offset(Ptr) -> u32),
        entry!(0x0045_12a0, set_cell_state(Ptr, u8)),
        // The host's missing-tile fix registers over these three.
        entry!(0x0077_2c30, control::hud_main_menu_set_worldspace_text(Ptr)),
        entry!(
            0x0077_f420,
            menu_navigation::hudmainmenu_update_in_order_2(u8)
        ),
        entry!(
            0x0077_f490,
            menu_navigation::hudmainmenu_update_in_order_3(u8)
        ),
        entry!(0x005b_5e40, debug_print() -> u32),
        entry!(0x008d_9300, high_process_get_current_muzzle_flash(Ptr) -> Ptr),
    ];
    funcs.extend(actor::funcs());
    funcs.extend(actor_magic::funcs());
    funcs.extend(actor_p4::funcs());
    funcs.extend(actor_p6::funcs());
    funcs.extend(bgsbodypart::funcs());
    funcs.extend(bgsimpactdataset::funcs());
    funcs.extend(bgssaveloadgame::funcs());
    funcs.extend(bipedanim::funcs());
    funcs.extend(bsfacegenmanager::funcs());
    funcs.extend(calendar::funcs());
    funcs.extend(combatcontroller::funcs());
    funcs.extend(combatformulas::funcs());
    funcs.extend(combatgroup::funcs());
    funcs.extend(combatprocedureswitchweapon::funcs());
    funcs.extend(companionwheelmenu::funcs());
    funcs.extend(containermenu::funcs());
    funcs.extend(explosion::funcs());
    funcs.extend(extradatalist::funcs());
    funcs.extend(fadermanager::funcs());
    funcs.extend(form_support::funcs());
    funcs.extend(highprocess_p5::funcs());
    funcs.extend(hitdata::funcs());
    funcs.extend(hudmainmenu::funcs());
    funcs.extend(inventorychanges::funcs());
    funcs.extend(inventorymenu::funcs());
    funcs.extend(itemmodmenu::funcs());
    funcs.extend(loadingmenu::funcs());
    funcs.extend(mobileobject::funcs());
    funcs.extend(playercharacter_p3::funcs());
    funcs.extend(racesexmenu::funcs());
    funcs.extend(recipemenu::funcs());
    funcs.extend(run_00474cb0::funcs());
    funcs.extend(run_0050de20::funcs());
    funcs.extend(run_00525a90::funcs());
    funcs.extend(run_00595310::funcs());
    funcs.extend(run_005e3630::funcs());
    funcs.extend(run_00601750::funcs());
    funcs.extend(run_006151d0::funcs());
    funcs.extend(run_008d4cc0::funcs());
    funcs.extend(startmenu::funcs());
    funcs.extend(tesanimgroup::funcs());
    funcs.extend(tescontainer::funcs());
    funcs.extend(tesdatahandler::funcs());
    funcs.extend(tesform::funcs());
    funcs.extend(tesnpc::funcs());
    funcs.extend(tesobject::funcs());
    funcs.extend(tesobjectdoor::funcs());
    funcs.extend(tesobjectweap::funcs());
    funcs.extend(tesscriptcompiler::funcs());
    funcs.extend(tesscriptfunctions::funcs());
    funcs.extend(tesscriptfunctions_p3::funcs());
    funcs.extend(tesscriptfunctions_p6::funcs());
    funcs.extend(testopic::funcs());
    funcs.extend(tile::funcs());
    funcs
}
