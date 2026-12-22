//! The temp effects (`magic::temp_effects`) against their translations.
//!
//! What stands in: every callee outside the leaf family — the base effect's
//! constructor, save and load, the particle constructor and initializer, the
//! debris placement, the controller manager's lookups, the model loader, the
//! sound handles, the save stream's readers and writers (which copy through the
//! buffer at the save-load game's +0x14 and move it, as the game does), the
//! settings and the report flag, and the vtable slots the code asks (the form's
//! text, the cell node's attach, the walk's node test). The leaf family is
//! named, so its getters run as typed code in the typed runs; no other family
//! is named, so each `typed_call!` outside it goes by address over the stands-in
//! and is listed in `goes_by_address`.
//!
//! The walk (`0068a8f0`) is tested only where it does not recurse: the original
//! reaches itself with a plain Rust call, which is not logged, while the typed
//! version's `typed_call!` to its own address goes by address and is. No call
//! filter can reconcile the two (a plain-callee listing would also drop the
//! typed run's own entry call), so the scenarios keep the node test's answer
//! null or the child count zero; the recursion itself is covered by the
//! original unit's own test in `run_0068a8d0`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::temp_effects as target;

// ---------------------------------------------------------------------------
// Small helpers.
// ---------------------------------------------------------------------------

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A stand-in that answers `eax`.
fn answer(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| ret(eax));
}

/// Stand-ins that do nothing and answer nothing.
fn quiet_all(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

// ---------------------------------------------------------------------------
// Stand-in addresses (in the CONFIG page; never called by the exe's code) and
// the exe's own words the code reads.
// ---------------------------------------------------------------------------

/// The page the stands-in objects and the report flag byte live in.
const CONFIG: u32 = 0x0300_0000;
/// The vtable filler: every unlisted slot answers 0.
const NULL_SLOT: u32 = CONFIG + 0x1000;
/// The form's text (vtable slot 0x130).
const FORM_TEXT: u32 = CONFIG + 0x1004;
/// The walk's node test (vtable slot 0xc).
const AS_NODE: u32 = CONFIG + 0x1008;
/// The cell node's attach (vtable slot 0xdc).
const ATTACH: u32 = CONFIG + 0x100c;
/// The report flag byte `00408d60` answers.
const FLAG_BYTE: u32 = CONFIG + 0x1010;

/// The `TESSaveLoadGame` singleton pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// The -1.0f32 global the manager save/load calls pass.
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
/// The 1000.0f64 global the milliseconds are divided by.
const THOUSAND: u32 = 0x0101_7b70;
/// The timer `00825c00` is asked on for its milliseconds.
const TIMER: u32 = 0x011f_6394;
/// The model loader singleton pointer.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The save buffer and its capacity.
const BUFFER: u32 = 0x0400_0000;
const BUFFER_SIZE: u32 = 0x2000;
/// The save-load game object's fields.
const POSITION: u32 = 0x14;
const VERSION: u32 = 0x80;
/// The save block's tag (`KOLB` as the stream holds it).
const BLOCK_TAG: u32 = 0x424c_4f4b;
/// The vtable slots the code asks.
const SLOT_FORM_TEXT: u32 = 0x130;
const SLOT_ATTACH_CHILD: u32 = 0xdc;
const AS_NODE_SLOT: u32 = 0xc;

/// The exe's functions the code calls, by address.
const USE_BLOCKS: u32 = 0x0086_2110;
const SETTING_BYTE: u32 = 0x0040_8d60;
const BUFFER_POSITION: u32 = 0x0082_5c00;
const SAVE_BYTES: u32 = 0x0085_79b0;
const LOAD_BYTES: u32 = 0x0085_79e0;
const SKIP_BYTES: u32 = 0x0085_7bd0;
const SAVE_VERSION: u32 = 0x008d_f040;
const SAVING_RECORD: u32 = 0x004f_d3e0;
const LOADING_RECORD: u32 = 0x004f_d3c0;
const FORM_LOOKUP: u32 = 0x0048_39c0;
const PRINT_WARNING: u32 = 0x005b_5e40;
const FIRST_CONTROLLER: u32 = 0x0043_b230;
const CAST_IF: u32 = 0x0065_3270;
const MANAGER_SEQUENCE: u32 = 0x0047_a520;
const MANAGER_LOAD: u32 = 0x0055_ffa0;

// ---------------------------------------------------------------------------
// Objects and the save world.
// ---------------------------------------------------------------------------

/// An object whose vtable answers every slot with `NULL_SLOT` but the listed
/// ones (byte offset, target).
fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    e.register(NULL_SLOT, |_, _| ret(0));
    let vtable = e.mem.alloc(0x200);
    for slot in (0..0x200).step_by(4) {
        e.mem.set_u32(vtable + slot, NULL_SLOT);
    }
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    let this = e.mem.alloc(size);
    e.mem.set_u32(this, vtable);
    this
}

/// A zeroed block of `size` bytes holding `words` from +0 on.
fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size);
    for (k, word) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * k as u32, *word);
    }
    at
}

/// The save or load stub `a` (game, address, size): copies `size` bytes between
/// the address and the buffer at the game's position, moving it on.
fn write_bytes(e: &mut Engine, a: &[u32], size: u32) -> Ret {
    let at = e.mem.u32(a[0] + POSITION);
    for k in 0..size {
        let byte = e.mem.u8(a[1] + k);
        e.mem.set_u8(at + k, byte);
    }
    e.mem.set_u32(a[0] + POSITION, at + size);
    ret(0)
}

fn read_bytes(e: &mut Engine, a: &[u32], size: u32) -> Ret {
    let at = e.mem.u32(a[0] + POSITION);
    for k in 0..size {
        let byte = e.mem.u8(at + k);
        e.mem.set_u8(a[1] + k, byte);
    }
    e.mem.set_u32(a[0] + POSITION, at + size);
    ret(0)
}

/// The pages, the save-load game object with its buffer, and the stream's
/// stands-in: the position reader, the byte writers and readers, the skip, the
/// version, the report flag's address and the warning. Returns the game object.
fn save_world(e: &mut Engine, version: u8) -> u32 {
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x011c_3000,
        0x011d_e000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(CONFIG, 0x2000);
    e.map(BUFFER, BUFFER_SIZE);
    // Page 0 with a null object, so a read or a virtual call on a null pointer
    // runs as the exe's would.
    e.map(0, 0x1000);
    let null_vtable = e.mem.alloc(0x200);
    e.register(NULL_SLOT, |_, _| ret(0));
    for slot in (0..0x200).step_by(4) {
        e.mem.set_u32(null_vtable + slot, NULL_SLOT);
    }
    e.mem.set_u32(0, null_vtable);

    let game = e.mem.alloc(0x100);
    e.mem.set_u32(SAVE_LOAD_GAME, game);
    e.mem.set_u32(game + POSITION, BUFFER);
    e.mem.set_u8(game + VERSION, version);

    e.register_double(BUFFER_POSITION, |e, a| ret(e.mem.u32(a[0] + POSITION)));
    e.register(SAVE_BYTES, |e, a| write_bytes(e, a, a[2]));
    e.register(LOAD_BYTES, |e, a| read_bytes(e, a, a[2]));
    e.register(SKIP_BYTES, |e, a| {
        let at = e.mem.u32(a[0] + POSITION);
        e.mem.set_u32(a[0] + POSITION, at + a[1]);
        ret(0)
    });
    e.register_double(SAVE_VERSION, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + VERSION)))
    });
    answer(e, SETTING_BYTE, FLAG_BYTE);
    quiet_all(e, &[PRINT_WARNING]);

    // The form every id lookup answers, with its text slot.
    let form = object(e, 0x20, &[(SLOT_FORM_TEXT, FORM_TEXT)]);
    answer(e, FORM_TEXT, 0x7777);
    answer(e, FORM_LOOKUP, form);

    e.mem.set_f32(MINUS_ONE_FLOAT, -1.0);
    e.mem.set_f64(THOUSAND, 1000.0);
    e.mem.set_u32(TIMER + POSITION, 500);
    e.mem.set_u32(MODEL_LOADER, 0x9000);
    game
}

/// The controller manager's stands-in: a first controller and the cast that
/// answers `manager` for it (0 for no manager).
fn controller_manager(e: &mut Engine, manager: u32) {
    let controller = e.mem.alloc(0x10);
    e.register_double(FIRST_CONTROLLER, move |_, _| {
        ret(if manager == 0 { 0 } else { controller })
    });
    e.register_double(CAST_IF, move |_, _| ret(manager));
}

/// The record of the form being saved or loaded: its id at +0, its flags at +5
/// and its version byte at +9.
fn record(e: &mut Engine) -> u32 {
    let rec = e.mem.alloc(0x10);
    e.mem.set_u32(rec, 0x1234);
    e.mem.set_u32(rec + 5, 0x55);
    e.mem.set_u8(rec + 9, 78);
    rec
}

// ---------------------------------------------------------------------------
// 006828e0 — BSTempEffect save size.
// ---------------------------------------------------------------------------

#[test]
fn save_size_answers_twelve() {
    Diff::new(entry!(0x0068_28e0, target::bs_temp_effect_save_size(Ptr) -> u16))
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// 00682b00 — BSTempEffectDebris constructor from a direction.
// ---------------------------------------------------------------------------

#[test]
fn debris_constructor_builds_the_matrix_and_places_the_node() {
    Diff::new(entry!(
        0x0068_2b00,
        target::bstempeffectdebris_construct_from_direction(
            Ptr, u32, f32, u32, u32, u32, Ptr, u32, u32, f32, u32, u32
        ) -> Ptr
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0068_27b0,
        0x0063_3c90,
        0x0066_b0d0,
        0x0045_7990,
        0x004b_5550,
        0x00a5_9780,
        0x0068_2d10,
    ])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
    .setup(|e, case| {
        let scenario = case.word(0);
        let lifetime = case.word(1);
        quiet_all(e, &[0x0068_27b0, 0x0063_3c90, 0x00a5_9780, 0x0068_2d10]);
        // The pointer's assign writes, as the game's does.
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0045_7990, |_, _| st0(2.0));
        e.register_double(0x004b_5550, |_, _| st0(0.5));
        let this = e.mem.alloc(0x24);
        let direction = e.mem.alloc(0xc);
        // The direction's three floats: ordinary, signed zeros and a
        // signalling NaN, then huge, denormal and negative.
        let triple = match scenario {
            0 => [1.0f32.to_bits(), 2.0f32.to_bits(), 3.0f32.to_bits()],
            1 => [0.0f32.to_bits(), 0x8000_0000, 0x7f80_0001],
            _ => [0x7f7f_ffff, 0x0000_0001, 0xbf80_0000],
        };
        for k in 0..3u32 {
            e.mem.set_u32(direction + 4 * k, triple[k as usize]);
        }
        vec![
            this,
            0x1000,
            lifetime,
            0x2000,
            0x3000,
            0x4000,
            direction,
            0x5000,
            0x6000,
            1.5f32.to_bits(),
            0x7000,
            0x81,
        ]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 00689210 — create a particle effect.
// ---------------------------------------------------------------------------

#[test]
fn particle_create_allocates_initializes_and_lists() {
    Diff::new(entry!(
        0x0068_9210,
        target::bs_temp_effect_particle_create(
            u32, f32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32,
            u32, u32
        ) -> u32
    ))
    .goes_by_address(&[
        0x00aa_13e0,
        0x0068_8fc0,
        0x0045_6fc0,
        0x0068_9310,
        0x0097_3fd0,
    ])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
    .setup(|e, case| {
        let scenario = case.word(0);
        let rotation_0 = case.word(1);
        // 0: no cell; 1: the allocation fails; 2: ordinary.
        let cell = if scenario == 0 { 0 } else { 0x1000 };
        if scenario == 1 {
            answer(e, 0x00aa_13e0, 0);
        } else {
            e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
        }
        // The constructor answers the block it is given.
        e.register(0x0068_8fc0, |_, a| ret(a[0]));
        let node = e.mem.alloc(0x10);
        answer(e, 0x0045_6fc0, node);
        quiet_all(e, &[0x0068_9310, 0x0097_3fd0]);
        vec![
            cell,
            1.0f32.to_bits(),
            0x2000,
            rotation_0,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            0x1111,
            0x2222,
            0x3333,
            2.0f32.to_bits(),
            0x77,
            0x88,
        ]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 00689920 — play the particle object's sequence.
// ---------------------------------------------------------------------------

#[test]
fn play_sequence_activates_and_raises_the_lifetime() {
    Diff::new(entry!(
        0x0068_9920,
        target::bs_temp_effect_particle_play_sequence(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0043_8170,
        0x0043_81b0,
        0x0047_aab0,
        0x0050_8100,
        0x0043_b230,
        0x0065_3270,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let scenario = case.word(0);
        // 0: no controller manager; 1: no sequence of that name; 2: the
        // lifetime (1.0) is below the sequence's length (2.0) and is raised;
        // 3: the lifetime (3.0) already covers it.
        controller_manager(e, if scenario == 0 { 0 } else { 0x5000 });
        e.register_double(0x0043_8170, |_, a| ret(a[0]));
        answer(e, MANAGER_SEQUENCE, if scenario == 1 { 0 } else { 0x6000 });
        quiet_all(e, &[0x0043_81b0, 0x0047_aab0]);
        e.register_double(0x0050_8100, |_, _| st0(2.0));
        let this = e.mem.alloc(0x74);
        e.mem.set_u32(this + 0x18, 0x4000);
        e.mem
            .set_f32(this + 8, if scenario == 3 { 3.0 } else { 1.0 });
        vec![this, 0x7777]
    })
    .goes_by_address(&[0x0047_a520])
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 00689b20 — BSTempEffectParticle::GetSaveSize.
// ---------------------------------------------------------------------------

#[test]
fn get_save_size_sums_the_parts_and_reports() {
    Diff::new(entry!(
        0x0068_9b20,
        target::bs_temp_effect_particle_get_save_size(Ptr) -> u16
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0068_28e0,
        0x0044_a670,
        0x0055_fdb0,
        0x0086_2110,
        0x0040_8d60,
        0x0043_b230,
        0x0065_3270,
        0x004f_d3e0,
        0x0048_39c0,
    ])
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .setup(|e, case| {
        // Bits: 0 blocks, 1 controller manager, 2 report flag, 3 record.
        let scenario = case.word(0);
        save_world(e, 78);
        answer(e, USE_BLOCKS, scenario & 1);
        e.mem.set_u8(FLAG_BYTE, u8::from(scenario & 4 != 0));
        controller_manager(e, if scenario & 2 != 0 { 0x5000 } else { 0 });
        answer(e, 0x0055_fdb0, 3);
        answer(e, 0x0044_a670, 5);
        let rec = if scenario & 8 != 0 { record(e) } else { 0 };
        answer(e, SAVING_RECORD, rec);
        let this = e.mem.alloc(0x74);
        e.mem.set_u32(this + 0x1c, 0x2000);
        e.mem.set_u32(this + 0x18, 0x4000);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 00689cb0 — BSTempEffectParticle::SaveGame.
// ---------------------------------------------------------------------------

#[test]
fn save_game_writes_the_block_and_the_manager_count() {
    Diff::new(entry!(
        0x0068_9cb0,
        target::bs_temp_effect_particle_save_game(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0068_2920,
        0x0044_a670,
        0x006a_9540,
        0x00a6_df40,
        0x0043_c490,
        0x009c_dae0,
        0x0055_fdb0,
        0x0055_fe70,
        0x0086_2110,
        0x0040_8d60,
        0x0082_5c00,
        0x0085_79b0,
        0x004f_d3e0,
        0x0048_39c0,
        0x0043_b230,
        0x0065_3270,
    ])
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .setup(|e, case| {
        // Bits: 0 blocks, 1 controller manager, 2 report flag, 3 record.
        let scenario = case.word(0);
        save_world(e, 78);
        answer(e, USE_BLOCKS, scenario & 1);
        e.mem.set_u8(FLAG_BYTE, u8::from(scenario & 4 != 0));
        controller_manager(e, if scenario & 2 != 0 { 0x5000 } else { 0 });
        answer(e, 0x0055_fdb0, 2);
        let rec = if scenario & 8 != 0 { record(e) } else { 0 };
        answer(e, SAVING_RECORD, rec);
        quiet_all(e, &[0x0068_2920, 0x00a6_df40, 0x0055_fe70]);
        answer(e, 0x0044_a670, 5);
        let rotation = e.mem.alloc(0x10);
        answer(e, 0x006a_9540, rotation);
        let translation = block(e, 0xc, &[0xabc0, 0xabc1, 0xabc2]);
        answer(e, 0x0043_c490, translation);
        e.register_double(0x009c_dae0, |_, _| st0(2.5));
        let this = e.mem.alloc(0x74);
        let filename = e.mem.alloc(0x10);
        for k in 0..8u32 {
            e.mem.set_u8(filename + k, b"abcdefgh"[k as usize]);
        }
        e.mem.set_u32(this + 0x1c, filename);
        e.mem.set_u32(this + 0x18, 0x4000);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 00689f80 — BSTempEffectParticle::LoadGame.
// ---------------------------------------------------------------------------

/// The save buffer laid out as `SaveGame` left it: with `blocks`, the tag and
/// the size word first; then the name's length byte and name, the quaternion,
/// the translation, the scale and the sequence count.
fn load_buffer(e: &mut Engine, blocks: bool, tag_ok: bool, size: u16, count: u16) {
    let mut at = BUFFER;
    if blocks {
        e.mem
            .set_u32(at, if tag_ok { BLOCK_TAG } else { 0x4b4f_4c42 });
        at += 4;
        e.mem.set_u16(at, size);
        at += 2;
    }
    let name = b"abc";
    e.mem.set_u8(at, name.len() as u8);
    at += 1;
    for (k, byte) in name.iter().enumerate() {
        e.mem.set_u8(at + k as u32, *byte);
    }
    at += name.len() as u32;
    for k in 0..16u32 {
        e.mem.set_u8(at + k, 0x10 + k as u8);
    }
    at += 16;
    for k in 0..12u32 {
        e.mem.set_u8(at + k, 0x20 + k as u8);
    }
    at += 12;
    e.mem.set_f32(at, 2.0);
    at += 4;
    e.mem.set_u16(at, count);
}

/// One load scenario's engine and call words. The scenarios:
/// 0 the plain success; 1 within a block; 2 a bad tag without a record;
/// 3 a bad tag with one; 4 the base load failing; 5 the model missing;
/// 6 the model missing with a count to skip; 7 a count with a manager;
/// 8 a count without one; 9 the base failing with a count to skip;
/// 10 a block whose size overruns, without a record; 11 the same with one;
/// 12 the clone assigning a null object; 13 a block with a count and a manager.
fn load_scenario(e: &mut Engine, scenario: u32) -> Vec<u32> {
    save_world(e, 78);
    let blocks = matches!(scenario, 1 | 2 | 3 | 10 | 11 | 13);
    let tag_ok = !matches!(scenario, 2 | 3);
    let loaded = !matches!(scenario, 4 | 9);
    let model_ok = !matches!(scenario, 5 | 6);
    let count: u16 = if matches!(scenario, 6 | 7 | 8 | 9 | 13) {
        2
    } else {
        0
    };
    let manager = matches!(scenario, 7 | 13);
    let with_record = matches!(scenario, 3 | 11);
    // The block's size word: exact but for the overrunning scenarios.
    let size: u16 = if matches!(scenario, 10 | 11) { 50 } else { 40 };
    answer(e, USE_BLOCKS, u32::from(blocks));
    let rec = if with_record { record(e) } else { 0 };
    answer(e, LOADING_RECORD, rec);
    load_buffer(e, blocks, tag_ok, size, count);

    // The base load's answer (its low byte is what both sides read).
    answer(e, 0x0068_2990, u32::from(loaded));
    quiet_all(e, &[0x0040_3d30, 0x004f_0180]);
    let model = e.mem.alloc(0x20);
    answer(e, 0x0044_7080, if model_ok { model } else { 0 });
    let clone = e.mem.alloc(0x20);
    answer(e, 0x00a5_d680, clone);
    if scenario == 12 {
        // The pointer's assign writes null, so the object check fails.
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
    } else {
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
    }
    quiet_all(e, &[0x0063_3c90]);
    // The model finder writes the found model's pointer where it is asked.
    let found = e.mem.alloc(0x10);
    e.mem.set_u32(found, 0x7777);
    e.register_double(0x0044_72a0, move |e, a| {
        e.mem.set_u32(a[2], found);
        ret(0)
    });
    quiet_all(e, &[0x0044_0460, 0x0043_fa80, 0x0044_0490]);
    let node = object(e, 0x20, &[(SLOT_ATTACH_CHILD, ATTACH)]);
    e.register(ATTACH, ok);
    answer(e, 0x0054_97a0, node);
    quiet_all(e, &[0x00a5_a040, 0x0043_d410, 0x00a5_9c60, 0x00a6_d2d0]);
    controller_manager(e, if manager { 0x5000 } else { 0 });
    quiet_all(e, &[MANAGER_LOAD, 0x0040_c110]);

    let this = e.mem.alloc(0x74);
    e.mem.set_u32(this + 0xc, 0x1000);
    vec![this]
}

#[test]
fn load_game_reads_the_block_and_clones_the_model() {
    Diff::new(entry!(
        0x0068_9f80,
        target::bs_temp_effect_particle_load_game(Ptr) -> u8
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0068_2990,
        0x0040_3d30,
        0x004f_0180,
        0x0044_7080,
        0x00a5_d680,
        0x0066_b0d0,
        0x0063_3c90,
        0x0044_72a0,
        0x0044_0460,
        0x0043_fa80,
        0x0044_0490,
        0x0054_97a0,
        0x00a5_a040,
        0x0082_5c00,
        0x0043_d410,
        0x00a5_9c60,
        0x00a6_d2d0,
        0x0040_c110,
        0x0085_7bd0,
        0x0086_2110,
        0x0085_79e0,
        0x004f_d3c0,
        0x0048_39c0,
        0x008d_f040,
        0x0043_b230,
        0x0065_3270,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
    .setup(|e, case| load_scenario(e, case.word(0)))
    .goes_by_address(&[0x0055_ffa0])
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 0068a600 — restart the impact sounds.
// ---------------------------------------------------------------------------

#[test]
fn restart_impact_sounds_plays_each_set_sound() {
    Diff::new(entry!(
        0x0068_a600,
        target::bs_temp_effect_particle_restart_impact_sounds(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0068_a850,
        0x0045_3a70,
        0x00ad_73b0,
        0x0041_8900,
        0x0048_3710,
        0x0045_bb80,
        0x0068_a7d0,
        0x00ad_8f20,
        0x00ad_8830,
        0x0068_a810,
        0x0068_a830,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        // 0: no particle object; 1: no impact data; 2: only the first sound;
        // 3: both; 4: only the second.
        let scenario = case.word(0);
        quiet_all(
            e,
            &[
                0x0068_a850,
                0x0048_3710,
                0x0068_a7d0,
                0x00ad_8f20,
                0x00ad_8830,
            ],
        );
        // The impact data's two sound getters read their words.
        e.register_double(0x0068_a810, |e, a| ret(e.mem.u32(a[0] + 0x4c)));
        e.register_double(0x0068_a830, |e, a| ret(e.mem.u32(a[0] + 0x50)));
        let audio = e.mem.alloc(0x10);
        answer(e, 0x0045_3a70, audio);
        let handle = e.mem.alloc(0x10);
        answer(e, 0x00ad_73b0, handle);
        // The handle's assign writes, as the game's does.
        e.register(0x0041_8900, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let position = e.mem.alloc(0xc);
        answer(e, 0x0045_bb80, position);
        let this = e.mem.alloc(0x74);
        if scenario != 0 {
            e.mem.set_u32(this + 0x18, 0x4000);
        }
        if scenario != 1 {
            let data = e.mem.alloc(0x54);
            e.mem.set_u32(this + 0x58, data);
            let sound1 = e.mem.alloc(0x10);
            e.mem.set_u32(sound1 + 0xc, 0x1111);
            let sound2 = e.mem.alloc(0x10);
            e.mem.set_u32(sound2 + 0xc, 0x2222);
            if scenario != 4 {
                e.mem.set_u32(data + 0x4c, sound1);
            }
            if scenario != 2 {
                e.mem.set_u32(data + 0x50, sound2);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// 0068a8f0 — the recursive node walk that collects values.
// ---------------------------------------------------------------------------

/// One walk scenario's engine and call words. The lookups and the array stand
/// in as the original unit's own test stands them in: a looked-up object is the
/// word at +0x10 of the key, an object's entries are counted at +0 and listed
/// from +4, an entry's value is its word at +0x18, the array's elements live at
/// the base its +4 holds, and the node test (slot 0xc) answers the word at
/// +0x14. The scenarios keep the walk from recursing (see the file's header):
/// 0 a null node; 1 a node whose lookup answers nothing; 2 two entries, the
/// first without an object, the second with a new value; 3 a value already
/// collected; 4 a value not yet collected; 5 a node whose child count is zero.
fn walk_scenario(e: &mut Engine, scenario: u32) -> Vec<u32> {
    e.register_double(CAST_IF, |e, a| ret(e.mem.u32(a[1] + 0x10)));
    e.register_double(0x004d_7d50, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(0x004d_7d70, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
    e.register_double(0x0096_11e0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(0x0096_ae90, |e, a| {
        let value = e.mem.u32(a[2]);
        let base = e.mem.u32(a[0] + 4);
        e.mem.set_u32(base + 4 * a[1], value);
        Ret::default()
    });
    e.register_double(0x0043_b480, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(0x0043_b4a0, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
    e.register_double(AS_NODE, |e, a| ret(e.mem.u32(a[0] + 0x14)));

    let elements = e.mem.alloc(0x40);
    let list = e.mem.alloc(0x10);
    e.mem.set_u32(list + 4, elements);
    let count = e.mem.alloc(4);

    // A key (node or entry): the vtable, the lookup's answer at +0x10 and the
    // children word at +0x14.
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + AS_NODE_SLOT, AS_NODE);
    let key = |e: &mut Engine, found: u32, children: u32| {
        let k = e.mem.alloc(0x20);
        e.mem.set_u32(k, vtable);
        e.mem.set_u32(k + 0x10, found);
        e.mem.set_u32(k + 0x14, children);
        k
    };
    let item = |e: &mut Engine, value: u32| {
        let it = e.mem.alloc(0x20);
        e.mem.set_u32(it + 0x18, value);
        it
    };
    // An object whose entries are `entries`.
    let found_with = |e: &mut Engine, entries: &[u32]| {
        let found = e.mem.alloc(0x10);
        e.mem.set_u32(found, entries.len() as u32);
        for (k, entry) in entries.iter().enumerate() {
            e.mem.set_u32(found + 4 + 4 * k as u32, *entry);
        }
        found
    };

    let node = match scenario {
        0 => 0,
        1 => key(e, 0, 0),
        2 => {
            let entry0 = key(e, 0, 0);
            let value = item(e, 0x222);
            let entry1 = key(e, value, 0);
            let found = found_with(e, &[entry0, entry1]);
            key(e, found, 0)
        }
        3 => {
            e.mem.set_u32(count, 1);
            e.mem.set_u32(elements, 0x222);
            let value = item(e, 0x222);
            let entry1 = key(e, value, 0);
            let found = found_with(e, &[entry1]);
            key(e, found, 0)
        }
        4 => {
            e.mem.set_u32(count, 1);
            e.mem.set_u32(elements, 0x111);
            let value = item(e, 0x222);
            let entry1 = key(e, value, 0);
            let found = found_with(e, &[entry1]);
            key(e, found, 0)
        }
        _ => {
            // 5: a node with children to visit, but the child count answers 0.
            let children = e.mem.alloc(0x10);
            e.mem.set_u32(children, 0);
            key(e, 0, children)
        }
    };
    vec![0x0e00_0000, node, list, count]
}

#[test]
fn walk_collects_values_into_the_list() {
    Diff::new(entry!(0x0068_a8f0, target::fn_0068a8f0(Ptr, u32, u32, Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0065_3270,
            0x004d_7d50,
            0x004d_7d70,
            0x0096_11e0,
            0x0096_ae90,
            0x0043_b480,
            0x0043_b4a0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| walk_scenario(e, case.word(0)))
        .run()
        .assert_same();
}
