//! Character proxy integration, contacts and listener notifications in FalloutNV.exe 1.4.0.525.
use crate::havok::world_queries::HkpCharacterProxy;
use engine_core::prelude::*;
pub mod hkpcharacterproxy_movement;
pub mod hkpcharacterproxy_proxy_motion;
pub mod hkpcharacterproxy_request;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00ca_d440,
            hkpcharacterproxy_request::notify_listeners_at_slot_4(Ptr<HkpCharacterProxy>, Ptr, Ptr)
        ),
        entry!(
            0x00ca_d480,
            hkpcharacterproxy_request::notify_listeners_at_slot_8(Ptr<HkpCharacterProxy>, Ptr)
        ),
        entry!(
            0x00ca_d4c0,
            hkpcharacterproxy_request::notify_listeners_at_slot_12(Ptr<HkpCharacterProxy>, Ptr)
        ),
        entry!(
            0x00ca_de20,
            hkpcharacterproxy_proxy_motion::hkp_character_proxy_integrate_implementation(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                Ptr,
                i32,
            )
        ),
        entry!(
            0x00ca_f4d0,
            hkpcharacterproxy_movement::hkp_character_proxy_update_manifold(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                bool,
            )
        ),
    ]
}
