use super::HkpVehicleLinearCastBatchingManager;
use engine_core::prelude::*;
// Typed from 00e42fe0
pub fn the_cast_total_adds_every_colliders_answer(
    e: &mut Engine,
    this: Ptr<HkpVehicleLinearCastBatchingManager>,
) -> i32 {
    let mut total = 0i32;
    let mut i = 0i32;
    if e.get(
        this,
        HkpVehicleLinearCastBatchingManager::m_registered_vehicles_size,
    ) > 0
    {
        loop {
            let list = e
                .get(
                    this,
                    HkpVehicleLinearCastBatchingManager::m_registered_vehicles,
                )
                .addr();
            let vehicle = e.mem.u32(list.wrapping_add((i as u32).wrapping_mul(4)));
            let collide = e.mem.u32(vehicle + 0x3c);
            let casts = e.vcall(collide, 0x30, &args![]).i32();
            i += 1;
            total = total.wrapping_add(casts);
            if i >= e.get(
                this,
                HkpVehicleLinearCastBatchingManager::m_registered_vehicles_size,
            ) {
                break;
            }
        }
    }
    total
}
