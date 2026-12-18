use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn construct_constraint(e: &mut Engine) -> u32 {
    let object = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x10u32)); registers 0x10u32).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, VTABLE_BASE);
    e.mem.set_u32(object + 0xc, 0);
    count_up(e, COUNT_BASE);
    e.mem.set_u32(object, VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    object
}

const COUNT_BASE: u32 = 0x0126_8188;

const COUNT_CLASS: u32 = 0x0126_8600;

const VTABLE_BASE: u32 = 0x0108_febc;

const VTABLE_CLASS: u32 = 0x010c_9b0c;

fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

const NAME_CONE_MIN_ANGLE: u32 = 0x010c_9c40;

const NAME_PLANE_MAX_ANGLE: u32 = 0x010c_9c20;

const NAME_PLANE_MIN_ANGLE: u32 = 0x010c_9c30;

const NAME_TWIST_MAX_ANGLE: u32 = 0x010c_9c00;

const NAME_TWIST_MIN_ANGLE: u32 = 0x010c_9c10;

const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

fn push_viewer_string(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRINGS_GROW, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(array),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
}

const STRINGS_GROW: u32 = 0x0096_ad30;

// Typed from 00cc60b0
pub fn new_builds_the_object_and_counts_it_or_answers_zero(e: &mut Engine) -> u32 {
    construct_constraint(e)
}

// Typed from 00cc6140
pub fn bhk_ragdoll_limits_constraint_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = construct_constraint(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9730,
        crate::havok::bhk_constraint::bhk_constraint_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    clone
}

// Typed from 00cc6540
pub fn hk_ragdoll_limits_constraint_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a560,
        crate::havok::bhk_constraint::hk_constraint_cinfo_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(array)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    if data == 0 {
        return;
    }
    for (offset, name) in [
        (0xa0u32, NAME_CONE_MIN_ANGLE),
        (0xb0, NAME_PLANE_MIN_ANGLE),
        (0xb4, NAME_PLANE_MAX_ANGLE),
        (0x88, NAME_TWIST_MIN_ANGLE),
        (0x8c, NAME_TWIST_MAX_ANGLE),
    ] {
        let value = x87_quiet_bits(e.mem.u32(data + offset));
        let text = e.call(VIEWER_STRING_FLOAT, &args![name, value]).u32();
        push_viewer_string(e, array.addr(), text);
    }
}
