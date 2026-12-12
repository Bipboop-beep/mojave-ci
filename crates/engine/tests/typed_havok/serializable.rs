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
    for class in [
        COLLECTION,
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
