//! Tests for `cell_offsets`.

use super::*;
use std::io::Cursor;

fn sub(tag: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut out = tag.to_vec();
    out.extend_from_slice(&(data.len() as u16).to_le_bytes());
    out.extend_from_slice(data);
    out
}

fn record(tag: &[u8; 4], flags: u32, form_id: u32, data: &[u8]) -> Vec<u8> {
    let mut out = tag.to_vec();
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&form_id.to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(data);
    out
}

fn group(label: u32, kind: u32, content: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = content.concat();
    let mut out = GRUP.to_vec();
    out.extend_from_slice(&(24 + body.len() as u32).to_le_bytes());
    out.extend_from_slice(&label.to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&body);
    out
}

fn cell_with(flags: u32, form_id: u32, x: i32, y: i32) -> Vec<u8> {
    let mut grid = x.to_le_bytes().to_vec();
    grid.extend_from_slice(&y.to_le_bytes());
    grid.extend_from_slice(&0u32.to_le_bytes());
    let data = [sub(b"EDID", b"c\0"), sub(b"XCLC", &grid)].concat();
    record(b"CELL", flags, form_id, &data)
}

fn cell(form_id: u32, x: i32, y: i32) -> Vec<u8> {
    cell_with(0, form_id, x, y)
}

/// The grid position a test cell record holds (after its header and its `EDID`).
fn position_of(cell: &[u8]) -> (i32, i32) {
    let at = 24 + 8 + 6;
    let word = |i: usize| i32::from_le_bytes(cell[i..i + 4].try_into().unwrap());
    (word(at), word(at + 4))
}

fn corner(x: f32, y: f32) -> Vec<u8> {
    [x.to_le_bytes(), y.to_le_bytes()].concat()
}

/// A world space record with the corners of cells (-2, -2) and (1, 1): a 4 x 4 grid.
fn world(form_id: u32) -> Vec<u8> {
    let data = [
        sub(b"EDID", b"w\0"),
        sub(b"NAM0", &corner(-8192.0, -8192.0)),
        sub(b"NAM9", &corner(8191.0, 8191.0)),
    ]
    .concat();
    record(b"WRLD", 0, form_id, &data)
}

const GRID: (i32, i32, i32, i32) = (-2, -2, 1, 1);

fn slot(x: i32, y: i32) -> usize {
    grid_index(GRID, x, y).unwrap()
}

fn block(x: i32, y: i32) -> u32 {
    keys(x, y).0
}

fn sub_block(x: i32, y: i32) -> u32 {
    keys(x, y).1
}

/// The file: a header record, a weapon group, then the world space group with `content`.
fn plugin(content: &[Vec<u8>]) -> Vec<u8> {
    let header = record(b"TES4", 1, 0, &sub(b"HEDR", &[0; 12]));
    let weapons = group(
        u32::from_le_bytes(*b"WEAP"),
        0,
        &[record(b"WEAP", 0, 7, &[])],
    );
    [header, weapons, group(u32::from_le_bytes(WRLD), 0, content)].concat()
}

fn offsets(bytes: &[u8], build_all: bool) -> Vec<WorldOffsets> {
    world_offsets(Cursor::new(bytes), build_all).unwrap()
}

/// Where `needle` (a record) starts in `bytes`.
fn at(bytes: &[u8], needle: &[u8]) -> u32 {
    bytes
        .windows(needle.len())
        .position(|w| w == needle)
        .unwrap() as u32
}

/// A cell's children group (temporary references).
fn cell_children() -> Vec<u8> {
    group(
        0x200,
        6,
        &[group(0x200, 9, &[record(b"REFR", 0, 0x300, &[])])],
    )
}

/// One world's children as the game's tools lay them out: the persistent cell and its
/// children, then each cell (with its children) in its block and sub-block groups.
fn children(form_id: u32, cells: &[Vec<u8>]) -> Vec<u8> {
    let persistent = cell_with(PERSISTENT, 0x100, 0, 0);
    let mut sub_blocks: Vec<(u32, u32, Vec<Vec<u8>>)> = Vec::new();
    for c in cells {
        let (x, y) = position_of(c);
        let (b, s) = (block(x, y), sub_block(x, y));
        let list = match sub_blocks
            .iter_mut()
            .position(|(bb, ss, _)| *bb == b && *ss == s)
        {
            Some(i) => &mut sub_blocks[i].2,
            None => {
                sub_blocks.push((b, s, Vec::new()));
                &mut sub_blocks.last_mut().unwrap().2
            }
        };
        list.push(c.clone());
        list.push(cell_children());
    }
    let mut blocks: Vec<(u32, Vec<Vec<u8>>)> = Vec::new();
    for (b, s, list) in sub_blocks {
        let g = group(s, 5, &list);
        match blocks.iter_mut().position(|(bb, _)| *bb == b) {
            Some(i) => blocks[i].1.push(g),
            None => blocks.push((b, vec![g])),
        }
    }
    let mut content = vec![persistent, group(0x100, 6, &[group(0x100, 8, &[])])];
    content.extend(blocks.into_iter().map(|(b, list)| group(b, 4, &list)));
    group(form_id, 1, &content)
}

#[test]
fn each_cell_is_found_where_the_search_finds_it() {
    let cells = [
        cell(0x10, -2, -2),
        cell(0x11, 1, 1),
        cell(0x12, 0, -1),
        cell(0x13, -1, 0),
    ];
    let bytes = plugin(&[world(0x50), children(0x50, &cells)]);
    let worlds = offsets(&bytes, false);
    assert_eq!(worlds.len(), 1);
    let w = &worlds[0];
    assert_eq!(w.record_offset, at(&bytes, &world(0x50)));
    assert_eq!(w.grid(), Some(GRID));
    let table = w.built.as_ref().unwrap();
    assert_eq!(table.len(), 16);
    for c in &cells {
        let (x, y) = position_of(c);
        assert_eq!(
            table[slot(x, y)],
            at(&bytes, c) - w.record_offset,
            "cell {x}, {y}"
        );
    }
    assert_eq!(table.iter().filter(|&&o| o != 0).count(), 4);
}

#[test]
fn a_cell_in_the_wrong_block_is_not_found() {
    // The cell (1, 1) inside the sub-block group of (-2, -2): the search for (1, 1) never
    // enters it.
    let content = group(
        0x50,
        1,
        &[group(
            block(-2, -2),
            4,
            &[group(
                sub_block(-2, -2),
                5,
                &[cell(0x10, -2, -2), cell(0x11, 1, 1)],
            )],
        )],
    );
    let bytes = plugin(&[world(0x50), content]);
    let table = offsets(&bytes, false)[0].built.clone().unwrap();
    assert_ne!(table[slot(-2, -2)], 0);
    assert_eq!(table[slot(1, 1)], 0);
}

#[test]
fn the_first_of_two_cells_at_one_position_is_found() {
    let first = cell(0x10, 0, 0);
    let second = cell(0x11, 0, 0);
    let bytes = plugin(&[world(0x50), children(0x50, &[first.clone(), second])]);
    let w = &offsets(&bytes, false)[0];
    let table = w.built.as_ref().unwrap();
    assert_eq!(table[slot(0, 0)], at(&bytes, &first) - w.record_offset);
}

#[test]
fn an_ignored_cell_is_passed_over_unless_it_follows_a_skipped_group() {
    // Inside a sub-block entered with NextForm(1) the ignored cell is never read; right
    // after a block group the search skips, it is (the skip reads the next header as is).
    let ignored = cell_with(IGNORED, 0x10, 0, 0);
    let inside = group(
        0x50,
        1,
        &[group(
            block(0, 0),
            4,
            &[group(sub_block(0, 0), 5, std::slice::from_ref(&ignored))],
        )],
    );
    let bytes = plugin(&[world(0x50), inside]);
    let table = offsets(&bytes, false)[0].built.clone().unwrap();
    assert_eq!(table[slot(0, 0)], 0);

    let after_skip = group(0x50, 1, &[group(block(-2, -2), 4, &[]), ignored.clone()]);
    let bytes = plugin(&[world(0x50), after_skip]);
    let w = &offsets(&bytes, false)[0];
    let table = w.built.as_ref().unwrap();
    assert_eq!(table[slot(0, 0)], at(&bytes, &ignored) - w.record_offset);
}

#[test]
fn tlod_is_passed_and_another_record_ends_the_search() {
    let c = cell(0x10, 0, 0);
    let past_tlod = group(0x50, 1, &[record(b"TLOD", 0, 0x60, &[]), c.clone()]);
    let bytes = plugin(&[world(0x50), past_tlod]);
    let w = &offsets(&bytes, false)[0];
    assert_ne!(w.built.as_ref().unwrap()[slot(0, 0)], 0);

    let past_refr = group(0x50, 1, &[record(b"REFR", 0, 0x60, &[]), c]);
    let bytes = plugin(&[world(0x50), past_refr]);
    let w = &offsets(&bytes, false)[0];
    assert!(w.built.as_ref().unwrap().iter().all(|&o| o == 0));
}

#[test]
fn a_cell_without_a_grid_position_is_at_the_origin() {
    let bare = record(b"CELL", 0, 0x10, &sub(b"EDID", b"c\0"));
    let bytes = plugin(&[world(0x50), group(0x50, 1, std::slice::from_ref(&bare))]);
    let w = &offsets(&bytes, false)[0];
    assert_eq!(
        w.built.as_ref().unwrap()[slot(0, 0)],
        at(&bytes, &bare) - w.record_offset
    );
}

#[test]
fn a_found_cell_outside_the_corners_declines() {
    let cells = [cell(0x10, 0, 0), cell(0x11, 5, 0)];
    let bytes = plugin(&[world(0x50), children(0x50, &cells)]);
    assert_eq!(
        offsets(&bytes, false)[0].built,
        Err(Decline::CellOutsideGrid)
    );
}

#[test]
fn no_corners_declines() {
    let w = record(b"WRLD", 0, 0x50, &sub(b"NAM0", &corner(0.0, 0.0)));
    let bytes = plugin(&[w, children(0x50, &[cell(0x10, 0, 0)])]);
    assert_eq!(offsets(&bytes, false)[0].built, Err(Decline::NoCorners));
}

#[test]
fn a_stored_table_is_read_and_built_only_when_asked() {
    let ofst: Vec<u8> = (1..=16u32).flat_map(|n| n.to_le_bytes()).collect();
    let data = [
        sub(b"NAM0", &corner(-8192.0, -8192.0)),
        sub(b"NAM9", &corner(8191.0, 8191.0)),
        sub(b"OFST", &ofst),
    ]
    .concat();
    let bytes = plugin(&[
        record(b"WRLD", 0, 0x50, &data),
        children(0x50, &[cell(0x10, 0, 0)]),
    ]);
    let w = &offsets(&bytes, false)[0];
    assert_eq!(w.stored, Some((1..=16).collect()));
    assert_eq!(w.built, Err(Decline::NotAsked));
    let w = &offsets(&bytes, true)[0];
    let built = w.built.as_ref().unwrap();
    assert_eq!(built.iter().filter(|&&o| o != 0).count(), 1);
    // A plugin that is not a master: the game never reads its `OFST`, so its table is built.
    let mut plugin = bytes.clone();
    plugin[8] = 0;
    let w = &offsets(&plugin, false)[0];
    assert_eq!(
        w.built
            .as_ref()
            .unwrap()
            .iter()
            .filter(|&&o| o != 0)
            .count(),
        1
    );
}

/// A zlib stream of one stored block.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01, 0x01];
    out.extend_from_slice(&(data.len() as u16).to_le_bytes());
    out.extend_from_slice(&(!(data.len() as u16)).to_le_bytes());
    out.extend_from_slice(data);
    out.extend_from_slice(&crate::inflate::adler32(data).to_be_bytes());
    out
}

#[test]
fn a_compressed_cell_is_read_inflated() {
    let plain = cell(0x10, 1, 0);
    let data = &plain[24..];
    let mut packed = (data.len() as u32).to_le_bytes().to_vec();
    packed.extend_from_slice(&zlib_stored(data));
    let compressed = record(b"CELL", COMPRESSED, 0x10, &packed);
    let content = group(
        0x50,
        1,
        &[group(
            block(1, 0),
            4,
            &[group(sub_block(1, 0), 5, std::slice::from_ref(&compressed))],
        )],
    );
    let bytes = plugin(&[world(0x50), content]);
    let w = &offsets(&bytes, false)[0];
    assert_eq!(
        w.built.as_ref().unwrap()[slot(1, 0)],
        at(&bytes, &compressed) - w.record_offset
    );
}

#[test]
fn two_records_of_one_world_space_decline() {
    let bytes = plugin(&[
        world(0x50),
        children(0x50, &[cell(0x10, 0, 0)]),
        world(0x50),
    ]);
    let worlds = offsets(&bytes, false);
    assert_eq!(worlds.len(), 2);
    assert!(worlds
        .iter()
        .all(|w| w.built == Err(Decline::DuplicateRecord)));
}

#[test]
fn past_an_ignored_world_space_record_the_walk_goes_on_into_its_children() {
    // A master: world 0x50 without a table, then 0x51 with its own, flagged ignored. The
    // search for (1, 1) in 0x50 ends on the cell (0, 0) with nothing after it in 0x50's
    // groups; NextForm(1) then passes over 0x51's record into 0x51's children and finds its
    // cell. So 0x51's children are read even though its own table is not built; unflagged,
    // the record ends the walk and they are not.
    let own: Vec<u8> = (1..=16u32).flat_map(|n| n.to_le_bytes()).collect();
    let second = |flags: u32| {
        let data = [
            sub(b"NAM0", &corner(-8192.0, -8192.0)),
            sub(b"NAM9", &corner(8191.0, 8191.0)),
            sub(b"OFST", &own),
        ]
        .concat();
        record(b"WRLD", flags, 0x51, &data)
    };
    let first_children = group(
        0x50,
        1,
        &[group(
            block(0, 0),
            4,
            &[group(sub_block(0, 0), 5, &[cell(0x10, 0, 0)])],
        )],
    );
    let far = cell(0x11, 1, 1);
    for (flags, found) in [(IGNORED, true), (0, false)] {
        let bytes = plugin(&[
            world(0x50),
            first_children.clone(),
            second(flags),
            children(0x51, std::slice::from_ref(&far)),
        ]);
        let worlds = offsets(&bytes, false);
        assert_eq!(worlds[1].built, Err(Decline::NotAsked));
        let w = &worlds[0];
        let entry = w.built.as_ref().unwrap()[slot(1, 1)];
        if found {
            assert_eq!(entry, at(&bytes, &far) - w.record_offset);
        } else {
            assert_eq!(entry, 0);
        }
    }
}

#[test]
fn the_next_world_space_ends_the_search() {
    // The second world's cell is not the first world's.
    let bytes = plugin(&[
        world(0x50),
        world(0x51),
        children(0x51, &[cell(0x10, 0, 0)]),
    ]);
    let worlds = offsets(&bytes, false);
    assert!(worlds[0].built.as_ref().unwrap().iter().all(|&o| o == 0));
    let second = worlds[1].built.as_ref().unwrap();
    assert_eq!(second.iter().filter(|&&o| o != 0).count(), 1);
}

#[test]
fn the_keys_are_the_cell_shifted_by_five_and_by_three_x_high() {
    // Written out, not worked out with `keys`: block (x >> 5, y >> 5), sub-block (x >> 3,
    // y >> 3), each packed with x in the high 16 bits.
    assert_eq!(keys(0, 0), (0, 0));
    assert_eq!(keys(40, -70), (0x0001_fffd, 0x0005_fff7));
    assert_eq!(keys(39, -70), (0x0001_fffd, 0x0004_fff7));
    assert_eq!(keys(40, -73), (0x0001_fffd, 0x0005_fff6));
    assert_eq!(keys(-1, 31), (0xffff_0000, 0xffff_0003));
}

/// A world space record over the cells `min` to `max` (each corner the cell's lower one).
fn world_over(form_id: u32, min: (i32, i32), max: (i32, i32)) -> Vec<u8> {
    let at = |c: i32| (c * 4096) as f32;
    let data = [
        sub(b"NAM0", &corner(at(min.0), at(min.1))),
        sub(b"NAM9", &corner(at(max.0), at(max.1))),
    ]
    .concat();
    record(b"WRLD", 0, form_id, &data)
}

/// The block (1, -3): cells 32 to 63 east, -96 to -65 north. Its block key and the
/// sub-block keys of the cells used below, written out.
const FAR: ((i32, i32), (i32, i32)) = ((32, -96), (63, -65));
const FAR_BLOCK: u32 = 0x0001_fffd;
/// The sub-blocks (4, -9), (5, -9) and (5, -10).
const SUB_39_70: u32 = 0x0004_fff7;
const SUB_40_70: u32 = 0x0005_fff7;
const SUB_40_73: u32 = 0x0005_fff6;

fn far_slot(x: i32, y: i32) -> usize {
    let ((min_x, min_y), (max_x, max_y)) = FAR;
    grid_index((min_x, min_y, max_x, max_y), x, y).unwrap()
}

#[test]
fn cells_in_sub_blocks_of_one_block_away_from_the_origin_are_each_found() {
    // Where the block key and the sub-block key differ: a walk with the keys swapped, another
    // shift or another packing skips these groups.
    let cells = [
        cell(0x10, 39, -70),
        cell(0x11, 40, -70),
        cell(0x12, 40, -73),
    ];
    let content = group(
        0x50,
        1,
        &[group(
            FAR_BLOCK,
            4,
            &[
                group(SUB_39_70, 5, &[cells[0].clone(), cell_children()]),
                group(SUB_40_70, 5, &[cells[1].clone(), cell_children()]),
                group(SUB_40_73, 5, &[cells[2].clone(), cell_children()]),
            ],
        )],
    );
    let bytes = plugin(&[world_over(0x50, FAR.0, FAR.1), content]);
    let w = &offsets(&bytes, false)[0];
    assert_eq!(w.grid(), Some((32, -96, 63, -65)));
    let table = w.built.as_ref().unwrap();
    assert_eq!(table.len(), 32 * 32);
    for c in &cells {
        let (x, y) = position_of(c);
        assert_eq!(
            table[far_slot(x, y)],
            at(&bytes, c) - w.record_offset,
            "cell {x}, {y}"
        );
    }
    assert_eq!(table.iter().filter(|&&o| o != 0).count(), 3);
}

#[test]
fn a_block_group_labelled_with_the_sub_block_key_is_entered() {
    // The search enters a block group (type 4) whose label is the cell's block key or its
    // sub-block key; one labelled with another sub-block's key it skips.
    let c = cell(0x11, 40, -70);
    for (label, found) in [(SUB_40_70, true), (SUB_39_70, false), (FAR_BLOCK, true)] {
        let content = group(0x50, 1, &[group(label, 4, std::slice::from_ref(&c))]);
        let bytes = plugin(&[world_over(0x50, FAR.0, FAR.1), content]);
        let w = &offsets(&bytes, false)[0];
        let entry = w.built.as_ref().unwrap()[far_slot(40, -70)];
        let expected = if found {
            at(&bytes, &c) - w.record_offset
        } else {
            0
        };
        assert_eq!(entry, expected, "block group labelled {label:#010x}");
    }
}

#[test]
fn a_sub_block_group_is_entered_only_for_its_own_key() {
    // A sub-block group (type 5) labelled with the cell's block key is skipped.
    let c = cell(0x11, 40, -70);
    for (label, found) in [(SUB_40_70, true), (FAR_BLOCK, false), (SUB_40_73, false)] {
        let content = group(0x50, 1, &[group(label, 5, std::slice::from_ref(&c))]);
        let bytes = plugin(&[world_over(0x50, FAR.0, FAR.1), content]);
        let w = &offsets(&bytes, false)[0];
        let entry = w.built.as_ref().unwrap()[far_slot(40, -70)];
        assert_eq!(entry != 0, found, "sub-block group labelled {label:#010x}");
    }
}

#[test]
fn group_types_other_than_the_cell_groups_end_the_search() {
    // Cell children (6, 8, 9) are skipped and the walk goes on to the cell after them; any
    // other group type the search meets (top, interior blocks, topic children, distant
    // children) ends it.
    let c = cell(0x10, 0, 0);
    for kind in [0, 2, 3, 6, 7, 8, 9, 10] {
        let content = group(0x50, 1, &[group(0x60, kind, &[]), c.clone()]);
        let bytes = plugin(&[world(0x50), content]);
        let w = &offsets(&bytes, false)[0];
        let entry = w.built.as_ref().unwrap()[slot(0, 0)];
        let expected = if matches!(kind, 6 | 8 | 9) {
            at(&bytes, &c) - w.record_offset
        } else {
            0
        };
        assert_eq!(entry, expected, "group type {kind}");
    }
}

#[test]
fn corners_spanning_no_square_or_too_many_decline() {
    let c = || children(0x50, &[cell(0x10, 0, 0)]);
    let built = |w: Vec<u8>| offsets(&plugin(&[w, c()]), false).remove(0).built;
    // No square: the west corner one cell east of the east one, or the south one north of
    // the north one (a width or height of 0), or further.
    for (min, max) in [((1, 0), (0, 0)), ((0, 1), (0, 0)), ((2, 0), (0, 0))] {
        assert_eq!(
            built(world_over(0x50, min, max)),
            Err(Decline::GridSize),
            "{min:?} to {max:?}"
        );
    }
    // One square, and 4096 by 1024 (the most): built; one row more: declined.
    assert_eq!(built(world_over(0x50, (0, 0), (0, 0))).unwrap().len(), 1);
    let most = built(world_over(0x50, (0, 0), (4095, 1023))).unwrap();
    assert_eq!(most.len() as u64, MAX_CELLS);
    assert_ne!(most[0], 0);
    assert_eq!(
        built(world_over(0x50, (0, 0), (4095, 1024))),
        Err(Decline::GridSize)
    );
}

#[test]
fn a_compressed_cell_that_does_not_inflate_declines() {
    let mut packed = 30u32.to_le_bytes().to_vec();
    packed.extend_from_slice(&[0x78, 0x01, 0xde, 0xad, 0xbe, 0xef]);
    let broken = record(b"CELL", COMPRESSED, 0x10, &packed);
    let content = group(
        0x50,
        1,
        &[group(
            block(0, 0),
            4,
            &[group(sub_block(0, 0), 5, &[cell(0x11, 0, 0), broken])],
        )],
    );
    let bytes = plugin(&[world(0x50), content]);
    assert_eq!(offsets(&bytes, false)[0].built, Err(Decline::Unreadable));
}

#[test]
fn a_header_only_record_in_the_world_space_group_declines() {
    // `TOFT`: the game's reader takes the bytes after its header as the next record.
    let content = group(
        0x50,
        1,
        &[
            cell(0x10, 0, 0),
            record(b"TOFT", 0, 0, &[0; 8]),
            cell(0x11, 1, 1),
        ],
    );
    let bytes = plugin(&[world(0x50), content]);
    assert_eq!(offsets(&bytes, false)[0].built, Err(Decline::Unreadable));
}

#[test]
fn two_records_of_one_world_space_in_two_world_space_groups_decline() {
    let header = record(b"TES4", 0, 0, &sub(b"HEDR", &[0; 12]));
    let wrld = |content: &[Vec<u8>]| group(u32::from_le_bytes(WRLD), 0, content);
    let file = |second: u32| {
        [
            header.clone(),
            wrld(&[world(0x50), children(0x50, &[cell(0x10, 0, 0)])]),
            wrld(&[world(second), children(second, &[cell(0x11, 1, 1)])]),
        ]
        .concat()
    };
    let worlds = offsets(&file(0x50), false);
    assert_eq!(worlds.len(), 2);
    assert!(worlds
        .iter()
        .all(|w| w.built == Err(Decline::DuplicateRecord)));
    // Two world spaces, one in each group: both built.
    let worlds = offsets(&file(0x51), false);
    assert!(worlds.iter().all(|w| w.built.is_ok()));
}

#[test]
fn cell_of_follows_ftol() {
    assert_eq!(cell_of(f32::MAX.to_bits()), -524_288);
    assert_eq!(cell_of((-f32::MAX).to_bits()), -524_288);
    assert_eq!(cell_of(f32::NAN.to_bits()), -524_288);
    assert_eq!(cell_of((-131_072.0f32).to_bits()), -32);
    assert_eq!(cell_of(4095.9f32.to_bits()), 0);
    assert_eq!(cell_of((-0.5f32).to_bits()), 0);
    assert_eq!(cell_of((-1.0f32).to_bits()), -1);
}
