use engine_core::prelude::*;
use crate::havok::FAMILY;
use engine_core::typed_call;
const LIMITS_COUNT: u32 = 0x0126_8630;

const LIMITS_VTABLE: u32 = 0x010c_9f74;

const LIMITS_CLASSES: &[(u32, u32)] = &[(LIMITS_VTABLE, LIMITS_COUNT)];

const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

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

const DATA_SIZE: u32 = 0xa0;

const LIMITS_DATA_CONSTRUCT: u32 = 0x00d5_2fc0;

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

const SCOPE_WORD: u32 = 0x2b4;

fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn create_data_block(e: &mut Engine, this: Ptr, size: u32, construct: u32) {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = havok_allocate(e, size);
        let data = e.call(construct, &args![block]).u32();
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
}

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

fn new_constraint(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    construct_constraint(e, block, classes)
}

const NAME_AXLE_IN_B: u32 = 0x010c_8388;

const NAME_FIRST_LIMIT: u32 = 0x010c_835c;

const NAME_PERP_2_AXLE_IN_A_1: u32 = 0x010c_8378;

const NAME_PERP_2_AXLE_IN_A_2: u32 = 0x010c_8368;

const NAME_SECOND_LIMIT: u32 = 0x010c_8350;

const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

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

// Typed from 00cc8520
pub fn factory_builds_a_constraint_or_nothing(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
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
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        e.with_stack(12, |e, point| {
            let names = [
                (0x50, NAME_AXLE_IN_B),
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
