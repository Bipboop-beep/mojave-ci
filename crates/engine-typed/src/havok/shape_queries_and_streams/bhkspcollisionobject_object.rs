use super::BhkSPCollisionObject;
use engine_core::prelude::*;
const NI_TRANSFORM_SIZE: u32 = 0x34;

const LOCK: u32 = 0x0126_7b80;

const NODE_WORLD_TRANSFORM: u32 = 0x68;

// Typed from 00cb7790
pub fn bhk_sp_collision_object_ni_to_hk_transform(e: &mut Engine, this: Ptr<BhkSPCollisionObject>) {
    let world = e.get(this, BhkSPCollisionObject::worldObject).addr();
    let scene = e.get(this, BhkSPCollisionObject::sceneObject).addr();
    if scene == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00a6_8bf0,
        crate::culling::update::update_world_transform(e, crate::word_as(scene))
    );
    if world == 0 || e.mem.u32(world + 8) == 0 {
        return;
    }
    e.with_stack(NI_TRANSFORM_SIZE, |e, transform| {
        for word in 0..NI_TRANSFORM_SIZE / 4 {
            let value = e.mem.u32(scene + NODE_WORLD_TRANSFORM + 4 * word);
            e.mem.set_u32(transform.addr() + 4 * word, value);
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fbf0,
            crate::dispatch::refs::lock(e, crate::word_as(LOCK), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_df20,
            crate::cell_refs::reference_streams::bhk_shape_phantom_set_transform(
                e,
                crate::word_as(world),
                crate::word_as(transform)
            )
        );
    });
    let count = e.mem.u32(LOCK + 4).wrapping_sub(1);
    e.mem.set_u32(LOCK + 4, count);
    if count == 0 {
        e.mem.set_u32(LOCK, 0);
    }
}
