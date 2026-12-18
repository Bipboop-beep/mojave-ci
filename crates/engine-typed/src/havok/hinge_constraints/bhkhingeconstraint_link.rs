use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
const HINGE_COUNT: u32 = 0x0126_8434;

const HINGE_VTABLE: u32 = 0x0108_fddc;

const HINGE_CLASSES: &[(u32, u32)] = &[(HINGE_VTABLE, HINGE_COUNT)];

fn new_constraint(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    construct_constraint(e, block, classes)
}

fn construct_constraint(e: &mut Engine, block: u32, classes: &[(u32, u32)]) -> u32 {
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::lifecycle::construct(e, Ptr::new(block)));
    e.mem.set_u32(block, CONSTRAINT_BASE_VTABLE);
    e.mem.set_u32(block + 0xc, 0);
    bump(e, CONSTRAINT_COUNT);
    for &(vtable, counter) in classes {
        e.mem.set_u32(block, vtable);
        bump(e, counter);
    }
    block
}

const CONSTRAINT_BASE_VTABLE: u32 = 0x0108_febc;

const CONSTRAINT_COUNT: u32 = 0x0126_8188;

fn bump(e: &mut Engine, counter: u32) {
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
}

const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

const SCOPE_WORD: u32 = 0x2b4;

fn clone_constraint(e: &mut Engine, this: Ptr, context: u32, classes: &[(u32, u32)]) -> u32 {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00c8_76f0, crate::dispatch::forward::bhk_serializable_clone_crit_lock(e));
    let clone = new_constraint(e, classes);
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, context]);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00c8_7700, crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e));
    e.mem.set_u32(word, saved);
    clone
}

const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;

const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

const NAME_AXLE_IN_B: u32 = 0x010c_8388;

const NAME_PERP_2_AXLE_IN_A_1: u32 = 0x010c_8378;

const NAME_PERP_2_AXLE_IN_A_2: u32 = 0x010c_8368;

const NAME_PIVOT_IN_A: u32 = 0x010c_839c;

const NAME_PIVOT_IN_B: u32 = 0x010c_8390;

const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

const VECTOR_TO_POINT: u32 = 0x004a_3970;

fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

const STRINGS_GROW: u32 = 0x0096_ad30;

const STRINGS_SET_AT: u32 = 0x0096_ae90;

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
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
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
                e.call(VECTOR_TO_POINT, &args![point, data + offset]);
                let text = e
                    .call(NI_POINT3_GET_VIEWER_STRING, &args![point, name])
                    .u32();
                push_viewer_string(e, strings, text);
            }
        });
    }
    e.mem.set_u32(word, saved);
}
