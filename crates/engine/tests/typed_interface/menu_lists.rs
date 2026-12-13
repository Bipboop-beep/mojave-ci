use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::interface::menu_lists;

const PLAIN: &[u32] = &[
    0x0072_9a70,
    0x0072_9d80,
    0x0072_a890,
    0x0072_aba0,
    0x0072_b2e0,
    0x0072_b350,
    0x0072_bab0,
    0x0072_bb60,
    0x0072_bc30,
    0x0072_bce0,
    0x0072_c000,
    0x0072_c130,
    0x0072_c200,
    0x0072_c2b0,
    0x0072_c5d0,
    0x0072_c700,
    0x0072_c7d0,
    0x0072_c880,
    0x0072_cba0,
    0x0072_ccd0,
    0x0072_cd80,
    0x007d_7580,
    0x007d_88a0,
    0x007d_9140,
    0x007d_97a0,
];
const DEPENDENCIES: &[u32] = &[
    0x0040_1030,
    0x0044_59e0,
    0x0046_ffb0,
    0x0047_02f0,
    0x004b_d510,
    0x004e_4430,
    0x0064_7b70,
    0x006e_cd40,
    0x0070_0320,
    0x0071_aa60,
    0x0071_aa80,
    0x0072_1130,
    0x0072_11c0,
    0x0072_40c0,
    0x0072_42c0,
    0x0072_42f0,
    0x0072_69d0,
    0x0072_6c40,
    0x007a_1950,
    0x007d_8d80,
    0x007d_8fe0,
    0x0083_fd60,
    0x0096_a2d0,
    0x00a0_0940,
    0x00a0_0f30,
    0x00a0_11b0,
    0x00a0_1230,
    0x00a0_12d0,
    0x00a0_1860,
    0x00a0_3da0,
    0x00a0_7530,
    0x00a0_8b20,
    0x00a0_9130,
    0x00a0_9410,
    0x00ec_62c0,
];
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const VARIANTS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const DIRECTIONS: &[u32] = &[0, 1, 2, 0xf, 0x10];
const MODES: &[u32] = &[0, 1, 2, 3];
const LIST_SIZE: u32 = 0x30;
const NODE_SIZE: u32 = 8;
const FIRST: u32 = 4;
const ITEM_SIZE: u32 = 12;
const FILTERED: u32 = 8;
const CONTAINER: u32 = 0xc;
const HIGHLIGHT: u32 = 0x10;
const SCROLLBAR: u32 = 0x14;
const NEXT_INDEX: u32 = 0x1c;
const TOTAL_HEIGHT: u32 = 0x20;
const FLAGS: u32 = 0x2c;
const KEEP_TILES: u32 = 0x011d_8909;
const ZERO: u32 = 0x0101_2060;
const OPTIONS: u32 = 0x011d_ac00;
const RECIPES: u32 = 0x011d_8f00;
const STATIC_BLOCK: u32 = 0x100;
const WORD: u32 = 4;
const TILE_BYTES: u32 = 0x80;
const ITEM_AT: u32 = 0x14;
const DELETE_TILE: u32 = 0x0907_0000;
const BY_INDEX: u32 = DELETE_TILE + WORD;
const TILE_ID: u32 = 0x00a0_0940;
const TEXT_ID: u32 = 0x00a0_1860;
const GET_FLOAT: u32 = 0x00a0_11b0;
const INDEX_ID: u32 = 0xfac;
const HEIGHT_ID: u32 = 0xfb0;
const ENABLED: u32 = 0x00a0_1230;
const BELONGS: u32 = 0x0072_42f0;
const COUNT: u32 = 0x0072_6c40;
const HAS_FLAG: u32 = 0x0072_42c0;
const GET_BYTE: u32 = 0x0071_aa80;
const GET_VALUE: u32 = 0x00a0_0f30;
const FIND_TILE: u32 = 0x00a0_8b20;
const GET_CHILD: u32 = 0x00a0_3da0;
const TRUNCATE: u32 = 0x00ec_62c0;
const ROUND: u32 = 0x004e_4430;
const ROUND_MULTIPLE: u32 = 0x004b_d510;
const VISIBLE_ROWS: u32 = 3;
const CACHED: u32 = 0xabc;
const EMPTY: u32 = 0;
const NO_HIGHLIGHT: u32 = 1;
const DISABLED: u32 = 2;
const REJECTED: u32 = 3;
const FILTERED_ROW: u32 = 4;
const NO_VALUE: u32 = 5;
const MISSING_BOX: u32 = 6;
const DISABLED_ROWS: u32 = 7;
const NO_SCROLLBAR: u32 = 8;
const NO_TOP: u32 = 9;
const PARTIAL: u32 = 10;
const NO_CONTAINER: u32 = 11;

fn prepare_globals(e: &mut Engine, variant: u32) {
    e.map(KEEP_TILES, 1);
    e.mem.set_u8(KEEP_TILES, u8::from(variant & 1 != 0));
    e.map(ZERO, 2 * WORD);
    e.mem.set_f64(ZERO, 0.0);
    for base in [OPTIONS, RECIPES] {
        e.map(base, STATIC_BLOCK);
        for slot in (0..STATIC_BLOCK).step_by(WORD as usize) {
            e.mem
                .set_u32(base + slot, if variant & 1 == 0 { 0 } else { CACHED | 3 });
        }
    }
}

fn install_list_calls(e: &mut Engine, variant: u32, container: u32, tiles: [u32; 3], count: u32) {
    let extra = e.mem.alloc(TILE_BYTES);
    e.register_double(BY_INDEX, move |_, words| {
        tiles
            .get(words[1] as usize)
            .copied()
            .unwrap_or_default()
            .into_ret()
    });
    e.register_double(DELETE_TILE, |_, _| Ret::default());
    for &address in DEPENDENCIES {
        match address {
            TILE_ID | TEXT_ID => {
                e.register_double(address, |_, a| (CACHED ^ (a[0] & 0xff)).into_ret())
            }
            COUNT => e.register_double(address, move |_, _| count.into_ret()),
            GET_BYTE | HAS_FLAG => {
                e.register_double(address, move |_, _| (variant & 1 != 0).into_ret())
            }
            BELONGS => e.register_double(address, move |_, _| (variant != REJECTED).into_ret()),
            ENABLED => e.register_double(address, move |_, a| {
                let allowed = if a[0] == container {
                    variant != DISABLED
                } else {
                    variant != DISABLED_ROWS && !(variant == FILTERED_ROW && a[0] == tiles[1])
                };
                allowed.into_ret()
            }),
            GET_FLOAT => e.register_double(address, move |_, a| {
                let v = match a[1] {
                    INDEX_ID => tiles
                        .iter()
                        .position(|&t| t == a[0])
                        .map_or(-1., |i| i as f64),
                    HEIGHT_ID => {
                        if variant == PARTIAL {
                            0.0
                        } else {
                            2.25
                        }
                    }
                    _ => {
                        if variant == NO_VALUE {
                            1.25
                        } else {
                            0.25
                        }
                    }
                };
                v.into_ret()
            }),
            GET_VALUE | FIND_TILE | GET_CHILD => e.register_double(address, move |_, _| {
                let missing = matches!(
                    (address, variant),
                    (GET_VALUE, NO_VALUE) | (FIND_TILE, MISSING_BOX) | (GET_CHILD, NO_TOP)
                );
                (if missing { 0 } else { extra }).into_ret()
            }),
            TRUNCATE => e.register_double(address, |_, a| {
                let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
                (f64::from_bits(bits).trunc() as i32).into_ret()
            }),
            ROUND | ROUND_MULTIPLE => e.register_double(address, |_, _| 1.0f32.into_ret()),
            _ => e.register_double(address, |_, _| Ret::default()),
        }
    }
}

fn list_input(e: &mut Engine, case: &Case) -> (u32, u32) {
    let variant = case.word(0);
    prepare_globals(e, variant);
    let list = e.mem.alloc(LIST_SIZE);
    let vtable = e.mem.alloc(ITEM_AT + WORD);
    e.mem.set_u32(vtable, DELETE_TILE);
    e.mem.set_u32(vtable + ITEM_AT, BY_INDEX);
    e.mem.set_u32(list, vtable);
    let container = if variant == NO_CONTAINER {
        0
    } else {
        e.mem.alloc(TILE_BYTES)
    };
    let tiles = std::array::from_fn(|_| {
        let tile = e.mem.alloc(TILE_BYTES);
        e.mem.set_u32(tile, vtable);
        tile
    });
    let count = match variant {
        EMPTY => 0,
        NO_HIGHLIGHT => 1,
        _ => VISIBLE_ROWS,
    };
    let mut node = list + FIRST;
    for i in 0..count {
        let item = e.mem.alloc(ITEM_SIZE);
        e.mem.set_u32(item, tiles[i as usize]);
        e.mem
            .set_u8(item + FILTERED, u8::from(variant == FILTERED_ROW && i == 1));
        e.mem.set_u32(node, item);
        let next = if i + 1 < count {
            e.mem.alloc(NODE_SIZE)
        } else {
            0
        };
        e.mem.set_u32(node + WORD, next);
        node = next;
    }
    let highlighted = match variant {
        EMPTY | NO_HIGHLIGHT => 0,
        REJECTED => tiles[0],
        DISABLED_ROWS => tiles[2],
        _ => tiles[1],
    };
    e.mem.set_u32(list + CONTAINER, container);
    e.mem.set_u32(list + HIGHLIGHT, highlighted);
    e.mem.set_u32(
        list + SCROLLBAR,
        if variant == NO_SCROLLBAR { 0 } else { tiles[2] },
    );
    e.mem.set_u16(list + NEXT_INDEX, count as u16);
    e.mem.set_f32(
        list + TOTAL_HEIGHT,
        match variant {
            EMPTY => 0.0,
            NO_HIGHLIGHT => 1.,
            PARTIAL => f32::from_bits(0x7f80_1234),
            _ => 6.25,
        },
    );
    e.mem.set_u16(list + FLAGS, variant as u16);
    install_list_calls(e, variant, container, tiles, count);
    let target = if variant == EMPTY { 0 } else { tiles[0] };
    (list, target)
}

#[test]
fn construct_recipe_list() {
    Diff::new(entry!(0x0072_99a0, menu_lists::construct_recipe_list(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_recipe_list() {
    Diff::new(entry!(0x0072_9a70, menu_lists::destroy_recipe_list(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_remove_all() {
    Diff::new(entry!(0x0072_9d80, menu_lists::recipe_remove_all(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_sort() {
    const COMPARATOR: u32 = 0x0907_0008;
    Diff::new(entry!(0x0072_9fb0, menu_lists::recipe_sort(Ptr, u32)))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list, COMPARATOR]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_highlight() {
    Diff::new(entry!(0x0072_a250, menu_lists::recipe_highlight(Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, tile) = list_input(e, c);
            vec![list, tile]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_get_highlight_target() {
    Diff::new(entry!(0x0072_a2c0, menu_lists::recipe_get_highlight_target(Ptr, u32) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS), Input::Of(DIRECTIONS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_component_list() {
    Diff::new(entry!(0x0072_a7c0, menu_lists::construct_component_list(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_component_list() {
    Diff::new(entry!(0x0072_a890, menu_lists::destroy_component_list(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_component_remove_all() {
    Diff::new(entry!(
        0x0072_aba0,
        menu_lists::recipe_component_remove_all(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_component_sort() {
    const COMPARATOR: u32 = 0x0907_0008;
    Diff::new(entry!(
        0x0072_add0,
        menu_lists::recipe_component_sort(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list, COMPARATOR]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_component_highlight() {
    Diff::new(entry!(0x0072_ae00, menu_lists::recipe_component_highlight(Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, tile) = list_input(e, c);
            vec![list, tile]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_component_get_highlight_target() {
    Diff::new(
        entry!(0x0072_ae70, menu_lists::recipe_component_get_highlight_target(Ptr, u32) -> u32),
    )
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS), Input::Of(DIRECTIONS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_condition_list() {
    Diff::new(entry!(0x0072_b210, menu_lists::construct_condition_list(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_condition_list() {
    Diff::new(entry!(0x0072_b2e0, menu_lists::destroy_condition_list(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn condition_item_remove_all() {
    Diff::new(entry!(
        0x0072_b350,
        menu_lists::condition_item_remove_all(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn condition_item_sort() {
    const COMPARATOR: u32 = 0x0907_0008;
    Diff::new(entry!(
        0x0072_b580,
        menu_lists::condition_item_sort(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list, COMPARATOR]
    })
    .run()
    .assert_same();
}

#[test]
fn condition_item_highlight() {
    Diff::new(entry!(0x0072_b5b0, menu_lists::condition_item_highlight(Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, tile) = list_input(e, c);
            vec![list, tile]
        })
        .run()
        .assert_same();
}

#[test]
fn condition_item_get_highlight_target() {
    Diff::new(
        entry!(0x0072_b620, menu_lists::condition_item_get_highlight_target(Ptr, u32) -> u32),
    )
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS), Input::Of(DIRECTIONS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_scalar_deleting_destructor() {
    Diff::new(entry!(0x0072_b9c0, menu_lists::recipe_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS), Input::Flag])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_component_scalar_deleting_destructor() {
    Diff::new(entry!(0x0072_b9f0, menu_lists::recipe_component_scalar_deleting_destructor(Ptr, u32) -> Ptr))
.family(&leaf::LEAVES)
.goes_by_address(DEPENDENCIES)
.goes_by_address(PLAIN)
.translation_calls_plainly(PLAIN)
.control_words(ROUNDING_BY_THREAD)
.inputs(&[Input::Of(VARIANTS), Input::Flag])
.setup(|e,c|{let (list,_)=list_input(e,c);vec![list, c.word(1)]})
.run().assert_same();
}

#[test]
fn condition_item_scalar_deleting_destructor() {
    Diff::new(
        entry!(0x0072_ba20, menu_lists::condition_item_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS), Input::Flag])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_count_unfiltered() {
    Diff::new(entry!(0x0072_bab0, menu_lists::recipe_count_unfiltered(Ptr) -> i32))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_synchronize() {
    Diff::new(entry!(0x0072_bb60, menu_lists::recipe_synchronize(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_is_enabled() {
    Diff::new(entry!(0x0072_bc30, menu_lists::recipe_is_enabled(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_update_highlight_box_pos() {
    Diff::new(entry!(
        0x0072_bce0,
        menu_lists::recipe_update_highlight_box_pos(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_set_total_list_height() {
    Diff::new(entry!(
        0x0072_c000,
        menu_lists::recipe_set_total_list_height(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_component_synchronize() {
    Diff::new(entry!(
        0x0072_c130,
        menu_lists::recipe_component_synchronize(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_component_is_enabled() {
    Diff::new(entry!(0x0072_c200, menu_lists::recipe_component_is_enabled(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn recipe_component_update_highlight_box_pos() {
    Diff::new(entry!(
        0x0072_c2b0,
        menu_lists::recipe_component_update_highlight_box_pos(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_component_set_total_list_height() {
    Diff::new(entry!(
        0x0072_c5d0,
        menu_lists::recipe_component_set_total_list_height(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn condition_item_synchronize() {
    Diff::new(entry!(
        0x0072_c700,
        menu_lists::condition_item_synchronize(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn condition_item_is_enabled() {
    Diff::new(entry!(0x0072_c7d0, menu_lists::condition_item_is_enabled(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn condition_item_update_highlight_box_pos() {
    Diff::new(entry!(
        0x0072_c880,
        menu_lists::condition_item_update_highlight_box_pos(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn condition_item_set_total_list_height() {
    Diff::new(entry!(
        0x0072_cba0,
        menu_lists::condition_item_set_total_list_height(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn recipe_component_num_unfiltered() {
    Diff::new(entry!(0x0072_ccd0, menu_lists::recipe_component_num_unfiltered(Ptr) -> i32))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn condition_item_num_unfiltered() {
    Diff::new(entry!(0x0072_cd80, menu_lists::condition_item_num_unfiltered(Ptr) -> i32))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn option_set_enabled() {
    Diff::new(entry!(0x007d_74f0, menu_lists::option_set_enabled(Ptr, u8)))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS), Input::Flag])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn option_is_enabled() {
    Diff::new(entry!(0x007d_7580, menu_lists::option_is_enabled(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn option_highlight() {
    Diff::new(entry!(0x007d_7670, menu_lists::option_highlight(Ptr, Ptr) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, tile) = list_input(e, c);
            vec![list, tile]
        })
        .run()
        .assert_same();
}

#[test]
fn option_get_highlight_target() {
    Diff::new(entry!(0x007d_76e0, menu_lists::option_get_highlight_target(Ptr, u32) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS), Input::Of(DIRECTIONS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn option_deselect_all() {
    Diff::new(entry!(
        0x007d_7b50,
        menu_lists::option_deselect_all(Ptr, u8)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .inputs(&[Input::Of(VARIANTS), Input::Flag])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn int_set_enabled() {
    Diff::new(entry!(0x007d_7bd0, menu_lists::int_set_enabled(Ptr, u8)))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS), Input::Flag])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn file_entry_count_unfiltered() {
    Diff::new(entry!(0x007d_8700, menu_lists::file_entry_count_unfiltered(Ptr) -> i32))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn file_entry_set_enabled() {
    Diff::new(entry!(
        0x007d_8810,
        menu_lists::file_entry_set_enabled(Ptr, u8)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .inputs(&[Input::Of(VARIANTS), Input::Flag])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn file_entry_is_enabled() {
    Diff::new(entry!(0x007d_88a0, menu_lists::file_entry_is_enabled(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn file_entry_highlight() {
    Diff::new(entry!(0x007d_8950, menu_lists::file_entry_highlight(Ptr, Ptr) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, tile) = list_input(e, c);
            vec![list, tile]
        })
        .run()
        .assert_same();
}

#[test]
fn file_entry_get_highlight_target() {
    Diff::new(entry!(0x007d_89c0, menu_lists::file_entry_get_highlight_target(Ptr, u32) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS), Input::Of(DIRECTIONS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn file_entry_deselect_all() {
    Diff::new(entry!(
        0x007d_8da0,
        menu_lists::file_entry_deselect_all(Ptr, u8)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .inputs(&[Input::Of(VARIANTS), Input::Flag])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn select_option() {
    Diff::new(entry!(0x007d_9000, menu_lists::select_option(Ptr, Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS), Input::Of(MODES)])
        .setup(|e, c| {
            let (list, tile) = list_input(e, c);
            vec![list, tile, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn option_update_highlight_box_pos() {
    Diff::new(entry!(
        0x007d_9140,
        menu_lists::option_update_highlight_box_pos(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn select_file_entry() {
    Diff::new(entry!(0x007d_9660, menu_lists::select_file_entry(Ptr, Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .inputs(&[Input::Of(VARIANTS), Input::Of(MODES)])
        .setup(|e, c| {
            let (list, tile) = list_input(e, c);
            vec![list, tile, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn file_entry_update_highlight_box_pos() {
    Diff::new(entry!(
        0x007d_97a0,
        menu_lists::file_entry_update_highlight_box_pos(Ptr)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(DEPENDENCIES)
    .goes_by_address(PLAIN)
    .translation_calls_plainly(PLAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VARIANTS)])
    .setup(|e, c| {
        let (list, _) = list_input(e, c);
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn option_num_unfiltered() {
    Diff::new(entry!(0x007d_9ee0, menu_lists::option_num_unfiltered(Ptr) -> i32))
        .family(&leaf::LEAVES)
        .goes_by_address(DEPENDENCIES)
        .goes_by_address(PLAIN)
        .translation_calls_plainly(PLAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(VARIANTS)])
        .setup(|e, c| {
            let (list, _) = list_input(e, c);
            vec![list]
        })
        .run()
        .assert_same();
}
