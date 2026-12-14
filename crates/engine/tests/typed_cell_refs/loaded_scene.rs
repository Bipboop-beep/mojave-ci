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
    // The root's children (an `NiTArray` at +0x9c, its data at +4: 0043b4a0, 00877a3a), none
    // attached; the cell's child nodes go up to index 8.
    const CHILDREN_DATA: u32 = 0x9c + 4;
    const CHILD_SLOTS: u32 = 9;
    let children = e.mem.alloc(CHILD_SLOTS * 4);
    e.mem.set_u32(root + CHILDREN_DATA, children);
    e.mem.set_u32(cell + LOADED_DATA, loaded);
    // Its animated references' map (+0xc), empty: attaching a reference with a controller maps it
    // there (005452c0) and removing one takes it out (00545360).
    const ANIMATED_REF_MAP: u32 = 0xc;
    super::terrain_fixture::empty_map(e, loaded + ANIMATED_REF_MAP);
    // The bound size above which an animated reference is also listed as large (`double` 3000.0 at
    // 0102ed48, read by 005452c0).
    const LARGE_BOUND_SIZE: u32 = 0x0102_ed48;
    if !e.mem.is_mapped(LARGE_BOUND_SIZE) {
        e.map(LARGE_BOUND_SIZE, 8);
    }
    e.mem.set_u64(LARGE_BOUND_SIZE, 3000.0f64.to_bits());
    let graph = e.mem.alloc(0x78);
    let geometry = e.mem.alloc(0x100);
    e.mem.set_u32(graph + PORTAL_GEOMETRY, geometry);
    e.mem.set_u32(cell + PORTAL_GRAPH, graph);
}
