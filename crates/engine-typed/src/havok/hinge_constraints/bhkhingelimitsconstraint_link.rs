use crate::havok::actions::enter_scope;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use crate::havok::constraints_and_entities::bhkfixedconstraint_link::clone_constraint;
use crate::havok::constraints_and_entities::bhkfixedconstraint_link::construct_constraint;
use crate::havok::constraints_and_entities::bhkgenericconstraint_link::create_data_block;
use engine_core::prelude::*;
const LIMITS_COUNT: u32 = 0x0126_8630;

const LIMITS_VTABLE: u32 = 0x010c_9f74;

const LIMITS_CLASSES: &[(u32, u32)] = &[(LIMITS_VTABLE, LIMITS_COUNT)];

const DATA_SIZE: u32 = 0xa0;

const LIMITS_DATA_CONSTRUCT: u32 = 0x00d5_2fc0;

const NAME_AXLE_IN_B: u32 = 0x010c_8388;

const NAME_FIRST_LIMIT: u32 = 0x010c_835c;

const NAME_PERP_2_AXLE_IN_A_1: u32 = 0x010c_8378;

const NAME_PERP_2_AXLE_IN_A_2: u32 = 0x010c_8368;

const NAME_SECOND_LIMIT: u32 = 0x010c_8350;

const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

// Typed from 00cc8520
pub fn factory_builds_a_constraint_or_nothing(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x10u32)); registers 0x10u32).u32();
    construct_constraint(e, block, LIMITS_CLASSES)
}

// Typed from 00cc86c0
pub fn hk_hinge_limits_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    create_data_block(e, this, DATA_SIZE, LIMITS_DATA_CONSTRUCT);
    DATA_SIZE
}

// Typed from 00cc8770
pub fn bhk_hinge_limits_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, LIMITS_CLASSES)
}

// Typed from 00cc8ad0
pub fn hk_hinge_limits_constraint_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a560, crate::havok::bhk_constraint::hk_constraint_cinfo_get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        e.with_stack(12, |e, point| {
            let names = [
                (0x50, NAME_AXLE_IN_B),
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
        for (offset, name) in [(0x84, NAME_FIRST_LIMIT), (0x88, NAME_SECOND_LIMIT)] {
            let limit = x87_quiet_bits(e.mem.u32(data + offset));
            let text = e
                .call(NI_GET_VIEWER_STRING_FLOAT, &args![name, limit])
                .u32();
            push_viewer_string(e, strings, text);
        }
    }
    e.mem.set_u32(word, saved);
}
