//! `TES`'s small members and the helpers around them (`engine_typed::game_update::tes_helpers`,
//! `00453850` to `00457050`) against their translations.
//!
//! The world: the globals' pages filled with `0x6b6b6b6b`, then the words each function reads set
//! from a seed; a `TES` of the pattern whose interior cell (+0x34), grid (+8) and cell arrays (+0x38,
//! +0x3c) come from the seed, with cells that have a 3D root or not, children nodes or null slots,
//! and the interior and water flags or not. The stand-ins fold their
//! words into a hash and count their calls. The pin test during reset changes the current interior.
//! The extra data getter `0041b9a0` (the cell's Havok world) goes by address and stands in.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::game_update::{tes_helpers, GAME_UPDATE};
use engine_typed::{crt, dispatch, draw, multibound, scene};

const PATTERN: u32 = 0x6b6b_6b6b;
/// The globals' pages.
const PAGES: &[(u32, u32)] = &[
    (0x0118_9000, 0x1000),
    (0x011c_3000, 0x4000),
    (0x011c_a000, 0x1000),
    (0x011d_e000, 0x1000),
    (0x011f_4000, 0x1000),
    (0x011f_6000, 0x1000),
    (0x011f_8000, 0x1000),
    (0x0126_7000, 0x1000),
    (0x0126_f000, 0x1000),
];
/// The globals read.
const SCALED_FRAME_SECONDS: u32 = 0x011d_ea30;
const LOCK_SKIP_VALUE: u32 = 0x011c_3ea8;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const LOADED_CELLS_VALUE: u32 = 0x011c_3c94;
const LISTED_CELLS_VALUE: u32 = 0x011c_3e3c;
const GRIDS_TO_LOAD_VALUE: u32 = 0x011c_63d0;
const DUMP_WORD: u32 = 0x011f_4500;
const FILE_FINDER: u32 = 0x011f_81dc;
const TOGGLE_VALUE: u32 = 0x011c_a2e0;
const STORE_VALUE: u32 = 0x0126_7c28;
const TES: u32 = 0x011d_ea10;
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
const WORLD_FLAG: u32 = 0x011c_3c0d;
const KIND_FLAGS: u32 = 0x011c_a08c;
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
const AUDIO: u32 = 0x011f_6d98;
const BORDER_TOGGLE_B: u32 = 0x011c_642d;

/// The reads the typed code makes in place: `TES::GetInteriorCell`, an integer setting's value, a
/// byte setting's address, the exterior world and its word reader.
const IN_PLACE: &[u32] = &[
    0x005f_36f0,
    0x0043_d4d0,
    0x0040_8d60,
    0x0045_1010,
    0x0055_9450,
];
/// The cell's Havok world in its extra data.
const CELL_HAVOK_WORLD: u32 = 0x0041_b9a0;

/// The callees that stand in, by index: stand-in `K` counts at `COUNTS + 4K` and answers
/// `ANSWERS + 4K`.
const STAND_INS: [u32; 9] = [
    0x00fd_f05c, // EnterCriticalSection
    0x0082_f1f0, // the leave
    VT_SLOT_8,
    0x0046_2290,
    0x00af_e0d0,
    0x0055_49d0,
    0x00c6_7430,
    0x0055_7990,
    CELL_HAVOK_WORLD,
];
const WATER_ROOT_SLOT: u32 = 0x011c_7c28;
const CELL_TOGGLE: u32 = 7;
const HAVOK_WORLD: u32 = 8;
/// The `.hkx` suffix the save appends.
const HKX_SUFFIX: u32 = 0x0101_7cec;
/// The grid's slot 8, registered here.
const VT_SLOT_8: u32 = 0x00ff_4008;

const CONTROL: u32 = 0x0300_0000;
const HASH: u32 = CONTROL;
const COUNTS: u32 = CONTROL + 0x100;
const ANSWERS: u32 = CONTROL + 0x200;
/// The children nodes made: their count, then their addresses.
const NODES: u32 = CONTROL + 0x400;

const SEEDS: &[u32] = &[0, 1, 2, 3, 4];
const ANSWER_WORDS: &[u32] = &[0, 1, 0x1234_5600, 0x0000_0101, 0xffff_ffff];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn stand_in<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let mut hash = e.mem.u32(HASH);
    for word in a {
        hash = hash.rotate_left(5) ^ word.wrapping_add(K);
    }
    e.mem.set_u32(HASH, hash);
    let count = COUNTS + 4 * K;
    let n = e.mem.u32(count);
    e.mem.set_u32(count, n + 1);
    ret(e.mem.u32(ANSWERS + 4 * K))
}

fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        e.mem.set_u32(at + i, PATTERN);
    }
    at
}

fn answer(e: &mut Engine, k: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * k, word);
}

/// The globals of the pattern, the stand-ins answering distinct words from `seed`.
fn world(e: &mut Engine, seed: u32) {
    for &(page, size) in PAGES {
        e.map(page, size);
        for i in (0..size).step_by(4) {
            e.mem.set_u32(page + i, PATTERN);
        }
    }
    const GRID_POINTER: u32 = 0x011f_95e8;
    e.map(GRID_POINTER, 4);
    e.mem.set_u32(GRID_POINTER, 0);
    e.map(CONTROL, 0x2000);
    e.mem.set_u32(LOCALE_CHANGED, 0);
    let exterior = e.mem.alloc(0x18);
    e.mem.set_u8(exterior + 0x16, (seed & 1) as u8);
    e.mem
        .set_u32(EXTERIOR_WORLD, if seed == 0 { 0 } else { exterior });
    macro_rules! register {
        ($($k:literal)*) => {$(e.register(STAND_INS[$k], stand_in::<$k>);)*};
    }
    // The cell's reference update for a flag (`005549d0`, 5) and the cells' toggle (`00557990`, 7)
    // run as themselves in a Diff: the cell references' family holds them. The loop test counts the
    // toggle in place.
    register!(0 1 2 3 4 6 8);
    for k in 0..STAND_INS.len() as u32 {
        answer(e, k, 0x5100_0000 + 0x100 * (seed & 0xff) + k);
    }
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&GAME_UPDATE)
            .family(&leaf::LEAVES)
            .family(&multibound::MULTIBOUND)
            .ignore_calls(IN_PLACE)
    }
}

/// A grid object whose slot 8 stands in.
fn grid_object(e: &mut Engine) -> u32 {
    let vtable = patterned(e, 0x10);
    e.mem.set_u32(vtable + 8, VT_SLOT_8);
    let grid = patterned(e, 0x20);
    e.mem.set_u32(grid, vtable);
    grid
}

/// A `TES` of the pattern with `interior` at +0x34 and a grid at +8.
fn tes(e: &mut Engine, interior: u32) -> u32 {
    let tes = patterned(e, 0x100);
    e.mem.set_u32(tes + 0x34, interior);
    let grid = grid_object(e);
    let slots = e.mem.alloc(4);
    e.mem.set_u32(grid + 0xc, 1);
    e.mem.set_u32(grid + 0x10, slots);
    e.mem.set_u32(tes + 8, grid);
    tes
}

#[test]
fn scaled_frame_seconds() {
    Diff::new(entry!(0x0045_3850, tes_helpers::scaled_frame_seconds() -> f32))
        .common()
        .inputs(&[Input::Of(&[
            0x3fc0_0000,
            0xbf80_0001,
            0x8000_0000,
            0x7f80_0001,
            0x0000_0001,
        ])])
        .setup(|e, case| {
            world(e, 0);
            e.mem.set_u32(SCALED_FRAME_SECONDS, case.word(0));
            vec![]
        })
        .allow_nan_payloads()
        .run()
        .assert_same();
}

#[test]
fn tes_lock_step() {
    Diff::new(entry!(0x0045_3860, tes_helpers::lock_step(Ptr, u8)))
        .common()
        .goes_by_address(&[0x0082_f1f0])
        .inputs(&[
            Input::Of(&[0, 1, 2, 0xffff_ffff, 0x101]),
            Input::Of(&[0, 1, 0x100, 0xff]),
        ])
        .setup(|e, case| {
            world(e, case.word(0));
            e.mem.set_u32(LOCK_SKIP_VALUE, case.word(0));
            vec![patterned(e, 0x10), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_lock_wrappers() {
    Diff::new(entry!(0x0045_38a0, tes_helpers::enter_lock(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(SEEDS), Input::Of(ANSWER_WORDS)])
        .setup(|e, case| {
            world(e, case.word(0));
            vec![patterned(e, 0x10 + 4 * case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0045_38e0,
        tes_helpers::enter_critical_section(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(SEEDS), Input::Of(ANSWER_WORDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0x10 + 4 * case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_38c0, tes_helpers::leave_lock(Ptr)))
        .common()
        .goes_by_address(&[0x0082_f1f0])
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            world(e, case.word(0));
            vec![patterned(e, 0x10 + 4 * case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_node_updates() {
    // The grid's side 0 keeps its walk out; the cell has no loaded data.
    Diff::new(entry!(0x0045_3900, tes_helpers::node_updates(Ptr)))
        .common()
        .ignore_calls(&[0x0084_e3a0])
        .goes_by_address(&[0x0054_97a0])
        .inputs(&[Input::Of(SEEDS), Input::Flag])
        .setup(|e, case| {
            world(e, case.word(0));
            e.mem.set_u8(BORDER_TOGGLE_B, case.word(0) as u8 & 1);
            let cell = if case.word(1) != 0 {
                let cell = patterned(e, 0xd0);
                e.mem.set_u32(cell + 0xc4, 0);
                cell
            } else {
                0
            };
            let tes = tes(e, cell);
            let grid = patterned(e, 0x20);
            e.mem.set_u32(grid + 0xc, 0);
            e.mem.set_u32(tes + 8, grid);
            vec![tes]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_grid_reset() {
    Diff::new(entry!(0x0045_3940, tes_helpers::grid_reset(Ptr)))
        .common()
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&dispatch::DISPATCH)
        .family(&scene::SCENE)
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 0x8000_0000])])
        .setup(|e, case| {
            world(e, case.word(0));
            e.mem.set_u32(DATA_HANDLER, case.word(1));
            vec![tes(e, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_setting_011c3c90() {
    Diff::new(entry!(0x0045_3980, tes_helpers::loaded_cells_count(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(ANSWER_WORDS)])
        .setup(|e, case| {
            world(e, 0);
            e.mem.set_u32(LOADED_CELLS_VALUE, case.word(0));
            vec![patterned(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_reset() {
    const PIN_COUNT: u32 = 0x80;
    const UNLOAD: usize = 3;
    const INTERIOR: u32 = 0x34;
    const INSIDE: u32 = 0x38;
    const OUTSIDE: u32 = 0x3c;
    const WORLD: u32 = 0x88;
    const SLOT: u32 = 4;
    const STATE: u32 = 0x26;
    const UNLOADED: u8 = 3;
    const OTHER: u32 = 0x0740_0000;
    const CELLS: &[[u32; 2]] = &[
        [0, 0],
        [0x0700_0000, 0x0700_0000],
        [0, 0x0710_0000],
        [0x0730_0000, 0],
        [0x0750_0000, 0x0760_0000],
    ];
    Diff::new(entry!(0x0045_39a0, tes_helpers::reset(Ptr, u8, u8)))
        .common()
        .family(&draw::DRAW)
        .family(&dispatch::DISPATCH)
        .family(&scene::SCENE)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::ai::AI)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0, 1, 0x200]),
            Input::Flag,
            Input::Of(&[0, 0x0123_4560]),
        ])
        .setup(|e, case| {
            let cells = CELLS[case.word(0) as usize];
            world(e, case.word(0));
            e.mem.set_u32(DATA_HANDLER, case.word(4));
            e.mem.set_u32(AUDIO, 0x0a00_0000 + case.word(0));
            let tes = tes(e, cells[0]);
            let inside = e.mem.alloc(SLOT);
            let outside = e.mem.alloc(SLOT);
            let cell = e.mem.alloc(PIN_COUNT + SLOT);
            e.mem.set_u32(cell + PIN_COUNT, 0);
            for inside_cell in [OTHER, cells[1]] {
                if inside_cell != 0 {
                    e.map(inside_cell + PIN_COUNT, SLOT);
                    e.mem.set_u32(inside_cell + PIN_COUNT, 0);
                }
            }
            e.mem.set_u8(cell + STATE, UNLOADED);
            e.mem.set_u32(outside, cell);
            e.mem
                .set_u32(inside, if case.word(3) == 0 { OTHER } else { cells[1] });
            e.mem.set_u32(LISTED_CELLS_VALUE, 1);
            e.mem.set_u32(LOADED_CELLS_VALUE, 1);
            e.mem.set_u32(tes + INSIDE, inside);
            e.mem.set_u32(tes + OUTSIDE, outside);
            e.mem.set_u32(tes + WORLD, 0);
            e.register_double(STAND_INS[UNLOAD], move |e, args| {
                if args[1] == cell {
                    e.mem.set_u32(tes + INTERIOR, cells[1]);
                }
                stand_in::<{ UNLOAD as u32 }>(e, args)
            });
            // `004539a0`'s list at +0x8c, empty.
            e.mem.set_u32(tes + 0x90, 0);
            vec![tes, case.word(1), case.word(2)]
        })
        .goes_by_address(&[0x0046_2290])
        .run()
        .assert_same();
}

#[test]
fn tes_strnicmp() {
    const PAIRS: &[(&[u8], &[u8])] = &[
        (b"Hello\0", b"hELLO world\0"),
        (b"abc\0", b"abd\0"),
        (b"abd\0", b"ABC\0"),
        (b"\0", b"x\0"),
    ];
    Diff::new(entry!(0x0045_64f0, tes_helpers::strnicmp(Ptr, Ptr, u32) -> i32))
        .common()
        .family(&crt::CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 2, 3, 5, 6, 0x7fff_ffff]),
        ])
        .setup(|e, case| {
            world(e, 0);
            let (first, second) = PAIRS[case.word(0) as usize];
            let a = e.mem.alloc(0x20);
            let b = e.mem.alloc(0x20);
            e.mem.write(a, first);
            e.mem.write(b, second);
            vec![a, b, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_word_011f4500() {
    Diff::new(entry!(0x0045_6510, tes_helpers::dump_word() -> u32))
        .common()
        .inputs(&[Input::Of(ANSWER_WORDS)])
        .setup(|e, case| {
            world(e, 0);
            e.mem.set_u32(DUMP_WORD, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_file_finder_exist() {
    Diff::new(entry!(
        0x0045_6a20,
        tes_helpers::file_finder_exist(u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 0x0712_3400, 1])])
    .setup(|e, case| {
        world(e, case.word(0));
        e.mem.set_u32(FILE_FINDER, case.word(1));
        let s = case.word(0);
        vec![0x100 + s, 0x200 + s, 0x300 + s, 0xffff_fff0 + s]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_cell_or_grid() {
    Diff::new(entry!(0x0045_6a60, tes_helpers::cell_or_grid_query(Ptr) -> u32))
        .common()
        .goes_by_address(&[0x0045_1010])
        .goes_by_address(&[0x0055_4910])
        .goes_by_address(&[0x0041_b9a0])
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 0xff]),
        ])
        .setup(|e, case| {
            world(e, case.word(0));
            e.mem.set_u8(TOGGLE_VALUE, case.word(2) as u8);
            world_owner(e, case.word(0), case.word(1));
            vec![e.mem.u32(TES)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_6aa0, tes_helpers::toggle_cell_setting(Ptr) -> u32))
        .common()
        .goes_by_address(&[0x0045_1010])
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 0xff]),
        ])
        .setup(|e, case| {
            world(e, case.word(0));
            e.mem.set_u8(TOGGLE_VALUE, case.word(2) as u8);
            world_owner(e, case.word(0), case.word(1));
            vec![e.mem.u32(TES)]
        })
        .goes_by_address(&[0x0055_49d0])
        .run()
        .assert_same();
}

/// `TES`'s instance with an interior cell (`kind` 1: exterior flags, 2: interior) or none, the
/// cell's Havok world and the exterior world from the seed.
fn world_owner(e: &mut Engine, seed: u32, kind: u32) {
    let cell = if kind == 0 {
        0
    } else {
        let cell = patterned(e, 0xd0);
        const LOADED_DATA: u32 = 0xc4;
        e.mem.set_u32(cell + LOADED_DATA, 0);
        // No references (their list's item and next): the update for a flag (`005549d0`) walks
        // them.
        const REFERENCES: u32 = 0xac;
        e.mem.set_u32(cell + REFERENCES, 0);
        e.mem.set_u32(cell + REFERENCES + 4, 0);
        e.mem
            .set_u8(cell + 0x24, if kind == 2 { 0x6b } else { 0x6a });
        cell
    };
    let tes = tes(e, cell);
    e.mem.set_u32(TES, tes);
    const WORLD_SIZE: u32 = 0x20;
    let worlds = [0, patterned(e, WORLD_SIZE)];
    answer(e, HAVOK_WORLD, worlds[(seed & 1) as usize]);
    e.mem
        .set_u32(EXTERIOR_WORLD, worlds[((seed >> 1) & 1) as usize]);
}

#[test]
fn tes_save_world() {
    Diff::new(entry!(0x0045_6b10, tes_helpers::save_world(Ptr, u32)))
        .common()
        // The path's copy and append (`00406d30`, `00406d50`) are the C runtime family's.
        .family(&crt::CRT)
        .goes_by_address(&[CELL_HAVOK_WORLD, 0x0045_1010])
        .goes_by_address(&[0x0045_1010])
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            world(e, case.word(0));
            world_owner(e, case.word(0), case.word(1));
            if !e.mem.is_mapped(HKX_SUFFIX) {
                e.map(HKX_SUFFIX & !0xfff, 0x1000);
            }
            e.mem.set_cstr(HKX_SUFFIX, b".hkx");
            let name = if case.word(2) != 0 {
                let name = e.mem.alloc(0x20);
                e.mem.set_cstr(name, b"meshes\\havok\\world");
                name
            } else {
                0
            };
            vec![patterned(e, 0x10), name]
        })
        .goes_by_address(&[0x00c6_7430])
        .run()
        .assert_same();
}

#[test]
fn tes_toggle_world() {
    Diff::new(entry!(0x0045_6be0, tes_helpers::toggle_world(Ptr)))
        .common()
        .goes_by_address(&[CELL_HAVOK_WORLD, 0x0045_1010])
        .goes_by_address(&[0x0045_1010])
        .inputs(&[
            Input::Of(SEEDS),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 0x80]),
        ])
        .setup(|e, case| {
            world(e, case.word(0));
            world_owner(e, case.word(0), case.word(1));
            e.mem.set_u8(WORLD_FLAG, case.word(2) as u8);
            vec![patterned(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_byte_setters() {
    Diff::new(entry!(0x0045_6c80, tes_helpers::set_world_flag(u8)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x7f, 0x1_00ff])])
        .setup(|e, case| {
            world(e, 0);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_6c90, tes_helpers::set_ragdoll_byte(u8)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0x7f, 0x1_00ff])])
        .setup(|e, case| {
            world(e, 0);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    // The stored setting's value lies at +4, beside the pattern.
    let mut e = Engine::new();
    world(&mut e, 0);
    e.call(0x0045_6c90, &args![0x12u32]);
    assert_eq!(e.mem.u32(STORE_VALUE), 0x6b6b_6b12);
}

#[test]
fn tes_set_byte_60() {
    Diff::new(entry!(0x0045_6cb0, tes_helpers::set_byte_60(Ptr, u8)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 0xff]),
            Input::Of(&[0, 1, 0x1ff]),
            Input::Of(&[0, 0x0123_4560]),
            Input::Of(&[0, 0x0700_0000]),
        ])
        .setup(|e, case| {
            world(e, case.word(0));
            e.mem.set_u32(DATA_HANDLER, case.word(2));
            let tes = tes(e, case.word(3));
            e.mem.set_u8(tes + 0x60, case.word(0) as u8);
            vec![tes, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The loop bounds of `00456d00` per seed: the cells at +0x38 (signed), at +0x3c (signed) and the
/// grid's side.
const SHOW_BOUNDS: &[(u32, u32, u32)] = &[
    (0, 0, 0),
    (1, 2, 1),
    (3, 3, 2),
    (2, 1, 3),
    (0xffff_ffff, 0xffff_fffe, 2),
];
const KINDS: &[u32] = &[0xffff_ffff, 0, 2, 5, 6, 7, 8, 9, 0xb, 0x20, 0x21];

/// A cell for `00456d00`: with a 3D root (seeded by `n`) whose children are nodes or null, or
/// without loaded data; flags with the water bit or not.
fn show_cell(e: &mut Engine, n: u32) -> u32 {
    let cell = patterned(e, 0xd0);
    e.mem
        .set_u8(cell + 0x24, if n % 3 == 0 { 0x6b } else { 0x69 });
    if n % 4 == 3 {
        e.mem.set_u32(cell + 0xc4, 0);
        return cell;
    }
    let loaded = patterned(e, 0x10);
    let root = patterned(e, 0xa8);
    e.mem.set_u32(loaded, root);
    e.mem.set_u32(cell + 0xc4, loaded);
    let children = patterned(e, 4 * 0x22);
    e.mem.set_u32(root + 0x9c + 4, children);
    for i in 0..0x22 {
        let child = if (i + n) % 5 == 4 {
            0
        } else {
            // Child 7, whose children the cells' toggle (`00557990`) walks: a node with none (its
            // count at +0xa6, 0065893a).
            const TOGGLED: u32 = 7;
            const NODE_SIZE: u32 = 0xa8;
            const CHILD_COUNT: u32 = 0xa6;
            let node = if i == TOGGLED {
                let node = patterned(e, NODE_SIZE);
                e.mem.set_u16(node + CHILD_COUNT, 0);
                node
            } else {
                patterned(e, 0x40)
            };
            let made = e.mem.u32(NODES);
            e.mem.set_u32(NODES + 4 + 4 * made, node);
            e.mem.set_u32(NODES, made + 1);
            node
        };
        e.mem.set_u32(children + 4 * i, child);
    }
    cell
}

/// An array of `count` cells, every third null.
fn show_cells(e: &mut Engine, count: u32, from: u32) -> u32 {
    let array = patterned(e, 4 * count.max(1));
    for i in 0..count {
        let cell = if i % 3 == 1 {
            0
        } else {
            show_cell(e, from + i)
        };
        e.mem.set_u32(array + 4 * i, cell);
    }
    array
}

fn show_world(e: &mut Engine, seed: u32, interior: u32) -> u32 {
    world(e, seed);
    let (n, m, g) = SHOW_BOUNDS[seed as usize];
    let cell = match interior {
        0 => 0,
        _ => show_cell(e, seed + interior),
    };
    let tes = tes(e, cell);
    e.mem.set_u32(TES, tes);
    e.mem.set_u32(LISTED_CELLS_VALUE, n);
    e.mem.set_u32(LOADED_CELLS_VALUE, m);
    e.mem.set_u32(GRIDS_TO_LOAD_VALUE, g);
    let cells_38 = show_cells(e, (n as i32).max(0) as u32, 10);
    let cells_3c = show_cells(e, (m as i32).max(0) as u32, 20);
    e.mem.set_u32(tes + 0x38, cells_38);
    e.mem.set_u32(tes + 0x3c, cells_3c);
    let grid = patterned(e, 0x20);
    e.mem.set_u32(grid + 0xc, g);
    let slots = show_cells(e, g * g, 30);
    e.mem.set_u32(grid + 0x10, slots);
    e.mem.set_u32(tes + 8, grid);
    let water = patterned(e, 0x40);
    e.map(WATER_ROOT_SLOT, 4);
    e.mem.set_u32(WATER_ROOT_SLOT, water);
    e.mem.set_u32(KIND_FLAGS, 0x0f0f_0f0f ^ seed);
    tes
}

#[test]
fn tes_show_kind() {
    Diff::new(entry!(
        0x0045_6d00,
        tes_helpers::show_kind(Ptr, i32, u8, u8)
    ))
    .common()
    .family(&dispatch::DISPATCH)
    .family(&scene::SCENE)
    .goes_by_address(&[0x004e_7ff0])
    .goes_by_address(&[0x0055_7990])
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(&[0, 1, 2]),
        Input::Of(KINDS),
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[0, 1, 0x200]),
    ])
    .setup(|e, case| {
        let tes = show_world(e, case.word(0), case.word(1));
        vec![tes, case.word(2), case.word(3), case.word(4)]
    })
    .max_cases(2000)
    .run()
    .assert_same();
}

/// The cells' toggle runs once for each filled cell of the interior and +0x38 when the kind is 0 to
/// 8 (none of +0x38 with `everything`), and the node hide once for each of those with a child, then
/// for each filled cell of +0x3c or the grid with a child when the kind is not 6.
#[test]
fn tes_show_kind_reaches_every_loop() {
    let mut reached = [0; 2];
    for seed in SEEDS {
        for interior in [0, 1, 2] {
            for kind in [0u32, 1, 6, 8, 9] {
                for everything in [0u32, 1] {
                    let mut e = Engine::new();
                    let tes = show_world(&mut e, *seed, interior);
                    e.register(STAND_INS[CELL_TOGGLE as usize], stand_in::<CELL_TOGGLE>);
                    e.call(0x0045_6d00, &args![tes, kind, 1u32, everything]);
                    let toggles = e.mem.u32(COUNTS + 4 * CELL_TOGGLE);
                    let made = e.mem.u32(NODES);
                    let shown = (0..made)
                        .filter(|i| {
                            let node = e.mem.u32(NODES + 4 + 4 * i);
                            e.mem.u32(node + 0x30) != PATTERN
                        })
                        .count();
                    let (n, m, g) = SHOW_BOUNDS[*seed as usize];
                    let signed = |count: u32| (count as i32).max(0) as u32;
                    // The filled cells of an array made from `from` and whether each has a child of
                    // `kind` (the rules of `show_cell` and `show_cells`).
                    let cells = |count: u32, from: u32| {
                        (0..count)
                            .filter(|i| i % 3 != 1)
                            .map(|i| from + i)
                            .collect::<Vec<_>>()
                    };
                    let has_child = |c: u32| c % 4 != 3 && (kind + c) % 5 != 4;
                    let mut first = cells(if everything != 0 { 0 } else { signed(n) }, 10);
                    if interior != 0 {
                        first.push(seed + interior);
                    }
                    let runs_first = kind <= 8 && (everything != 0 || n as i32 >= 0);
                    if !runs_first {
                        first.clear();
                    }
                    let mut later = if everything != 0 {
                        cells(g * g, 30)
                    } else {
                        cells(signed(m), 20)
                    };
                    if kind > 8 || kind == 6 {
                        later.clear();
                    }
                    let at =
                        format!("seed {seed}, interior {interior}, kind {kind}, all {everything}");
                    assert_eq!(toggles as usize, first.len(), "{at}");
                    let expected = first
                        .iter()
                        .chain(&later)
                        .filter(|c| has_child(**c))
                        .count();
                    assert_eq!(shown, expected, "{at}");
                    reached[usize::from(!later.is_empty())] += 1;
                }
            }
        }
    }
    // Both the walks after the first ran and were left out.
    assert!(reached.iter().all(|&r| r > 0), "{reached:?}");
}

#[test]
fn tes_set_kind_flag() {
    Diff::new(entry!(0x0045_7000, tes_helpers::set_kind_flag(u32, u8)))
        .common()
        .inputs(&[
            Input::Of(&[0, 5, 31, 32, 0xff, 0x8000_0001]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0, 0xffff_ffff, 0x1234_5678]),
        ])
        .setup(|e, case| {
            world(e, 0);
            e.mem.set_u32(KIND_FLAGS, case.word(2));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_grid_cell() {
    Diff::new(entry!(0x0045_7050, tes_helpers::grid_cell(Ptr, u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 2, 3, 0xffff_ffff])])
        .setup(|e, case| {
            world(e, 0);
            let tes = tes(e, 0);
            let grid = patterned(e, 0x20);
            e.mem.set_u32(grid + 0xc, 3);
            e.mem.set_u32(grid + 0x10, 0x0710_0000);
            e.mem.set_u32(tes + 8, grid);
            vec![tes, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn world_toggle_writes_one_byte() {
    const WORLD_SIZE: u32 = 0x20;
    Diff::new(entry!(0x0045_4380, tes_helpers::set_world_toggle(u32, u8)))
        .common()
        .inputs(&[Input::Of(ANSWER_WORDS)])
        .setup(|e, case| vec![patterned(e, WORLD_SIZE), case.word(0)])
        .run()
        .assert_same();
}
