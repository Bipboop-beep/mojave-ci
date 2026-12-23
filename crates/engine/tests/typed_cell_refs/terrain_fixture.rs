use engine_core::prelude::*;
use engine_typed::cell_refs::world_terrain::{LoadedLandData, TESObjectLAND};

const WORD: u32 = 4;
const QUADRANTS: u32 = 4;
const SIDE: u32 = 17;
const VERTICES: u32 = SIDE * SIDE;
const VECTOR_BYTES: u32 = 3 * WORD;
const COLOUR_BYTES: u32 = 4 * WORD;

fn float_constants(e: &mut Engine) {
    for (address, value) in [
        (0x0101_1588, 0.5f64),
        (0x0101_1590, 2.0),
        (0x0101_2060, 0.0),
        (0x0101_2070, 1.0),
        (0x0101_6968, 2048.0),
        (0x0101_6978, f64::from(0.001f32)),
        (0x0101_7a10, 4096.0),
        (0x0101_db80, 4.0),
        (0x0101_ecb8, 1024.0),
        (0x0102_31b0, f64::from(f32::MAX)),
        (0x0102_41b0, f64::from(-f32::MAX)),
        (0x0102_e428, 289.0),
        (0x0102_e430, 128.0),
        (0x0102_e438, 9.0),
        (0x0102_e440, 0.9),
    ] {
        if !e.mem.is_mapped(address) {
            e.map(address & !0xfff, 0x1000);
        }
        e.mem.set_f64(address, value);
    }
    for (address, value) in [
        (0x0101_6970, f32::MAX),
        (0x0101_5f5c, -f32::MAX),
        (0x0101_e704, 128.0),
        (0x0101_7a3c, 4096.0),
        (0x0102_36e0, 1024.0),
        (0x0102_dcc4, -2048.0),
    ] {
        if !e.mem.is_mapped(address) {
            e.map(address & !0xfff, 0x1000);
        }
        e.mem.set_f32(address, value);
    }
}

pub fn land(e: &mut Engine, height: f32, texture: u32, cell_x: i32, cell_y: i32) -> u32 {
    float_constants(e);
    let land: Ptr<TESObjectLAND> = e.new_object();
    let data: Ptr<LoadedLandData> = e.new_object();
    e.set(land, TESObjectLAND::Data, 0xfu32);
    e.set(land, TESObjectLAND::pLoadedData, data.cast());
    e.set(data, LoadedLandData::iCellX, cell_x);
    e.set(data, LoadedLandData::iCellY, cell_y);
    e.set(data, LoadedLandData::HeightExtentsMin, height);
    e.set(data, LoadedLandData::HeightExtentsMax, height);
    let vertices = e.mem.alloc(QUADRANTS * WORD);
    let normals = e.mem.alloc(QUADRANTS * WORD);
    let colours = e.mem.alloc(QUADRANTS * WORD);
    let meshes = e.mem.alloc(QUADRANTS * WORD);
    e.set(data, LoadedLandData::ppVertices, Ptr::new(vertices));
    e.set(data, LoadedLandData::ppNormals, Ptr::new(normals));
    e.set(data, LoadedLandData::ppColorsA, Ptr::new(colours));
    e.set(data, LoadedLandData::ppMesh, Ptr::new(meshes));
    for quadrant in 0..QUADRANTS {
        let points = e.mem.alloc(VERTICES * VECTOR_BYTES);
        let directions = e.mem.alloc(VERTICES * VECTOR_BYTES);
        let rgba = e.mem.alloc(VERTICES * COLOUR_BYTES);
        let mesh = e.mem.alloc(0x40);
        e.mem.set_u32(vertices + quadrant * WORD, points);
        e.mem.set_u32(normals + quadrant * WORD, directions);
        e.mem.set_u32(colours + quadrant * WORD, rgba);
        e.mem.set_u32(meshes + quadrant * WORD, mesh);
        e.mem.set_u32(
            data.addr() + LoadedLandData::pDefQuadTexture.off + quadrant * WORD,
            texture,
        );
        for vertex in 0..VERTICES {
            let point = points + vertex * VECTOR_BYTES;
            e.mem.set_f32(point, (vertex % SIDE) as f32 * 128.0);
            e.mem.set_f32(point + WORD, (vertex / SIDE) as f32 * 128.0);
            e.mem.set_f32(point + 2 * WORD, height);
            e.mem
                .set_f32(directions + vertex * VECTOR_BYTES + 2 * WORD, 1.0);
            for (channel, value) in [0.25f32, 0.5, 0.75, 1.0].into_iter().enumerate() {
                e.mem
                    .set_f32(rgba + vertex * COLOUR_BYTES + channel as u32 * WORD, value);
            }
        }
    }
    land.addr()
}

pub fn world_lookup(e: &mut Engine, cell: u32) {
    world_lookup_with(e, false, move |_, _| cell.into_ret());
}

pub fn world_map(e: &mut Engine, world: u32, cells: &[(u32, u32)]) {
    const HASH: u32 = 0x0fef_0040;
    const EQUAL: u32 = 0x0fef_0044;
    const CELL_MAP: u32 = 0x30;
    let table = e.mem.alloc(WORD);
    let map = e.mem.alloc(3 * WORD);
    let vtable = e.mem.alloc(3 * WORD);
    e.mem.set_u32(vtable + WORD, HASH);
    e.mem.set_u32(vtable + 2 * WORD, EQUAL);
    e.mem.set_u32(map, vtable);
    e.mem.set_u32(map + 2 * WORD, table);
    e.mem.set_u32(world + CELL_MAP, map);
    let mut head = 0;
    for &(key, cell) in cells {
        let node = e.mem.alloc(3 * WORD);
        e.mem.set_u32(node, head);
        e.mem.set_u32(node + WORD, key);
        e.mem.set_u32(node + 2 * WORD, cell);
        head = node;
    }
    e.mem.set_u32(table, head);
    e.register_double(HASH, |_, _| 0u32.into_ret());
    e.register_double(EQUAL, |_, a| (a[1] == a[2]).into_ret());
}

/// An empty word map at `map` (one bucket, the same hash and key compare as [`world_map`]) whose
/// new items (vtable +0x14) are plain nodes that `SetAt` (`00844700`) fills through vtable +0xc,
/// so the lookups, `SetAt` and `RemoveAt` run as themselves on it.
pub fn empty_map(e: &mut Engine, map: u32) {
    const HASH: u32 = 0x0fef_0040;
    const EQUAL: u32 = 0x0fef_0044;
    const SET_VALUE: u32 = 0x0fef_0048;
    const NEW_ITEM: u32 = 0x0fef_004c;
    const VTABLE_WORDS: u32 = 6;
    const NODE_BYTES: u32 = 3 * WORD;
    let vtable = e.mem.alloc(VTABLE_WORDS * WORD);
    e.mem.set_u32(vtable + WORD, HASH);
    e.mem.set_u32(vtable + 2 * WORD, EQUAL);
    e.mem.set_u32(vtable + 3 * WORD, SET_VALUE);
    e.mem.set_u32(vtable + 5 * WORD, NEW_ITEM);
    let table = e.mem.alloc(WORD);
    e.mem.set_u32(map, vtable);
    e.mem.set_u32(map + WORD, 1);
    e.mem.set_u32(map + 2 * WORD, table);
    e.mem.set_u32(map + 3 * WORD, 0);
    e.register_double(HASH, |_, _| 0u32.into_ret());
    e.register_double(EQUAL, |_, a| (a[1] == a[2]).into_ret());
    e.register_double(NEW_ITEM, |e, _| e.mem.alloc(NODE_BYTES).into_ret());
    e.register_double(SET_VALUE, |e, a| {
        e.mem.set_u32(a[1] + WORD, a[2]);
        e.mem.set_u32(a[1] + 2 * WORD, a[3]);
        Ret::default()
    });
}

/// The world space's `FixedPersistentRefMap` (+0x50) empty, so `AddToPersistentRefData`
/// (`00587d10`) and its removal (`00587e40`) run as themselves.
pub fn persistent_ref_map(e: &mut Engine, world: u32) {
    const FIXED_PERSISTENT_REFS: u32 = 0x50;
    empty_map(e, world + FIXED_PERSISTENT_REFS);
}

pub fn world_lookup_with(
    e: &mut Engine,
    coordinates: bool,
    answer: impl Fn(&mut Engine, &[u32]) -> Ret + 'static,
) {
    e.register_double(0x0085_3130, move |e, args| {
        let input = if coordinates {
            let x = i32::from((args[1] >> 16) as i16) as u32;
            let y = i32::from(args[1] as i16) as u32;
            vec![args[0], x, y]
        } else {
            vec![args[0], args[1]]
        };
        let cell = answer(e, &input).eax;
        e.mem.set_u32(args[2], cell);
        u32::from(cell != 0).into_ret()
    });
}
