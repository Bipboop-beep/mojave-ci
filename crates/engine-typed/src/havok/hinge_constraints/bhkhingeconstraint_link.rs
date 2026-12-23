use crate::havok::actions::enter_scope;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use crate::havok::constraints_and_entities::bhkfixedconstraint_link::clone_constraint;
use crate::havok::constraints_and_entities::bhkfixedconstraint_link::new_constraint;
use engine_core::prelude::*;
const HINGE_COUNT: u32 = 0x0126_8434;

const HINGE_VTABLE: u32 = 0x0108_fddc;

const HINGE_CLASSES: &[(u32, u32)] = &[(HINGE_VTABLE, HINGE_COUNT)];

const NAME_AXLE_IN_B: u32 = 0x010c_8388;

const NAME_PERP_2_AXLE_IN_A_1: u32 = 0x010c_8378;

const NAME_PERP_2_AXLE_IN_A_2: u32 = 0x010c_8368;

const NAME_PIVOT_IN_A: u32 = 0x010c_839c;

const NAME_PIVOT_IN_B: u32 = 0x010c_8390;

const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

// Typed from 00cbdae0
pub fn factory_builds_a_hinge_constraint_or_nothing(e: &mut Engine) -> u32 {
    new_constraint(e, HINGE_CLASSES)
}

// Typed from 00cbdd60
pub fn bhk_hinge_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, HINGE_CLASSES)
}

// Typed from 00cbdf80
pub fn hk_hinge_constraint_cinfo_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a560, crate::havok::bhk_constraint::hk_constraint_cinfo_get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        e.with_stack(12, |e, point| {
            let names = [
                (0x50, NAME_PIVOT_IN_A),
                (0x90, NAME_PIVOT_IN_B),
                (0x60, NAME_AXLE_IN_B),
                (0x30, NAME_PERP_2_AXLE_IN_A_1),
                (0x40, NAME_PERP_2_AXLE_IN_A_2),
            ];
            for (offset, name) in names {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3970, crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(e, crate::word_as(point), crate::word_as(data + offset)); words point, data + offset);
                let text = e
                    .call(NI_POINT3_GET_VIEWER_STRING, &args![point, name])
                    .u32();
                push_viewer_string(e, strings, text);
            }
        });
    }
    e.mem.set_u32(word, saved);
}
