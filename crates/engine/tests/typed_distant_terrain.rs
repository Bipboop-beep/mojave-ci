//! Differential tests for the distant terrain family under both x87 control words.

use engine as _;

#[path = "typed_distant_terrain/object_block.rs"]
mod object_block;
#[path = "typed_distant_terrain/terrain_chunk.rs"]
mod terrain_chunk;
#[path = "typed_distant_terrain/terrain_node.rs"]
mod terrain_node;
#[path = "typed_distant_terrain/tree_block.rs"]
mod tree_block;
#[path = "typed_distant_terrain/unplaced_a_012.rs"]
mod unplaced_a_012;
#[path = "typed_distant_terrain/world.rs"]
mod world;

#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;
#[path = "typed_ai/locks.rs"]
mod locks;
#[path = "speedtree/printf_fixture.rs"]
mod printf_fixture;
#[path = "speedtree/trig_fixture.rs"]
mod trig_fixture;

/// The list node pool a property list's add (`00439fd0`) takes its node from: its lock (at
/// `011c5f80`) with the lock's imports, and the exe's nodes per block (`01188f7c`, 0x800).
fn node_pool(e: &mut engine_core::prelude::Engine) {
    const POOL_LOCK: u32 = 0x011c_5f80;
    const POOL_BLOCK_NODES: u32 = 0x0118_8f7c;
    const NODES_PER_BLOCK: u32 = 0x800;
    locks::install(e);
    for at in [POOL_LOCK, POOL_BLOCK_NODES] {
        if !e.mem.is_mapped(at) {
            e.map(at & !0xfff, 0x1000);
        }
    }
    e.mem.set_u32(POOL_BLOCK_NODES, NODES_PER_BLOCK);
}
