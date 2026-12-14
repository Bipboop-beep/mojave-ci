use engine_core::Engine;

pub const CALLS: &[u32] = &[
    0x0040_4eb0,
    0x0040_4ee0,
    0x0054_5cb0,
    0x0054_5b30,
    0x0054_6930,
    0x0055_9450,
];

/// A cell already loaded into the scene. The allocation path of Load3D is exercised in cell_state.
pub fn install(e: &mut Engine, cell: u32) {
    const LOADED_DATA: u32 = 0xc4;
    const PORTAL_GRAPH: u32 = 0xd4;
    const PORTAL_GEOMETRY: u32 = 0x4c;
    let loaded = e.mem.alloc(0xa4);
    let root = e.mem.alloc(0x100);
    e.mem.set_u32(loaded, root);
    e.mem.set_u32(cell + LOADED_DATA, loaded);
    let graph = e.mem.alloc(0x78);
    let geometry = e.mem.alloc(0x100);
    e.mem.set_u32(graph + PORTAL_GEOMETRY, geometry);
    e.mem.set_u32(cell + PORTAL_GRAPH, graph);
}
