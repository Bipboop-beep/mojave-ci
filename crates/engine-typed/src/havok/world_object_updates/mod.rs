//! Havok world object updates in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod bhkworld_world;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c6_8050,
            bhkworld_world::bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory(Ptr)
        ),
        entry!(
            0x00c6_87b0,
            bhkworld_world::bhk_world_create_cinfo(Ptr<BhkWorld>, Ptr) -> Ptr
        ),
        entry!(
            0x00c6_8a40,
            bhkworld_world::flush_of_entity_additions_clamps_and_empties_the_batch(Ptr<BhkWorld>)
        ),
        entry!(
            0x00c6_9960,
            bhkworld_world::bhk_world_add_objects_and_move_controller(
                Ptr<BhkWorld>,
                Ptr,
                Ptr,
            ) -> bool
        ),
        entry!(
            0x00c6_a540,
            bhkworld_world::bhk_world_update_actions(Ptr<BhkWorld>, f32)
        ),
    ]
}

crate::image! {
    pub struct BhkWorld / BhkWorldImage: 0xa0 {
        0x0 reserved_0: [u8; 12],
        0x0c pInfo: Ptr = u32,
        0x10 pDebugger: Ptr = u32,
        0x14 bAdded: bool,
        0x15 bEnabled: bool,
        0x16 bDebugDisplay: bool,
        0x17 reserved_17: [u8; 1],
        0x18 iBatchAdd: u32,
        0x1c iBatchRemove: u32,
        0x20 reserved_20: [u8; 12],
        0x2c pEntityBatch: Ptr = u32,
        0x30 iEntityBatchCount: u32,
        0x34 pPhantomBatch: Ptr = u32,
        0x38 iPhantomBatchCount: u32,
        0x3c pActionBatch: Ptr = u32,
        0x40 iActionBatchCount: u32,
        0x44 pConstraintInstanceBatch: Ptr = u32,
        0x48 iConstraintInstanceBatchCount: u32,
        0x4c pEntityRemoveBatch: Ptr = u32,
        0x50 iEntityRemoveBatchCount: u32,
        0x54 reserved_54: [u8; 12],
        0x60 origin: [f32; 4],
        0x70 entityListeners: Ptr = u32,
        0x74 entityListenerCount: i32,
        0x78 reserved_78: [u8; 4],
        0x7c debugColorData: Ptr = u32,
        0x80 debugColorCount: u32,
        0x84 reserved_84: [u8; 4],
        0x88 fOriginalTau: f32,
        0x8c fOriginalDamping: f32,
        0x90 reserved_90: [u8; 16],
    }
}
