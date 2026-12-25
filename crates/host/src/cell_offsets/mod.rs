//! Cell offsets for every plugin (`NV_CELL_OFFSETS`), a fix of the `fixes` preset
//! ([`crate::fixes`], docs/FIXES.md): **not 1:1 with FalloutNV.exe**; in the `vanilla` preset
//! nothing here runs. Cell Offset Generator's idea (by WallSoGB, GPL-3.0; none of its code).
//!
//! **What the original does.** Each plugin that holds a world space record keeps an
//! `OFFSET_DATA` for it (`TESWorldSpace::OffsetDataMap`): the record's position, the grid its
//! `NAM0` / `NAM9` corners span and a table of the grid's cell record positions (`OFST`). Only a
//! master file gets the position and the corners (`TESWorldSpace::Load`, `00583560`, at
//! `005835bc`, `00583dc0` and `00583ea8`), and `TESWorldSpace::FindCellInFile` (`005854f0`)
//! uses a table only for a master (`00585502`). Every other file, and a master whose table was
//! stripped (YUP's and TTW's are), is searched record by record from the world space record, once
//! for each cell loaded and each such file, on the one loading thread (Cell Offset Generator's
//! author measured up to 20 ms a file a cell in the original; docs/FIXES.md has the cost here).
//!
//! **What this does.** Registered over `Load` and `FindCellInFile`.
//! - `Load` runs the translation, then gives the record's `OFFSET_DATA` the table its search
//!   would give, built from the plugin's records by `esm::cell_offsets` (one pass over its world
//!   space group, on a host thread started at the first world space record of the run for every
//!   plugin of the load order, in load order, waited for when not done yet). A master keeps the
//!   position and corners the translation stored and only gains a table where it has none; any
//!   other file gets the position and corners too, as a master would, and its table replaces an
//!   `OFST` it may carry (which the original never reads for it).
//! - `FindCellInFile` finds a cell of a file that is not a master by that table when the record
//!   has one (its position is set: only this fix sets one for such a file), exactly as the
//!   translation does for a master; anything else goes to the translation.
//!
//! A table is only made where it gives the same record as the search for every cell position
//! (`esm::cell_offsets` declines otherwise, and that world space is searched as before), so the
//! same cells are found without the search. The tables live in the game's heap like the masters'
//! own, freed with the world space (`00588c80`). Nothing is written to disk: building a plugin's
//! tables reads less of it than hashing it for a cache would (YUP's 28 tables: 1.9 ms in a release
//! build, 8.4 ms in the play profile).

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::fallout_shared::tesworldspace::{
    fn_00583560, tes_world_space_find_cell_in_file, OffsetData, TESWorldSpace,
};
use esm::cell_offsets::{world_offsets, Decline, WorldOffsets};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

/// `TESWorldSpace::Load` and `TESWorldSpace::FindCellInFile` (Xbox PDB).
pub const LOAD: u32 = 0x0058_3560;
pub const FIND_CELL_IN_FILE: u32 = 0x0058_54f0;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "cell offsets for every plugin",
    env: "NV_CELL_OFFSETS",
    addresses: &[LOAD, FIND_CELL_IN_FILE],
    summary: "a cell of a plugin (or of a master without its cell offsets, as YUP's and TTW's are) is found by a table built from the plugin at load, not by searching the file each time a cell loads",
    install,
};

/// `TESFile::GetMaster` (`00471c20`), `TESFile::SetOffset` (`004723a0`), the `OFFSET_DATA` of
/// a file (`00588a90`), `TESWorldSpace::CreateOffsetData` (`00588b00`) and a cell's index in
/// a file's table (`00584530`, -1 outside its grid).
const FILE_IS_MASTER: u32 = 0x0047_1c20;
const FILE_SET_OFFSET: u32 = 0x0047_23a0;
const OFFSET_DATA_OF_FILE: u32 = 0x0058_8a90;
const CREATE_OFFSET_DATA: u32 = 0x0058_8b00;
const CELL_INDEX: u32 = 0x0058_4530;
/// `MemoryManager::Allocate` and `Deallocate` (`00401000`, `00401030`).
const MEMORY_ALLOC: u32 = 0x0040_1000;
const MEMORY_FREE: u32 = 0x0040_1030;
/// `TESFile`: `m_Filename` (+0x20), `m_Path` (+0x124) and `m_fileoffset` (+0x264, the current
/// record's position, `00467bb0`).
const FILE_NAME: u32 = 0x20;
const FILE_PATH: u32 = 0x124;
const FILE_OFFSET: u32 = 0x264;
/// The data handler (`011c3f2c`): `iNumCompile` (+0x218) and `pFileIndex` (+0x21c).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const COMPILE_COUNT: u32 = 0x218;
const FILE_INDEX: u32 = 0x21c;

/// One plugin's world space records and their tables (`None`: the file could not be read).
type Tables = Option<Arc<Vec<WorldOffsets>>>;
type Slot = Arc<OnceLock<Tables>>;

/// A plugin file as it is now: its path, size and time written, so a changed file is read anew.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    path: PathBuf,
    len: u64,
    written: Option<std::time::SystemTime>,
}

fn key_of(path: PathBuf) -> Option<Key> {
    let meta = std::fs::metadata(&path).ok()?;
    Some(Key {
        len: meta.len(),
        written: meta.modified().ok(),
        path,
    })
}

/// Every plugin's tables, each built once by whoever asks first (the host thread or the game).
fn slots() -> std::sync::MutexGuard<'static, HashMap<Key, Slot>> {
    static SLOTS: OnceLock<Mutex<HashMap<Key, Slot>>> = OnceLock::new();
    SLOTS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The tables of the plugin at `path`, built now unless another thread has or is building them
/// (then waited for).
pub fn tables_of(path: PathBuf) -> Tables {
    let key = key_of(path)?;
    let slot = slots().entry(key.clone()).or_default().clone();
    slot.get_or_init(|| build(&key)).clone()
}

fn build(key: &Key) -> Tables {
    let start = std::time::Instant::now();
    let file = std::fs::File::open(&key.path).ok()?;
    match world_offsets(file, false) {
        Ok(worlds) => {
            let built = worlds.iter().filter(|w| w.built.is_ok()).count();
            let searched: Vec<String> = worlds
                .iter()
                .filter_map(|w| match w.built {
                    Err(Decline::NotAsked) | Ok(_) => None,
                    Err(why) => Some(format!("{:08x} {why:?}", w.form_id)),
                })
                .collect();
            if built > 0 || !searched.is_empty() {
                eprintln!(
                    "cell offsets: {}: {built} of {} world spaces given a table in {:.1} ms{}",
                    key.path.file_name().unwrap_or_default().to_string_lossy(),
                    worlds.len(),
                    start.elapsed().as_secs_f64() * 1000.0,
                    if searched.is_empty() {
                        String::new()
                    } else {
                        format!("; searched as before: {}", searched.join(", "))
                    }
                );
            }
            Some(Arc::new(worlds))
        }
        Err(why) => {
            eprintln!("cell offsets: {}: not read ({why})", key.path.display());
            None
        }
    }
}

/// The host path of a `TESFile`: its `m_Path` and `m_Filename` as the game opens them.
fn plugin_path(e: &Engine, file: Ptr) -> PathBuf {
    let mut name = e.mem.cstr(file.addr() + FILE_PATH);
    if !name.is_empty() && !name.ends_with(b"\\") && !name.ends_with(b"/") {
        name.push(b'\\');
    }
    name.extend(e.mem.cstr(file.addr() + FILE_NAME));
    let full = engine_platform::files::full_path(e, &name);
    #[cfg(windows)]
    {
        PathBuf::from(String::from_utf8_lossy(&full).into_owned())
    }
    // Off Windows the game's path is this system's as the file calls find it (drive Z:, `\` as
    // `/`, names without case: `engine_platform::host_paths`).
    #[cfg(not(windows))]
    {
        engine_platform::files::host_path(&full)
    }
}

/// Starts building every plugin of the load order on a host thread, once per run (the first
/// world space record loaded): by the time a later plugin's records load, its tables are made.
fn start_building(e: &Engine) {
    static STARTED: Mutex<Option<usize>> = Mutex::new(None);
    {
        let mut started = STARTED.lock().unwrap_or_else(|p| p.into_inner());
        if *started == Some(e.kernel.id()) {
            return;
        }
        *started = Some(e.kernel.id());
    }
    let handler = e.mem.u32(DATA_HANDLER);
    if handler == 0 {
        return;
    }
    let count = e.mem.u32(handler + COMPILE_COUNT).min(0xff);
    let paths: Vec<PathBuf> = (0..count)
        .map(|i| e.mem.u32(handler + FILE_INDEX + 4 * i))
        .filter(|&file| file != 0)
        .map(|file| plugin_path(e, Ptr::new(file)))
        .collect();
    let _ = std::thread::Builder::new()
        .name("cell offsets".into())
        .spawn(move || {
            qos::thread_started();
            for path in paths {
                tables_of(path);
            }
        });
}

/// `TESWorldSpace::Load` with the row: the translation, then the record's table.
pub fn load(e: &mut Engine, this: Ptr<TESWorldSpace>, file: Ptr) -> bool {
    let offset = e.mem.u32(file.addr() + FILE_OFFSET);
    let loaded = fn_00583560(e, this, file);
    if loaded && !file.is_null() {
        start_building(e);
        let master = e.call(FILE_IS_MASTER, &args![file]).bool();
        let data: Ptr<OffsetData> = e.call(OFFSET_DATA_OF_FILE, &args![this, file]).ptr();
        // A master with its own table keeps it: the translation reads that one.
        let has_table = !data.is_null() && !e.get(data, OffsetData::pCellFileOffsets).is_null();
        if !(master && has_table) {
            if let Some(worlds) = tables_of(plugin_path(e, file)) {
                if let Some(world) = worlds.iter().find(|w| w.record_offset == offset) {
                    give_table(e, this, file, master, world);
                }
            }
        }
    }
    loaded
}

/// Gives the world space record `world` of `file` its built table (module documentation).
pub fn give_table(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    file: Ptr,
    master: bool,
    world: &WorldOffsets,
) {
    let Ok(table) = &world.built else { return };
    let (Some(min), Some(max)) = (world.min_corner, world.max_corner) else {
        return;
    };
    let corners = [min[0], min[1], max[0], max[1]];
    let data: Ptr<OffsetData> = if master {
        // The translation stored this record's position and corners: they must be the ones the
        // table was built for.
        let data: Ptr<OffsetData> = e.call(OFFSET_DATA_OF_FILE, &args![this, file]).ptr();
        if data.is_null()
            || !e.get(data, OffsetData::pCellFileOffsets).is_null()
            || e.get(data, OffsetData::iFileOffset) != world.record_offset
            || (0..4).any(|i| e.mem.u32(data.addr() + 4 + 4 * i) != corners[i as usize])
        {
            return;
        }
        data
    } else {
        let data: Ptr<OffsetData> = e.call(CREATE_OFFSET_DATA, &args![this, file]).ptr();
        if data.is_null() {
            return;
        }
        let old = e.get(data, OffsetData::pCellFileOffsets);
        if !old.is_null() {
            e.call(MEMORY_FREE, &args![old]);
            e.set(data, OffsetData::pCellFileOffsets, Ptr::NULL);
        }
        for (i, bits) in corners.iter().enumerate() {
            e.mem.set_u32(data.addr() + 4 + 4 * i as u32, *bits);
        }
        e.set(data, OffsetData::iFileOffset, world.record_offset);
        data
    };
    let bytes: Vec<u8> = table.iter().flat_map(|o| o.to_le_bytes()).collect();
    let block = e.call(MEMORY_ALLOC, &args![bytes.len() as u32]).ptr();
    if block.is_null() {
        return;
    }
    e.mem.write(block.addr(), &bytes);
    e.set(data, OffsetData::pCellFileOffsets, block);
}

/// `TESWorldSpace::FindCellInFile` with the row: a file that is not a master is found by its
/// table when this fix gave it one, as the translation finds a master's; else the translation.
pub fn find_cell_in_file(
    e: &mut Engine,
    this: Ptr<TESWorldSpace>,
    file: Ptr,
    x: i32,
    y: i32,
) -> bool {
    if !file.is_null() && !e.call(FILE_IS_MASTER, &args![file]).bool() {
        let data: Ptr<OffsetData> = e.call(OFFSET_DATA_OF_FILE, &args![this, file]).ptr();
        if !data.is_null()
            && !e.get(data, OffsetData::pCellFileOffsets).is_null()
            && e.get(data, OffsetData::iFileOffset) != 0
        {
            let index = e.call(CELL_INDEX, &args![this, file, x, y]).i32();
            if index == -1 {
                return false;
            }
            let table = e.get(data, OffsetData::pCellFileOffsets).addr();
            let entry = e
                .mem
                .u32(table.wrapping_add((index as u32).wrapping_mul(4)));
            if entry == 0 {
                return false;
            }
            let base = e.get(data, OffsetData::iFileOffset);
            e.call(FILE_SET_OFFSET, &args![file, entry.wrapping_add(base)]);
            return true;
        }
    }
    tes_world_space_find_cell_in_file(e, this, file, x, y)
}

/// Registers both.
pub fn install(e: &mut Engine) {
    e.register(LOAD, |e, a| {
        load(e, Ptr::new(a[0]), Ptr::new(a[1])).into_ret()
    });
    e.register(FIND_CELL_IN_FILE, |e, a| {
        find_cell_in_file(e, Ptr::new(a[0]), Ptr::new(a[1]), a[2] as i32, a[3] as i32).into_ret()
    });
}

#[cfg(test)]
mod tests;
