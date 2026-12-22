//! The pick of the reference under the crosshair, the memory manager's levels, the maps of forms
//! to reconstruct, the script profiler's list, and the draining of the main thread's task queues.
use super::answers::*;
use super::world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::AbiFn;
use engine_typed::main_unit::activate_pick::{self, InterfaceManager, PlayerCharacter};
use engine_typed::main_unit::task_pump::{self, BSPackedTaskQueue, TaskQueueInterface};
use engine_typed::main_unit::{
    app_memory, debug_text_texture, reconstruct_maps, script_profiler, script_task, MAIN,
};

const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;

// ---- The pick ----------------------------------------------------------------------------------

/// The callees of the pick outside the family: stand-ins where a case needs an answer, else the
/// translations on the case's memory.
const PICK_CALLEES: &[u32] = &[
    0x0040_1170,
    0x0043_b4f0,
    0x0043_f8d0,
    0x0045_bb20,
    0x004f_1540,
    0x008c_71b0,
    0x0096_8670,
    0x00a0_9030,
    0x0040_3e20,
    0x0040_8d60,
    0x0045_43c0,
    0x0040_ebd0,
    0x0043_9e90,
    0x0063_c8a0,
    0x0043_9f50,
    0x0045_70d0,
    0x0045_71c0,
    0x0045_8b50,
    0x004a_39f0,
    0x004a_3a20,
    0x0056_7400,
    0x0044_edb0,
    0x0047_c860,
    0x0048_1f30,
    0x0052_4ac0,
    0x0052_4d10,
    0x0050_0940,
    0x0059_ce80,
    0x0056_f930,
    0x0070_23a0,
    0x008d_6f30,
    0x0093_06d0,
    0x0093_1d70,
    0x0093_1ed0,
    0x00e9_8f20,
    0x00e9_8fa0,
];

/// What the pick finds, and how it looks for it.
#[derive(Clone, Copy, PartialEq)]
struct Pick {
    /// The menu test ends it, no menu at all, the fallback menu, or the menu.
    menu: u32,
    /// Which of the three settings turns the plain pick on; 3 for the view caster.
    setting: u32,
    /// The plain pick: hits nothing, the player and then a reference, only the player, a
    /// reference. The view caster: not made and no controller, not made but a controller, made, or
    /// made in the player's own world.
    found: u32,
    /// The base form's type of the reference the view caster found; 0 finds none.
    form_type: u32,
}

fn pick_world(e: &mut Engine, pick: Pick, floats_in: [f32; 4], flags: u32) -> u32 {
    world(e);
    // The getters `world` stands in for answer as the game's: a setting's value, a word of theirs.
    for setting in [0x0040_8d60, 0x0040_3e20] {
        e.register_double(setting, |_, a| ret(a[0] + 4));
    }
    e.register_double(0x0044_edb0, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register_double(0x008d_6f30, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    stand_ins(e, PICK_STAND_INS, 0);
    let [distance, scale, looking, angle] = floats_in;
    let manager = block(e, 0x580, &[]);
    let caster = block(e, 0x40, &[0x11, 0x22, 0x5151]);
    e.mem.set_u32(manager + 0x13c, caster);
    e.mem.set_u32(manager + 0x18, 180);

    let player = floats(e, 0xe50);
    e.mem.set_u32(PLAYER, player);
    e.mem.set_u32(TES, 0x0301_7e50);
    e.mem.set_u8(player + 0x75e, (flags & 1) as u8);
    e.mem.set_u32(0x011e_07d0, flags >> 1 & 1);
    stand_ins(e, &[0x0052_4d10], 0xface_0000 | (flags >> 2 & 1));
    let eye = block(e, 0xc, &[0x4348_1c5b, 0xc2f6_e979, 0x4210_9043]);
    vtable(e, player, 1, &[(0x1f4, eye), (0x2bc, 0)]);
    floats_in_turn(e, slot_address(1, 0x2bc), &[f64::from(angle)]);
    floats_in_turn(e, 0x0056_7400, &[f64::from(scale)]);
    floats_in_turn(e, 0x0093_1d70, &[f64::from(looking)]);

    stand_ins(e, &[0x0070_23a0], u32::from(pick.menu == 0));
    stand_ins(
        e,
        &[0x00a0_9030],
        if pick.menu == 3 { 0x0301_1111 } else { 0 },
    );
    stand_ins(
        e,
        &[0x0076_bfe0],
        if pick.menu == 2 { 0x0301_2222 } else { 0 },
    );
    for (k, setting) in [0x011d_8afc_u32, 0x011c_a3ec, 0x011c_a394]
        .into_iter()
        .enumerate()
    {
        let on = u32::from(pick.setting == k as u32);
        e.mem.set_u32(setting + 4, 0x6b6b_6b00 | on);
    }
    e.mem.set_u32(0x011d_8b78 + 4, 0x4123_4567);

    let base = block(e, 0x40, &[]);
    e.mem.set_u8(base + 4, pick.form_type as u8);
    let reference = block(e, 0x40, &[]);
    e.mem.set_u32(reference + 0x20, base);

    // The plain pick's results.
    let item = block(e, 0x10, &[0x0301_3333]);
    let results = block(e, 0x20, &[]);
    e.mem
        .set_u32(results + 0x10, if pick.found == 2 { 1 } else { 2 });
    stand_ins(e, &[0x0050_0940], results);
    stand_ins(e, &[0x0096_8670], item);
    stand_ins(e, &[0x0045_71c0], u32::from(pick.found != 0));
    let hits: &[u32] = match pick.found {
        1 => &[player, reference],
        2 => &[player],
        _ => &[reference],
    };
    if pick.setting < 3 {
        in_turn(e, 0x0056_f930, hits);
    } else {
        stand_ins(e, &[0x0056_f930], (flags >> 3 & 1) * 0x0301_4444);
        stand_ins(e, &[0x0045_70d0], flags >> 4 & 1);
    }
    floats_in_turn(e, 0x0047_c860, &[f64::from(distance)]);

    // The view caster's.
    stand_ins(e, &[0x004f_1540], u32::from(pick.found > 1));
    let controller = block(e, 0x600, &[]);
    e.mem.set_u32(controller + 0x594, flags & 1);
    stand_ins(
        e,
        &[0x0093_06d0],
        if pick.found == 1 { controller } else { 0 },
    );
    writes(e, 0x0043_b4f0, 1, &[0x0777_1234], 0);
    let handle = block(e, 8, &[0x0777_4321]);
    stand_ins(e, &[0x0043_b4f0], handle);
    stand_ins(e, &[0x0093_1ed0], handle);
    stand_ins(
        e,
        &[0x004a_3a20],
        if flags & 2 != 0 { 0x5151 } else { 0x7373 },
    );
    e.mem
        .set_u32(player + 0x40, if flags & 4 != 0 { 0x0301_5555 } else { 0 });
    stand_ins(e, &[0x0045_43c0], 0x0301_6666);
    stand_ins(
        e,
        &[0x0062_1440],
        if pick.found == 3 {
            0x0301_6666
        } else {
            0x0301_7777
        },
    );
    let seen = if pick.form_type == 0 { 0 } else { reference };
    writes(e, 0x0063_1d60, 4, &[distance.to_bits()], seen);
    stand_ins(e, &[0x0048_1f30], u32::from(pick.form_type == 0x29));
    e.register_double(0x0040_ebd0, |_, a| {
        ret_f(f64::from(f32::from_bits(a[0]).min(f32::from_bits(a[1]))))
    });
    manager
}

/// Those that answer 0 unless a case says otherwise.
const PICK_STAND_INS: &[u32] = &[
    0x004f_1540,
    0x0096_8670,
    0x00a0_9030,
    0x0045_43c0,
    0x0040_ebd0,
    0x0045_70d0,
    0x0045_71c0,
    0x004a_39f0,
    0x004a_3a20,
    0x0059_ce80,
    0x00e9_8f20,
    0x00e9_8fa0,
    0x0062_1440,
    0x0063_1ab0,
    0x0063_1c50,
    0x0063_1ca0,
    0x0077_5a00,
];

/// What several of these tests set up alike.
trait MainDiff {
    fn pick(
        self,
        inputs: &[Input],
        case: impl Fn(&engine_core::typed::diff::Case) -> Pick + 'static,
    ) -> Diff;

    /// A map's destructor: its values (one of them null) are deleted, then the base's destructor runs.
    fn map_destructor(self, base_destructor: u32) -> Diff;

    fn frame_drain(self) -> Diff;
}

impl MainDiff for Diff {
    fn pick(
        self,
        inputs: &[Input],
        case: impl Fn(&engine_core::typed::diff::Case) -> Pick + 'static,
    ) -> Diff {
        self.family(&MAIN)
            .family(&leaf::LEAVES)
            .goes_by_address(PICK_CALLEES)
            .control_words(ROUNDING_BY_THREAD)
            .max_cases(96)
            .float_sweep(24)
            .inputs(inputs)
            .setup(move |e, c| {
                let floats = [c.f32(3), c.f32(4), c.f32(5), c.f32(6)];
                vec![pick_world(e, case(c), floats, c.word(2))]
            })
    }

    fn map_destructor(self, base_destructor: u32) -> Diff {
        self.family_with_doubles(&MAIN)
            .family(&leaf::LEAVES)
            .goes_by_address(&[0x004b_9ba0, 0x006b_7f20, 0x0084_4600])
            .inputs(&[Input::Of(&[3, 0, 1, 2])])
            .setup(move |e, c| {
                world(e);
                stand_ins(e, &[base_destructor], 0);
                let count = c.word(0);
                stand_ins(e, &[0x004b_9ba0], count);
                let value = block(e, 0x10, &[]);
                vtable(e, value, 4, &[(0, 0)]);
                // Steps down to 0; the second value is null.
                e.register_double(0x006b_7f20, move |e, a| {
                    let position = e.mem.u32(a[1]);
                    e.mem.set_u32(a[1], position - 1);
                    e.mem.set_u32(a[2], 0x0301_0000 + position);
                    e.mem.set_u32(a[3], if position == 2 { 0 } else { value });
                    ret(0)
                });
                vec![block(e, 0x20, &[])]
            })
    }

    fn frame_drain(self) -> Diff {
        self.family(&MAIN)
            .family(&leaf::LEAVES)
            .goes_by_address(&[0x0040_fc90])
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 5, 0x8000_0000])])
            .setup(|e, c| {
                world(e);
                stand_ins(e, &[0x0040_fc90], 0x1a2b);
                let first = task_queue(e, 5, POPS[c.word(0) as usize], c.word(1));
                let second = task_queue(e, 6, POPS[2 - c.word(0) as usize], c.word(1));
                vec![block(e, 0x10, &[first, second])]
            })
    }
}

/// The player's scale and the two angles.
const PICK_FLOATS: [Input; 3] = [
    Input::F32Swept(0x3f87_ae15),
    Input::F32Swept(0x3e9d_70a5),
    Input::F32Swept(0xbfc9_0fdb),
];

#[test]
fn pick_needs_a_menu() {
    Diff::new(entry!(
        0x0070_bc20,
        activate_pick::fn_0070bc20(Ptr<InterfaceManager>)
    ))
    .pick(
        &[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0]),
            Input::Of(&[0, 2, 4, 6]),
            Input::F32Swept(0x4310_9043),
            PICK_FLOATS[0],
            PICK_FLOATS[1],
            PICK_FLOATS[2],
        ],
        |c| Pick {
            menu: c.word(0),
            setting: 0,
            found: 3,
            form_type: 0x18,
        },
    )
    .run()
    .assert_same();
}

#[test]
fn plain_pick_skips_the_player() {
    Diff::new(entry!(
        0x0070_bc20,
        activate_pick::fn_0070bc20(Ptr<InterfaceManager>)
    ))
    .pick(
        &[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 3, 5, 6]),
            // Within the pick distance; the sweep adds longer ones and NaNs.
            Input::F32Swept(0x4310_9043),
            PICK_FLOATS[0],
            PICK_FLOATS[1],
            PICK_FLOATS[2],
        ],
        |c| Pick {
            menu: 3,
            setting: c.word(0),
            found: c.word(1),
            form_type: 0x18,
        },
    )
    .run()
    .assert_same();
}

#[test]
fn view_caster_pick_by_form_type() {
    Diff::new(entry!(
        0x0070_bc20,
        activate_pick::fn_0070bc20(Ptr<InterfaceManager>)
    ))
    .pick(
        &[
            Input::Of(&[2, 0, 1, 3]),
            Input::Of(&[0x18, 0, 0x15, 0x1b, 0x1c, 0x2a, 0x2b, 0x29]),
            Input::Of(&[4, 0x1c, 0x17, 0x1f, 0x0d, 0]),
            Input::F32Swept(0x4310_9043),
            PICK_FLOATS[0],
            PICK_FLOATS[1],
            PICK_FLOATS[2],
        ],
        |c| Pick {
            menu: 3,
            setting: 3,
            found: c.word(0),
            form_type: c.word(1),
        },
    )
    .run()
    .assert_same();
}

#[test]
fn shoulder_offset_and_pick_handle() {
    Diff::new(entry!(
        0x0070_c410,
        activate_pick::fn_0070c410(Ptr<PlayerCharacter>, Ptr) -> Ptr
    ))
    .family(&MAIN)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        vec![floats(e, 0xe50), block(e, 0x10, &[])]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0070_c440, activate_pick::fn_0070c440(Ptr, Ptr) -> Ptr))
        .family(&MAIN)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b4f0, 0x008c_71b0])
        .inputs(&[Input::Of(&[0, 0x0301_8888])])
        .setup(|e, c| {
            world(e);
            e.register_double(0x0043_b4f0, |e, a| {
                e.mem.set_u32(a[1], 0x0777_4321);
                ret(a[1])
            });
            let controller = block(e, 0x600, &[]);
            e.mem.set_u32(controller + 0x594, c.word(0));
            vec![controller, block(e, 0x10, &[])]
        })
        .run()
        .assert_same();
}

// ---- The memory manager ------------------------------------------------------------------------

const MEMORY_CALLEES: &[u32] = &[
    0x0040_fba0,
    0x0040_fc90,
    0x0040_fca0,
    0x0044_edb0,
    0x0065_0a30,
    0x0065_2110,
    0x0065_2130,
    0x0065_2160,
    0x0065_2190,
    0x0045_2490,
    0x0045_39a0,
    0x0045_3a80,
    0x0052_9ea0,
    0x0078_d200,
    0x0086_8d70,
    0x0086_9190,
    0x00c4_59d0,
];

/// Every level, on the thread the main object names and on another. The second word chooses how
/// far the level's own checks go.
#[test]
fn memory_is_freed_level_by_level() {
    Diff::new(entry!(0x0086_6a90, app_memory::fn_00866a90(Ptr, u32, u32, Ptr) -> u32))
        .family_with_doubles(&MAIN)
        .family(&leaf::LEAVES)
        .goes_by_address(MEMORY_CALLEES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, u32::MAX]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4, 5]),
        ])
        .setup(|e, c| {
            world(e);
            stand_ins(e, MEMORY_CALLEES, 0);
            stand_ins(e, &[0x0086_6dc0, 0x0086_6de0, 0x00aa_5c80, 0x00aa_7030], 0);
            stand_ins(e, &[0x0086_6d10], 0x0301_9999);
            let depth = c.word(2);
            let thread = 0x0000_1a2b;
            stand_ins(e, &[0x0040_fc90], thread);
            let owner = if c.word(1) != 0 { thread } else { 0x77 };
            stand_ins(e, &[0x0044_edb0], owner);
            // Level 2: the cache, whether it is ready, the lock, and its depth.
            stand_ins(e, &[0x0065_2110], if depth > 0 { 0x0301_aaaa } else { 0 });
            stand_ins(e, &[0x0052_9ea0], 0xface_0000 | u32::from(depth > 1));
            stand_ins(e, &[0x0065_2160], 0xface_0000 | u32::from(depth > 2));
            stand_ins(e, &[0x0065_2130], if depth == 4 { 2 } else { 1 });
            // Levels 4 and 5: the lock of the garbage, and whether a cell was unloaded.
            stand_ins(e, &[0x0078_d200], 0xface_0000 | (depth & 1));
            stand_ins(e, &[0x0045_3a80], 0xface_0000 | (depth >> 1 & 1));
            // Levels 7 and 8: whose the two semaphores are, and the rounds so far.
            in_turn(
                e,
                0x0086_6da0,
                &[
                    if depth & 1 != 0 { thread } else { 5 },
                    if depth & 2 != 0 { thread } else { 5 },
                ],
            );
            let rounds = [0, 0x3a97, 0x3a98, 0x3a99, u32::MAX, 3][depth as usize];
            e.mem.set_u32(0x011d_e70c, rounds);
            e.mem.set_u32(0x011d_ea0c, 0x0301_bbbb);
            e.mem.set_u32(TES, 0x0301_cccc);
            e.mem.set_u32(0x0120_2d98, 0x0301_dddd);
            let manager = block(e, 0x140, &[]);
            let flag = block(e, 4, &[]);
            vec![manager, 0x5a5a, c.word(0), flag]
        })
        .run()
        .assert_same();
}

// ---- The debug text's texture ------------------------------------------------------------------

#[test]
fn menu_textures_by_path() {
    Diff::new(
        entry!(0x0071_dca0, debug_text_texture::debug_text_texture_is_menu_texture(Ptr, u32) -> u8),
    )
    .family(&MAIN)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0043_b1b0, 0x00ec_7690, 0x00ec_7ec0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        world(e);
        e.mem.write(0x0106_fe88, b"\\menus\0");
        let path: &[u8] = match c.word(0) {
            2 => b"",
            3 => b"textures\\MENUS\\a.dds\0",
            4 => b"\\menus\0",
            5 => b"a\\b\\cd\\menu\0",
            _ => b"plain.dds\0",
        };
        let name = e.mem.alloc(0x40);
        e.mem.write(name, path);
        // The search and the comparison of the C runtime, on the guest's bytes.
        e.register_double(0x00ec_7690, |e, a| {
            let mut at = a[0];
            loop {
                match e.mem.u8(at) {
                    0 => return ret(0),
                    b if u32::from(b) == a[1] => return ret(at),
                    _ => at += 1,
                }
            }
        });
        e.register_double(0x00ec_7ec0, |e, a| {
            for k in 0..a[2] {
                let (x, y) = (e.mem.u8(a[0] + k), e.mem.u8(a[1] + k));
                if !x.eq_ignore_ascii_case(&y) {
                    return ret(if x < y { u32::MAX } else { 1 });
                }
            }
            ret(0)
        });
        stand_ins(e, &[0x0043_b1b0], if c.word(0) == 1 { 0 } else { name });
        let texture = block(e, 0x10, &[]);
        vtable(e, texture, 2, &[(0x9c, 0x0301_abab)]);
        vec![0x6b6b_6b6b, if c.word(0) == 0 { 0 } else { texture }]
    })
    .run()
    .assert_same();
}

// ---- The maps of forms to reconstruct ----------------------------------------------------------

#[test]
fn forms_to_reconstruct_by_kind() {
    Diff::new(entry!(
        0x0084_1250,
        reconstruct_maps::bgs_reconstruct_forms_map_add_form(Ptr, u32, u32, u32)
    ))
    .family(&MAIN)
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0040_1170,
        0x004b_0680,
        0x0056_5450,
        0x0084_4310,
        0x0096_a2d0,
    ])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 0xface_0100, 0xface_0101]),
        Input::Of(&[0, 0xface_0101]),
        Input::Of(&[0x43, 0x42]),
        Input::Of(&[0, 1, 2, 4, 6, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        world(e);
        stand_ins(e, &[0x0084_4310], 0);
        e.register_double(0x0096_a2d0, |e, a| {
            e.mem.set_u32(a[0], 0x51);
            ret(a[0])
        });
        e.register_double(0x004b_0680, |e, a| {
            e.mem.set_u32(a[0], a[1] ^ 0x1357);
            e.mem.set_u32(a[0] + 4, a[2].wrapping_add(0x2468));
            ret(a[0])
        });
        stand_ins(e, &[0x0056_5450], c.word(2));
        let form = block(e, 0x40, &[]);
        e.mem.set_u32(form + 0xc, 0x0301_0c0c);
        e.mem.set_u8(form + 4, c.word(3) as u8);
        vtable(e, form, 3, &[(0xf0, c.word(1))]);
        let map = block(e, 0x40, &[]);
        e.mem.set_u32(map + 0x10, c.word(4));
        e.mem.set_u32(map + 0x14, c.word(4));
        vec![map, c.word(0) * form, 0x0301_0d0d, 0x7a7a_0001]
    })
    .run()
    .assert_same();
}

#[test]
fn maps_of_forms_delete_their_values() {
    Diff::new(entry!(0x0084_13a0, reconstruct_maps::fn_008413a0(Ptr)))
        .map_destructor(0x0084_4600)
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_1720, reconstruct_maps::fn_00841720(Ptr)))
        .map_destructor(0x0084_47e0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_1a60, reconstruct_maps::fn_00841a60(Ptr)))
        .map_destructor(0x0084_48e0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_1f00, reconstruct_maps::fn_00841f00(Ptr)))
        .map_destructor(0x0084_49e0)
        .run()
        .assert_same();
}

// ---- The script profiler -----------------------------------------------------------------------

#[test]
fn profiler_list_frees_every_node() {
    Diff::new(entry!(
        0x004e_d900,
        script_profiler::ni_t_pointer_list_base_remove_all(Ptr)
    ))
    .family(&MAIN)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x004a_49e0])
    .inputs(&[Input::Of(&[3, 0, 1])])
    .setup(|e, c| {
        world(e);
        // A freed node's link is gone.
        e.register_double(0x004a_49e0, |e, a| {
            e.mem.set_u32(a[1], 0xdddd_dddd);
            ret(0)
        });
        let mut head = 0;
        for k in 0..c.word(0) {
            head = block(e, 0xc, &[head, 0, 0x0301_0000 + k]);
        }
        vec![block(e, 0x10, &[head, 0x0301_eeee, c.word(0)])]
    })
    .run()
    .assert_same();
}

// ---- The task queues ---------------------------------------------------------------------------

/// A queue whose pop answers `pops` in turn, writing the task's tag, and whose count of open inputs
/// drops with each pop.
fn task_queue(e: &mut Engine, kind: u32, pops: &'static [u32], inputs: u32) -> u32 {
    let queue = block(e, 0x28, &[]);
    vtable(e, queue, kind, &[(0x10, 0)]);
    e.mem.set_u32(queue + 0x14, inputs);
    let unpack = slot_address(kind, 0x20);
    e.mem.set_u32(queue + 0x20, unpack);
    e.register_double(unpack, |e, a| ret(e.mem.u32(a[0])));
    let mut next = 0;
    e.register_double(slot_address(kind, 0x10), move |e, a| {
        let open = e.mem.u32(a[0] + 0x14);
        if open as i32 > 0 {
            e.mem.set_u32(a[0] + 0x14, open - 1);
        }
        let popped = pops[next];
        next = (next + 1).min(pops.len() - 1);
        e.mem.set_u32(a[1], 0x20 + next as u32);
        ret(popped)
    });
    queue
}

const POPS: [&[u32]; 3] = [&[0xface_0100], &[0xface_0001, 1, 0], &[1, 0, 0, 0x101, 0]];

#[test]
fn draining_a_task_queue() {
    Diff::new(entry!(
        0x0087_a7d0,
        task_pump::fn_0087a7d0(Ptr<BSPackedTaskQueue>) -> u8
    ))
    .family(&MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 5, 0x8000_0000])])
    .setup(|e, c| {
        world(e);
        vec![task_queue(e, 5, POPS[c.word(0) as usize], c.word(1))]
    })
    .run()
    .assert_same();
}

#[test]
fn the_two_drains_of_a_frame() {
    Diff::new(entry!(
        0x0087_a790,
        task_pump::fn_0087a790(Ptr<TaskQueueInterface>)
    ))
    .frame_drain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_a850,
        task_pump::fn_0087a850(Ptr<TaskQueueInterface>)
    ))
    .frame_drain()
    .run()
    .assert_same();
}

// ---- Queued script commands --------------------------------------------------------------------

/// Commands with no parameters, with one of each type, and with more than a task holds.
#[test]
fn a_script_command_packs_its_arguments() {
    const COMMAND: u32 = 0x1003;
    Diff::new((0x0087_a8b0, script_task::queue_script_command as AbiFn))
        .family(&MAIN)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0087_d160])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::F64])
        .setup(|e, c| {
            world(e);
            stand_ins(e, &[0x0087_d160], 1);
            let kinds: &[u32] = match c.word(0) {
                0 => &[],
                1 => &[1, 2, 4, 6, 8],
                2 => &[2, 3, 5, 7, 9, 0, 6, 1],
                3 => &[1, 1, 1, 1, 1, 1, 2],
                _ => &[4, 6, 2, 2],
            };
            let form = block(e, 0x10, &[]);
            e.mem.set_u32(form + 0xc, 0x0301_0f0f);
            let descriptors = block(e, 0xc * 8, &[]);
            let mut arguments = Vec::new();
            for (k, &kind) in kinds.iter().enumerate() {
                e.mem.set_u32(descriptors + 0xc * k as u32 + 4, kind);
                match kind {
                    1 | 8 => arguments.push(0x0555_0000 + k as u32),
                    2 => {
                        let bits = c.f64(2).to_bits();
                        arguments.push(bits as u32);
                        arguments.push((bits >> 32) as u32);
                    }
                    4 => arguments.push(form),
                    6 => arguments.push(0),
                    _ => {}
                }
            }
            let table = e.script_tables().start;
            e.map(table & !0xfff, 0x2000);
            let entry = table + 0x10 + (COMMAND - 0x1000) * 0x28;
            e.mem.set_u16(entry + 2, kinds.len() as u16);
            e.mem.set_u32(entry + 4, descriptors);
            let mut words = vec![0x0301_7070, COMMAND, c.word(1) * form];
            words.extend(arguments);
            words
        })
        .run()
        .assert_same();
}
