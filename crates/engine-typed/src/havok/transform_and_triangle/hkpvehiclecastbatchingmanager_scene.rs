use super::HkpVehicleCastBatchingManager;
use engine_core::prelude::*;
const VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION: u32 = 0x00e3_7940;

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
        e.call(VEHICLE_UPDATE_BEFORE_COLLISION_DETECTION, &args![vehicle]);
        i += 1;
    }
}
