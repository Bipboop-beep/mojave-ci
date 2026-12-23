//! The class destructor has already restored its own vtable when Kill runs.
use engine_core::{Engine, Ret};

const REMOVE: u32 = 0x8c;
const RELEASE: u32 = 0xa4;
const CALLBACK: u32 = 0x00ff_ab00;
const WORD: u32 = 4;

pub(super) fn install(e: &mut Engine, table: u32) {
    const SHAPE: u32 = 0x0103_0bf4;
    const CONVEX: u32 = 0x0103_0a24;
    const SPHERE_REP: u32 = 0x0103_0b0c;
    const SHAPE_PHANTOM: u32 = 0x0103_06b4;
    const CONSTRAINT: u32 = 0x0108_febc;
    const ACTION: u32 = 0x0102_016c;
    const BV_TREE: u32 = 0x0104_dbac;
    const BINARY_ACTION: u32 = 0x010c_5ef4;
    const COLLECTION: u32 = 0x010c_44e4;
    const WORLD_OBJECT: u32 = 0x0103_0394;
    const PHANTOM: u32 = 0x0103_078c;
    for class in [
        COLLECTION,
        WORLD_OBJECT,
        PHANTOM,
        table,
        SHAPE,
        CONVEX,
        SPHERE_REP,
        SHAPE_PHANTOM,
        CONSTRAINT,
        ACTION,
        BINARY_ACTION,
        BV_TREE,
    ] {
        for slot in [REMOVE, RELEASE] {
            e.map(class + slot, WORD);
            e.mem.set_u32(class + slot, CALLBACK + slot);
            e.register(CALLBACK + slot, |_, _| Ret::default());
        }
    }
}

/// What bhkSerializable's destructor (`00c877b0`) calls: the pool free of its Cinfo (`00aa4060`),
/// then, in bhkRefObject's destructor (`00c87d20`), the reference decrement (`00c905b0`) and
/// NiRefObject's destructor (`00a5d3d0`).
pub(super) fn destructor_calls(e: &mut Engine) {
    const POOL_FREE: u32 = 0x00aa_4060;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const REF_OBJECT_DESTRUCTOR: u32 = 0x00a5_d3d0;
    for address in [POOL_FREE, REMOVE_REFERENCE, REF_OBJECT_DESTRUCTOR] {
        e.register(address, |_, _| Ret::default());
    }
}
