//! `NiPSysModifierCtlr` methods: lifecycle, target binding, cloning, streaming and viewer strings
//! (`gamebryo-046`: 15 functions).

use super::particle_system;
use super::shared::{load_fixed_string, push_viewer_class_name, push_viewer_string, rtti_inherits};
use super::FAMILY;
use crate::nimain::helpers::{
    assign_fixed_string, assign_ref_counted, empty_fixed_string, name_release, ni_sized_delete,
    release_ref, viewer_str,
};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysModifierCtlr` vtable, size, RTTI records and label.
const VTABLE: u32 = 0x010c_08ac;
const OBJECT_SIZE: u32 = 0x40;
const RTTI: u32 = 0x0120_27c8;
const PARTICLE_SYSTEM_RTTI: u32 = 0x0120_24e0;
const LABEL_MODIFIER_NAME: u32 = 0x010c_099c;

/// Field offsets on `NiPSysModifierCtlr`, `NiTimeController`, `NiParticleSystem` and
/// `NiPSysModifier`.
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const MODIFIER_NAME: u32 = 0x38;
const MODIFIER: u32 = 0x3c;
const SYSTEM_MODIFIER_LIST_HEAD: u32 = 0xc8;
const MODIFIER_OBJ_NAME: u32 = 0x08;

const IS_EQUAL_SLOT: u32 = 0x5c;

// Typed from 00c31260
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_8e00,
        crate::animation::bool_interp_controller::fn_00a38e00(e, this)
    );
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let null = empty_fixed_string(e);
    e.mem.set_u32(base.wrapping_add(MODIFIER_NAME), null);
    e.mem.set_u32(base.wrapping_add(MODIFIER), 0);
    this
}

// Typed from 00c31290
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00a57630
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_5850,
        crate::animation::forwarding::ni_single_interp_controller_link_object(e, this, stream)
    );
}

// Typed from 00a57780
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_8fe0,
        crate::animation::single_interp_controller::register_streamables(e, this, stream)
    )
}

// Typed from 00a38ef0
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_f8a0,
        crate::dispatch::forward::forward_27(e, this, dest, process)
    );
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    let clone = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3f0,
        crate::nimain::object::find_or_create_clone(e, Ptr::new(interpolator), process)
    )
    .addr();
    assign_ref_counted(e, dest.addr().wrapping_add(INTERPOLATOR), clone);
}

// Typed from 00a57130
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_9010,
        crate::animation::single_interp_controller::save_binary(e, this, stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_41f0,
        crate::nimain::stream::save_fixed_string(
            e,
            stream.cast(),
            Ptr::new(this.addr().wrapping_add(MODIFIER_NAME))
        )
    );
}

// Typed from 00a571a0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_8f80,
        crate::animation::single_interp_controller::load_binary(e, this, stream)
    );
    load_fixed_string(e, stream.addr(), this.addr().wrapping_add(MODIFIER_NAME));
}

// Typed from 00c31340
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_8f50,
        crate::animation::single_interp_controller::process_clone(e, this, process)
    );
    e.with_stack(4, |e, slot| {
        let map = e.mem.u32(process.addr());
        e.mem.set_u32(slot.addr(), 0);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
        let clone = e.mem.u32(slot.addr());
        if e.mem.u32(this.addr().wrapping_add(TARGET)) == 0 {
            return;
        }
        if e.mem.u32(clone.wrapping_add(TARGET)) == 0 {
            return;
        }
        let modifier = e.mem.u32(this.addr().wrapping_add(MODIFIER));
        let map = e.mem.u32(process.addr());
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(modifier),
                crate::word_as(slot)
            )
        );
        let modifier_clone = e.mem.u32(slot.addr());
        e.mem.set_u32(clone.wrapping_add(MODIFIER), modifier_clone);
    });
}

// Typed from 00c313a0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a3_9030,
        crate::animation::single_interp_controller::is_equal(e, this, other)
    ) {
        return false;
    }
    let mine = e.mem.u32(this.addr().wrapping_add(MODIFIER));
    let theirs = e.mem.u32(other.addr().wrapping_add(MODIFIER));
    if (mine != 0) != (theirs != 0) {
        return false;
    }
    if mine != 0 && !e.vcall(mine, IS_EQUAL_SLOT, &args![theirs]).bool() {
        return false;
    }
    e.mem.u32(this.addr().wrapping_add(MODIFIER_NAME))
        == e.mem.u32(other.addr().wrapping_add(MODIFIER_NAME))
}

// Typed from 00c31400
pub fn find_modifier(e: &mut Engine, this: Ptr) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    let mut item = e.mem.u32(target.wrapping_add(SYSTEM_MODIFIER_LIST_HEAD));
    while item != 0 {
        let modifier = e.mem.u32(item.wrapping_add(8));
        item = e.mem.u32(item);
        if modifier != 0
            && e.mem.u32(modifier.wrapping_add(MODIFIER_OBJ_NAME))
                == e.mem.u32(this.addr().wrapping_add(MODIFIER_NAME))
        {
            e.mem.set_u32(this.addr().wrapping_add(MODIFIER), modifier);
            return;
        }
    }
    e.mem.set_u32(this.addr().wrapping_add(MODIFIER), 0);
}

// Typed from 00c31440
pub fn construct_named(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_8e00,
        crate::animation::bool_interp_controller::fn_00a38e00(e, this)
    );
    e.mem.set_u32(this.addr(), VTABLE);
    let null = empty_fixed_string(e);
    e.mem.set_u32(this.addr().wrapping_add(MODIFIER_NAME), null);
    e.mem.set_u32(this.addr().wrapping_add(MODIFIER), 0);
    let handle = e.mem.u32(name.addr());
    assign_fixed_string(e, this.addr().wrapping_add(MODIFIER_NAME), handle);
    this
}

// Typed from 00c314a0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    let handle = e.mem.u32(this.addr().wrapping_add(MODIFIER_NAME));
    name_release(e, handle);
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        release_ref(e, interpolator);
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d290,
        crate::nimain::time_controller::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c31500
pub fn set_target(e: &mut Engine, this: Ptr, target: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(MODIFIER), 0);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d450,
        crate::nimain::time_controller::set_target(e, Ptr::new(this.addr()), target)
    );
    if e.mem.u32(this.addr().wrapping_add(TARGET)) != 0 {
        typed_call!(FAMILY, 0x00c3_1400, find_modifier(e, this));
    }
}

// Typed from 00c31530
pub fn interp_target_is_correct_type(e: &mut Engine, this: Ptr, target: Ptr) -> bool {
    if target.is_null() || !rtti_inherits(e, target.addr(), PARTICLE_SYSTEM_RTTI) {
        return false;
    }
    if e.mem.u32(this.addr().wrapping_add(MODIFIER_NAME)) == empty_fixed_string(e) {
        return false;
    }
    if e.mem.u32(this.addr().wrapping_add(TARGET)) == 0 {
        return false;
    }
    let name = this.addr().wrapping_add(MODIFIER_NAME);
    typed_call!(
        FAMILY,
        0x00c1_b0f0,
        particle_system::find_modifier_by_name(e, Ptr::new(target.addr()), Ptr::new(name))
    ) != 0
}

// Typed from 00c31590
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    if e.mem.u32(this.addr().wrapping_add(TARGET)) != 0 {
        typed_call!(FAMILY, 0x00c3_1400, find_modifier(e, this));
    }
}

// Typed from 00c315b0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_90a0,
        crate::animation::single_interp_controller::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let name = e.mem.u32(this.addr().wrapping_add(MODIFIER_NAME));
    let text = viewer_str(e, LABEL_MODIFIER_NAME, Ptr::new(name));
    push_viewer_string(e, strings, text);
}
