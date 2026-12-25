//! Tests for `cell_offsets`.

use super::*;
use std::cell::RefCell;
use std::rc::Rc;

/// The test's own words, in the mapped data area: the `OFFSET_DATA` the world space has for the
/// file (0: none), the block `CreateOffsetData` makes it in, the last `SetOffset` and their
/// count, the last block freed and the searches started (`FindForm`).
const DATA: u32 = 0x011f_f000;
const DATA_BLOCK: u32 = 0x011f_f004;
const SET_OFFSET: u32 = 0x011f_f008;
const SET_OFFSET_COUNT: u32 = 0x011f_f00c;
const FREED: u32 = 0x011f_f010;
const SEARCHES: u32 = 0x011f_f014;
/// `TESFile::FindForm` (`004734d0`): where the translation's search starts.
const FILE_FIND_FORM: u32 = 0x0047_34d0;
/// `TESFile::m_Flags` (bit 0: master).
const FILE_FLAGS: u32 = 0x3e8;
const RECORD: u32 = 0x9402ce;
/// A 4 x 4 grid from (-2, -2) to (1, 1): the corners' bits.
const MIN: [u32; 2] = [0xc600_0000, 0xc600_0000];
const MAX: [u32; 2] = [0x45ff_f800, 0x45ff_f800];

struct World {
    e: Box<Engine>,
    world: Ptr<TESWorldSpace>,
    file: Ptr,
}

/// A world space, a file (a master when `master`), and stand-ins for the offset data map, the
/// game's heap, `SetOffset` and `FindForm` (which finds nothing). `fix` installs the row.
fn world(master: bool, fix: bool) -> World {
    let mut e = Box::new(Engine::new());
    e.map(0x011c_0000, 0x6_0000);
    let world = Ptr::new(e.mem.alloc(0x100));
    let file = Ptr::new(e.mem.alloc(0x430));
    e.mem.set_u32(file.addr() + FILE_FLAGS, u32::from(master));
    let block = e.mem.alloc(0x18);
    e.mem.set_u32(DATA_BLOCK, block);
    e.register(FILE_IS_MASTER, |e, a| {
        (e.mem.u32(a[0] + FILE_FLAGS) & 1 != 0).into_ret()
    });
    e.register(OFFSET_DATA_OF_FILE, |e, _| e.mem.u32(DATA).into_ret());
    e.register(CREATE_OFFSET_DATA, |e, _| {
        if e.mem.u32(DATA) == 0 {
            let data = e.mem.u32(DATA_BLOCK);
            e.mem.set_u32(data, 0);
            for (i, bits) in [f32::MAX, f32::MAX, -f32::MAX, -f32::MAX]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(data + 4 + 4 * i as u32, bits.to_bits());
            }
            e.mem.set_u32(data + 0x14, 0);
            e.mem.set_u32(DATA, data);
        }
        e.mem.u32(DATA).into_ret()
    });
    e.register(MEMORY_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(MEMORY_FREE, |e, a| {
        e.mem.set_u32(FREED, a[0]);
        Ret::default()
    });
    e.register(FILE_SET_OFFSET, |e, a| {
        e.mem.set_u32(SET_OFFSET, a[1]);
        let count = e.mem.u32(SET_OFFSET_COUNT) + 1;
        e.mem.set_u32(SET_OFFSET_COUNT, count);
        true.into_ret()
    });
    e.register(FILE_FIND_FORM, |e, _| {
        let count = e.mem.u32(SEARCHES) + 1;
        e.mem.set_u32(SEARCHES, count);
        false.into_ret()
    });
    if fix {
        install(&mut e);
    }
    World { e, world, file }
}

/// A world space record at [`RECORD`] over the 4 x 4 grid with the cell (0, 0) 0x40 bytes on
/// and (-2, 1) 0x80 bytes on.
fn built() -> WorldOffsets {
    let mut table = vec![0; 16];
    table[esm::cell_offsets::grid_index((-2, -2, 1, 1), 0, 0).unwrap()] = 0x40;
    table[esm::cell_offsets::grid_index((-2, -2, 1, 1), -2, 1).unwrap()] = 0x80;
    WorldOffsets {
        record_offset: RECORD,
        form_id: 0xda726,
        flags: 0,
        min_corner: Some(MIN),
        max_corner: Some(MAX),
        stored: None,
        built: Ok(table),
    }
}

fn find(w: &mut World, x: i32, y: i32) -> bool {
    w.e.call(FIND_CELL_IN_FILE, &args![w.world, w.file, x, y])
        .bool()
}

fn data(w: &World) -> Ptr<OffsetData> {
    Ptr::new(w.e.mem.u32(DATA))
}

/// The master's `OFFSET_DATA` as `Load` leaves it for a record without `OFST`.
fn master_data(w: &mut World, corners: [u32; 4]) {
    let data = w.e.call(CREATE_OFFSET_DATA, &args![w.world, w.file]).u32();
    for (i, bits) in corners.iter().enumerate() {
        w.e.mem.set_u32(data + 4 + 4 * i as u32, *bits);
    }
    w.e.mem.set_u32(data + 0x14, RECORD);
}

#[test]
fn a_plugin_cell_is_found_by_the_table_the_row_gave() {
    let mut w = world(false, true);
    give_table(&mut w.e, w.world, w.file, false, &built());
    let data = data(&w);
    assert_eq!(w.e.get(data, OffsetData::iFileOffset), RECORD);
    let corners: Vec<u32> = (0..4)
        .map(|i| w.e.mem.u32(data.addr() + 4 + 4 * i))
        .collect();
    assert_eq!(corners, [MIN[0], MIN[1], MAX[0], MAX[1]]);
    assert!(find(&mut w, 0, 0));
    assert_eq!(w.e.mem.u32(SET_OFFSET), RECORD + 0x40);
    assert!(find(&mut w, -2, 1));
    assert_eq!(w.e.mem.u32(SET_OFFSET), RECORD + 0x80);
    // No cell there, and outside the grid: not found, and the file is not searched.
    assert!(!find(&mut w, 1, 1));
    assert!(!find(&mut w, 5, 0));
    assert_eq!(w.e.mem.u32(SET_OFFSET_COUNT), 2);
    assert_eq!(w.e.mem.u32(SEARCHES), 0);
}

#[test]
fn vanilla_searches_a_plugin_whatever_its_offset_data_holds() {
    // The same offset data, the row not installed: the translation searches the file.
    let mut w = world(false, false);
    give_table(&mut w.e, w.world, w.file, false, &built());
    assert!(!find(&mut w, 0, 0));
    assert_eq!(w.e.mem.u32(SEARCHES), 1);
    assert_eq!(w.e.mem.u32(SET_OFFSET_COUNT), 0);
}

#[test]
fn a_plugin_table_the_row_did_not_give_is_not_used() {
    // An `OFST` a plugin carries is read into its offset data with no position: the original
    // never uses it, and neither does the row.
    let mut w = world(false, true);
    let data = w.e.call(CREATE_OFFSET_DATA, &args![w.world, w.file]).u32();
    let stale = w.e.mem.alloc(64);
    w.e.mem.set_u32(stale + 4 * 10, 0x40);
    w.e.mem.set_u32(data, stale);
    assert!(!find(&mut w, 0, 0));
    assert_eq!(w.e.mem.u32(SEARCHES), 1);
    // Given the row's table, the stale one is freed and replaced.
    give_table(&mut w.e, w.world, w.file, false, &built());
    assert_eq!(w.e.mem.u32(FREED), stale);
    assert_ne!(
        w.e.get(Ptr::<OffsetData>::new(data), OffsetData::pCellFileOffsets)
            .addr(),
        stale
    );
    assert!(find(&mut w, 0, 0));
}

#[test]
fn a_master_without_a_table_gains_one_and_the_translation_uses_it() {
    let mut w = world(true, true);
    master_data(&mut w, [MIN[0], MIN[1], MAX[0], MAX[1]]);
    give_table(&mut w.e, w.world, w.file, true, &built());
    assert!(!w.e.get(data(&w), OffsetData::pCellFileOffsets).is_null());
    assert!(find(&mut w, 0, 0));
    assert_eq!(w.e.mem.u32(SET_OFFSET), RECORD + 0x40);
    assert_eq!(w.e.mem.u32(SEARCHES), 0);
}

#[test]
fn a_master_keeps_its_own_table_and_one_built_for_other_corners_is_not_given() {
    let mut w = world(true, true);
    master_data(&mut w, [MIN[0], MIN[1], MAX[0], MAX[1]]);
    let own = w.e.mem.alloc(64);
    w.e.set(data(&w), OffsetData::pCellFileOffsets, Ptr::new(own));
    give_table(&mut w.e, w.world, w.file, true, &built());
    assert_eq!(w.e.get(data(&w), OffsetData::pCellFileOffsets).addr(), own);

    let mut w = world(true, true);
    master_data(&mut w, [MIN[0], MIN[1], MAX[0], 0x4600_0000]);
    give_table(&mut w.e, w.world, w.file, true, &built());
    assert!(w.e.get(data(&w), OffsetData::pCellFileOffsets).is_null());
    assert!(!find(&mut w, 0, 0));
    assert_eq!(w.e.mem.u32(SEARCHES), 1);
}

#[test]
fn a_world_space_without_a_built_table_is_left_as_it_was() {
    let mut w = world(false, true);
    let mut declined = built();
    declined.built = Err(Decline::CellOutsideGrid);
    give_table(&mut w.e, w.world, w.file, false, &declined);
    assert_eq!(w.e.mem.u32(DATA), 0);
    assert!(!find(&mut w, 0, 0));
    assert_eq!(w.e.mem.u32(SEARCHES), 1);
}

fn sub(tag: &[u8; 4], data: &[u8]) -> Vec<u8> {
    [&tag[..], &(data.len() as u16).to_le_bytes(), data].concat()
}

fn record(tag: &[u8; 4], flags: u32, form_id: u32, data: &[u8]) -> Vec<u8> {
    let size = (data.len() as u32).to_le_bytes();
    [
        &tag[..],
        &size,
        &flags.to_le_bytes(),
        &form_id.to_le_bytes(),
        &[0; 8],
        data,
    ]
    .concat()
}

fn group(label: u32, kind: u32, content: &[u8]) -> Vec<u8> {
    let size = (24 + content.len() as u32).to_le_bytes();
    [
        &b"GRUP"[..],
        &size,
        &label.to_le_bytes(),
        &kind.to_le_bytes(),
        &[0; 8],
        content,
    ]
    .concat()
}

fn corners(c: [u32; 2]) -> Vec<u8> {
    [c[0].to_le_bytes(), c[1].to_le_bytes()].concat()
}

/// An exterior cell record at (`x`, `y`).
fn cell_at(form_id: u32, x: i32, y: i32) -> Vec<u8> {
    let grid: Vec<u8> = [x, y, 0].iter().flat_map(|v| v.to_le_bytes()).collect();
    record(b"CELL", 0, form_id, &sub(b"XCLC", &grid))
}

/// Where `needle` starts in `bytes`.
fn find_in(bytes: &[u8], needle: &[u8]) -> u32 {
    bytes
        .windows(needle.len())
        .position(|x| x == needle)
        .unwrap() as u32
}

/// Writes `bytes` as `Data\name` in a folder of the test's own (`tag`), and points `file`'s
/// `m_Path` and `m_Filename` at it as the game keeps them. Returns the folder.
fn plugin_file(e: &mut Engine, file: Ptr, tag: &str, name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nv-cell-offsets-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(dir.join("Data")).unwrap();
    std::fs::write(dir.join("Data").join(name), bytes).unwrap();
    let folder = format!("{}\\Data\\", dir.display());
    e.mem.set_cstr(file.addr() + FILE_PATH, folder.as_bytes());
    e.mem.set_cstr(file.addr() + FILE_NAME, name.as_bytes());
    dir
}

#[test]
fn a_plugins_tables_are_read_from_its_file() {
    // A plugin with one world space record (no `OFST`) and one cell, in a Data folder of its
    // own; the file's path as the game keeps it in the `TESFile`.
    let wrld = record(
        b"WRLD",
        0,
        0x50,
        &[sub(b"NAM0", &corners(MIN)), sub(b"NAM9", &corners(MAX))].concat(),
    );
    let cell = cell_at(0x60, 0, 0);
    let children = group(0x50, 1, &cell);
    let bytes = [
        record(b"TES4", 0, 0, &sub(b"HEDR", &[0; 12])),
        group(
            u32::from_le_bytes(*b"WRLD"),
            0,
            &[wrld.clone(), children].concat(),
        ),
    ]
    .concat();
    let mut w = world(false, true);
    let dir = plugin_file(&mut w.e, w.file, "read", "Test.esp", &bytes);
    let path = plugin_path(&w.e, w.file);
    let worlds = tables_of(path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(worlds.len(), 1);
    let world = &worlds[0];
    assert_eq!(world.record_offset, find_in(&bytes, &wrld));
    let table = world.built.as_ref().unwrap();
    let index = esm::cell_offsets::grid_index((-2, -2, 1, 1), 0, 0).unwrap();
    assert_eq!(
        table[index],
        find_in(&bytes, &cell) - find_in(&bytes, &wrld)
    );
}

// ---- `Load` through its exe address, with the translation ----------------------------

/// `TESFile::GetRecordType` (`00472660`) and the chunk functions `Load` reads its record
/// with: the current chunk's tag (`004726b0`), the step to the next (`004726f0`), its size
/// (`00401660`), its data (`00472890`), whether the file is byte-swapped (`00401680`).
const FILE_RECORD_TYPE: u32 = 0x0047_2660;
const FILE_NEXT_CHUNK: u32 = 0x0047_26b0;
const FILE_ADVANCE_CHUNK: u32 = 0x0047_26f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_READ_CHUNK: u32 = 0x0047_2890;
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
/// `TESForm::Load` and the form's state setter (`00485110`, `00484ab0`).
const FORM_LOAD: u32 = 0x0048_5110;
const FORM_SET_STATE: u32 = 0x0048_4ab0;

/// A record's chunks as `TESFile`'s chunk functions serve them, and the one they are on.
#[derive(Default)]
struct Chunks {
    list: Vec<([u8; 4], Vec<u8>)>,
    at: usize,
}

/// An engine for `Load` with the doubles of [`world`] (the file a master when `master`, the
/// row installed when `fix`), but an `OFFSET_DATA` for each world space (`CreateOffsetData`
/// makes one with the defaults, the map finds it or gives 0), the record's chunks from
/// [`Chunks`], and `Load`'s other callees doing nothing. `TESFile::m_fileoffset` (+0x264) is
/// set for each record loaded; the translation's own `FindForm` and `SetOffset` are counted.
struct Loader {
    e: Box<Engine>,
    file: Ptr,
    chunks: Rc<RefCell<Chunks>>,
    made: Rc<RefCell<HashMap<u32, u32>>>,
}

fn loader(master: bool, fix: bool) -> Loader {
    let World { mut e, file, .. } = world(master, fix);
    let made: Rc<RefCell<HashMap<u32, u32>>> = Rc::default();
    let m = made.clone();
    e.register_double(OFFSET_DATA_OF_FILE, move |_, a| {
        m.borrow().get(&a[0]).copied().unwrap_or(0).into_ret()
    });
    let m = made.clone();
    e.register_double(CREATE_OFFSET_DATA, move |e, a| {
        let mut m = m.borrow_mut();
        let data = *m.entry(a[0]).or_insert_with(|| {
            let data = e.mem.alloc(0x18);
            for (i, bits) in [f32::MAX, f32::MAX, -f32::MAX, -f32::MAX]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(data + 4 + 4 * i as u32, bits.to_bits());
            }
            data
        });
        data.into_ret()
    });
    let chunks: Rc<RefCell<Chunks>> = Rc::default();
    let c = chunks.clone();
    e.register_double(FILE_NEXT_CHUNK, move |_, _| {
        let c = c.borrow();
        c.list
            .get(c.at)
            .map_or(0, |(tag, _)| u32::from_le_bytes(*tag))
            .into_ret()
    });
    let c = chunks.clone();
    e.register_double(FILE_ADVANCE_CHUNK, move |_, _| {
        let mut c = c.borrow_mut();
        c.at += 1;
        (c.at < c.list.len()).into_ret()
    });
    let c = chunks.clone();
    e.register_double(FILE_CHUNK_SIZE, move |_, _| {
        let c = c.borrow();
        (c.list[c.at].1.len() as u32).into_ret()
    });
    let c = chunks.clone();
    e.register_double(FILE_READ_CHUNK, move |e, a| {
        let c = c.borrow();
        let data = &c.list[c.at].1;
        // A size of 0: the whole chunk.
        let n = if a[2] == 0 {
            data.len()
        } else {
            (a[2] as usize).min(data.len())
        };
        e.mem.write(a[1], &data[..n]);
        (n as u32).into_ret()
    });
    e.register(FILE_NEEDS_SWAP, |_, _| false.into_ret());
    e.register(FILE_RECORD_TYPE, |_, _| 0x41u32.into_ret());
    e.register(FORM_LOAD, |_, _| Ret::default());
    e.register(FORM_SET_STATE, |_, _| Ret::default());
    Loader {
        e,
        file,
        chunks,
        made,
    }
}

impl Loader {
    /// A world space object whose cell map holds a cell (so `Load` keeps the map).
    fn world_space(&mut self) -> Ptr<TESWorldSpace> {
        let world: Ptr<TESWorldSpace> = self.e.new_object();
        let map = self.e.mem.alloc(0x10);
        self.e.mem.set_u32(map + 0xc, 1);
        self.e.set(world, TESWorldSpace::pCellMap, Ptr::new(map));
        world
    }

    /// `Load` called at its exe address, as the game calls it, on the record at `offset`
    /// (the file's `m_fileoffset`) with its `chunks`, into `world`.
    fn load(&mut self, world: Ptr<TESWorldSpace>, offset: u32, chunks: &[Chunk]) -> bool {
        self.e.mem.set_u32(self.file.addr() + FILE_OFFSET, offset);
        *self.chunks.borrow_mut() = Chunks {
            list: chunks.to_vec(),
            at: 0,
        };
        self.e.call(LOAD, &args![world, self.file]).bool()
    }

    /// `world`'s `OFFSET_DATA` for the file (null: none).
    fn data(&self, world: Ptr<TESWorldSpace>) -> Ptr<OffsetData> {
        Ptr::new(self.made.borrow().get(&world.addr()).copied().unwrap_or(0))
    }

    /// The position, the corners' bits and the first `len` table entries of `world`'s
    /// `OFFSET_DATA` (no entries without a table).
    fn offsets(&self, world: Ptr<TESWorldSpace>, len: u32) -> (u32, Vec<u32>, Vec<u32>) {
        let data = self.data(world);
        assert!(!data.is_null(), "an OFFSET_DATA");
        let corners = (0..4)
            .map(|i| self.e.mem.u32(data.addr() + 4 + 4 * i))
            .collect();
        let table = self.e.get(data, OffsetData::pCellFileOffsets);
        let entries = if table.is_null() {
            Vec::new()
        } else {
            (0..len)
                .map(|i| self.e.mem.u32(table.addr() + 4 * i))
                .collect()
        };
        (self.e.get(data, OffsetData::iFileOffset), corners, entries)
    }

    fn find(&mut self, world: Ptr<TESWorldSpace>, x: i32, y: i32) -> bool {
        self.e
            .call(FIND_CELL_IN_FILE, &args![world, self.file, x, y])
            .bool()
    }
}

type Chunk = ([u8; 4], Vec<u8>);

/// The second world space's corners: the cells (0, 0) to (3, 3).
fn second_corners() -> ([u32; 2], [u32; 2]) {
    let at = |c: f32| (c * 4096.0).to_bits();
    ([at(0.0), at(0.0)], [at(3.0), at(3.0)])
}

/// A file (a master when `master`) with two world space records over different grids, each
/// followed by its cells: 0x50 over [`MIN`] to [`MAX`] with cells at (0, 0) and (-2, 1),
/// 0x51 over [`second_corners`] with a cell at (1, 1) and `own` as its `OFST` when given.
struct TwoWorlds {
    bytes: Vec<u8>,
    records: [Vec<u8>; 2],
    cells: [Vec<u8>; 3],
    chunks: [Vec<Chunk>; 2],
}

impl TwoWorlds {
    fn new(master: bool, own: Option<&[u8]>) -> TwoWorlds {
        let (second_min, second_max) = second_corners();
        let mut chunks = [
            vec![(*b"NAM0", corners(MIN)), (*b"NAM9", corners(MAX))],
            vec![
                (*b"NAM0", corners(second_min)),
                (*b"NAM9", corners(second_max)),
            ],
        ];
        if let Some(own) = own {
            chunks[1].push((*b"OFST", own.to_vec()));
        }
        let records = [0, 1].map(|i| {
            let data: Vec<u8> = chunks[i]
                .iter()
                .flat_map(|(tag, data)| sub(tag, data))
                .collect();
            record(b"WRLD", 0, 0x50 + i as u32, &data)
        });
        let cells = [
            cell_at(0x60, 0, 0),
            cell_at(0x61, -2, 1),
            cell_at(0x62, 1, 1),
        ];
        let content = [
            records[0].clone(),
            group(0x50, 1, &[cells[0].clone(), cells[1].clone()].concat()),
            records[1].clone(),
            group(0x51, 1, &cells[2]),
        ]
        .concat();
        let bytes = [
            record(b"TES4", u32::from(master), 0, &sub(b"HEDR", &[0; 12])),
            group(u32::from_le_bytes(*b"WRLD"), 0, &content),
        ]
        .concat();
        TwoWorlds {
            bytes,
            records,
            cells,
            chunks,
        }
    }

    fn record(&self, i: usize) -> u32 {
        find_in(&self.bytes, &self.records[i])
    }

    fn cell(&self, i: usize) -> u32 {
        find_in(&self.bytes, &self.cells[i])
    }

    /// The first world space's table: its two cells, from its record.
    fn first_table(&self) -> Vec<u32> {
        let mut table = vec![0; 16];
        let slot = |x, y| esm::cell_offsets::grid_index((-2, -2, 1, 1), x, y).unwrap();
        table[slot(0, 0)] = self.cell(0) - self.record(0);
        table[slot(-2, 1)] = self.cell(1) - self.record(0);
        table
    }

    /// The second's: its one cell.
    fn second_table(&self) -> Vec<u32> {
        let mut table = vec![0; 16];
        let slot = esm::cell_offsets::grid_index((0, 0, 3, 3), 1, 1).unwrap();
        table[slot] = self.cell(2) - self.record(1);
        table
    }
}

#[test]
fn load_gives_each_world_space_of_a_plugin_the_table_of_the_record_it_reads() {
    // The second record carries an `OFST`, which the translation reads for a plugin too but
    // never uses: the row's table replaces it.
    let stale: Vec<u8> = (0..16u32)
        .flat_map(|i| (0x2000 + i).to_le_bytes())
        .collect();
    let two = TwoWorlds::new(false, Some(&stale));
    let mut l = loader(false, true);
    let dir = plugin_file(&mut l.e, l.file, "load-plugin", "Two.esp", &two.bytes);
    let (first, second) = (l.world_space(), l.world_space());
    // The second record first: each world space gets the table of the record the file is on.
    assert!(l.load(second, two.record(1), &two.chunks[1]));
    assert_ne!(l.e.mem.u32(FREED), 0, "the stale table freed");
    assert!(l.load(first, two.record(0), &two.chunks[0]));
    std::fs::remove_dir_all(&dir).unwrap();

    let (second_min, second_max) = second_corners();
    assert_eq!(
        l.offsets(first, 16),
        (
            two.record(0),
            vec![MIN[0], MIN[1], MAX[0], MAX[1]],
            two.first_table()
        )
    );
    assert_eq!(
        l.offsets(second, 16),
        (
            two.record(1),
            vec![second_min[0], second_min[1], second_max[0], second_max[1]],
            two.second_table()
        )
    );
    // Each cell found by its world space's table; the file never searched.
    assert!(l.find(first, -2, 1));
    assert_eq!(l.e.mem.u32(SET_OFFSET), two.cell(1));
    assert!(l.find(second, 1, 1));
    assert_eq!(l.e.mem.u32(SET_OFFSET), two.cell(2));
    assert!(!l.find(first, 1, 1));
    assert_eq!(l.e.mem.u32(SET_OFFSET_COUNT), 2);
    assert_eq!(l.e.mem.u32(SEARCHES), 0);

    // Vanilla: the same load gives a plugin no offset data, and its cells are searched for.
    let mut l = loader(false, false);
    let first = l.world_space();
    assert!(l.load(first, two.record(0), &two.chunks[0]));
    assert!(l.data(first).is_null());
    assert!(!l.find(first, 0, 0));
    assert_eq!(l.e.mem.u32(SEARCHES), 1);
}

#[test]
fn load_gives_a_masters_record_without_offsets_its_table_and_keeps_a_masters_own() {
    let own: Vec<u8> = (0..16u32)
        .flat_map(|i| (0x1000 + i).to_le_bytes())
        .collect();
    let two = TwoWorlds::new(true, Some(&own));
    let mut l = loader(true, true);
    let dir = plugin_file(&mut l.e, l.file, "load-master", "Two.esm", &two.bytes);
    let (first, second) = (l.world_space(), l.world_space());
    assert!(l.load(first, two.record(0), &two.chunks[0]));
    assert!(l.load(second, two.record(1), &two.chunks[1]));
    std::fs::remove_dir_all(&dir).unwrap();

    // The first: the position and corners the translation stored, and the built table.
    assert_eq!(
        l.offsets(first, 16),
        (
            two.record(0),
            vec![MIN[0], MIN[1], MAX[0], MAX[1]],
            two.first_table()
        )
    );
    // The second: the master's own table, as the translation read it.
    let (position, _, table) = l.offsets(second, 16);
    assert_eq!(position, two.record(1));
    assert_eq!(table, (0..16).map(|i| 0x1000 + i).collect::<Vec<u32>>());
    // The translation finds the first's cell by the table it was given.
    assert!(l.find(first, -2, 1));
    assert_eq!(l.e.mem.u32(SET_OFFSET), two.cell(1));
    assert_eq!(l.e.mem.u32(SEARCHES), 0);
}
