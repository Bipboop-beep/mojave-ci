use super::HkpVehicleCastBatchingManager;
use engine_core::prelude::*;

// Typed from 00e42910
pub fn update_before_collision_detection(e: &mut Engine, this: Ptr<HkpVehicleCastBatchingManager>) {
    let count = e.get(
        this,
        HkpVehicleCastBatchingManager::m_registered_vehicles_size,
    );
    let mut i = 0i32;
    while i < count {
        let data = e
            .get(this, HkpVehicleCastBatchingManager::m_registered_vehicles)
            .addr();
        let vehicle = e.mem.u32(data.wrapping_add((i as u32).wrapping_mul(4)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_7940, crate::havok::vehicle_instance::hkpvehicleinstance_group::hkp_vehicle_instance_update_before_collision_detection(e,crate::word_as(vehicle)));
        i += 1;
    }
}
