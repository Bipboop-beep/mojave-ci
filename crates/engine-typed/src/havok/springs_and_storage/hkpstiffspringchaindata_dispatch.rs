use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHAIN_DATA_VTABLE: u32 = 0x010e_b98c;

// Typed from 00e3b060
pub fn the_loaded_object_constructor_runs_the_atom_init_twice_when_the_flag_is_set(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, CHAIN_DATA_VTABLE);
    let atom = object + 0xc;
    if flag != 0 {
        let word = e.mem.u32(atom + 8);
        typed_call!(
            FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                Ptr::new(atom),
                Ptr::new(word)
            )
        );
        if flag != 0 {
            typed_call!(
                FAMILY,
                0x00d2_1ce0,
                crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                    e,
                    Ptr::new(atom),
                    Ptr::new(object)
                )
            );
        }
    }
    this
}
