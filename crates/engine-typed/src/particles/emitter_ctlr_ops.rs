//! `NiPSysEmitterCtlr` lifecycle, interpolator management, streaming, cloning and viewer strings,
//! plus `NiBoolInterpolator::ReplaceKeys` and `NiTPrimitiveSet<float>::Add` (`gamebryo-043`: 29
//! functions).

use super::shared::{push_viewer_class_name, rtti_inherits};
use super::{modifier_ctlr, particle_system, NiTimeController, FAMILY};
use crate::nimain::helpers::{
    add_ref, assign_ref_counted, empty_fixed_string, name_release, ni_free, ni_new,
    ni_sized_delete, release_ref,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_div, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiPSysEmitterCtlr` vtable, size, RTTI record and field offsets.
const VTABLE: u32 = 0x010b_d594;
const OBJECT_SIZE: u32 = 0x5c;
const RTTI: u32 = 0x0120_24e8;
const INTERPOLATOR: u32 = 0x34;
const MODIFIER_NAME: u32 = 0x38;
const ACTIVE_INTERPOLATOR: u32 = 0x40;
const LAST_BIRTH_RATE: u32 = 0x44;
const LAST_SCALED_TIME: u32 = 0x48;
const LAST_ACTIVE: u32 = 0x4c;
const AGES_BASE: u32 = 0x50;
const AGES_MAX: u32 = 0x54;
const AGES_SIZE: u32 = 0x58;

/// `NiBoolData` vtable and allocation size (`0x18`, shared with interpolator objects).
const NI_BOOL_DATA_VTABLE: u32 = 0x0109_a1d4;
const DATA_SIZE: u32 = 0x18;
const BLEND_INTERP_SIZE: u32 = 0x34;

/// Globals and stream version threshold.
const BIRTH_RATE_NAME: u32 = 0x011a_e754;
const EMITTER_ACTIVE_NAME: u32 = 0x011a_e758;
const INVALID_INDEX: u32 = 0x0109_6320;
const NO_TIME: u32 = 0x0101_5f5c;
const RAND_MAX: u32 = 0x0102_9790;
const PHASE_RANGE: u32 = 0x0101_7a40;
const STREAM_VERSION: u32 = 0xd8;
const OLD_STREAM_VERSION: u32 = 0x0a01_0068;

/// RTTI records checked by target and interpolator type tests.
const NI_PSYS_EMITTER_RTTI: u32 = 0x0120_2540;
const NI_FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3738;
const NI_BLEND_FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3e58;
const NI_BOOL_INTERPOLATOR_RTTI: u32 = 0x011f_404c;
const NI_BLEND_BOOL_INTERPOLATOR_RTTI: u32 = 0x011f_407c;

/// Unconverted callees.
const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;

/// Vtable slots.
const STREAM_SAVE_LINK_ID_SLOT: u32 = 0x30;
const CREATE_CLONE_SLOT: u32 = 0x48;
const REGISTER_STREAMABLES_SLOT: u32 = 0x54;
const IS_EQUAL_SLOT: u32 = 0x5c;
const GET_VIEWER_STRINGS_SLOT: u32 = 0x60;
const PROCESS_CLONE_SLOT: u32 = 0x68;
const ACTIVE_TIME_RANGE_SLOT: u32 = 0xc0;
const GUARANTEE_TIME_RANGE_SLOT: u32 = 0xc4;
const SET_INTERPOLATOR_SLOT: u32 = 0xc8;

fn randomize_phase(e: &mut Engine, controller: Ptr<NiTimeController>) {
    if e.mem.u8(controller.addr() + 8) & 6 != 0 {
        return;
    }
    let phase = x87_m32(e.get(controller, NiTimeController::m_fPhase));
    if 0.0 == phase {
        let r = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
        let scaled = x87_div(f64::from(r), e.global::<f64>(RAND_MAX));
        let phase = x87_mul(scaled, e.global::<f64>(PHASE_RANGE));
        e.set(controller, NiTimeController::m_fPhase, x87_store32(phase));
    }
}

fn construct_members(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let no_time = x87_quiet_bits(e.global::<u32>(NO_TIME));
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + ACTIVE_INTERPOLATOR, 0);
    e.mem.set_u32(base + LAST_SCALED_TIME, no_time);
    e.mem.set_u8(base + LAST_ACTIVE, 0);
    e.mem.set_u32(base + AGES_BASE, 0);
    e.mem.set_u32(base + AGES_MAX, 0);
    e.mem.set_u32(base + AGES_SIZE, 0);
}

fn destroy_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let ages = e.mem.u32(base + AGES_BASE);
    ni_free(e, ages);
    let active = e.mem.u32(base + ACTIVE_INTERPOLATOR);
    if active != 0 {
        release_ref(e, active);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c3_12a0,
        crate::dispatch::methods::interlocked_decrement_destruct_2(e, this)
    );
}

// Typed from 00c1ba30
pub fn stop(e: &mut Engine, this: Ptr) {
    let no_time = x87_quiet_bits(e.global::<u32>(NO_TIME));
    e.mem.set_u32(this.addr() + LAST_SCALED_TIME, no_time);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_cd30,
        crate::nimain::time_controller::stop(e, this.cast())
    );
}

// Typed from 00c1ba40
pub fn get_interpolator_count(_e: &mut Engine, _this: Ptr) -> u32 {
    2
}

// Typed from 00c1ba50
pub fn get_interpolator_id(e: &mut Engine, _this: Ptr, index: u16) -> u32 {
    if index == 0 {
        return e.global::<u32>(BIRTH_RATE_NAME);
    }
    let mask = u32::from(index != 1).wrapping_sub(1);
    mask & e.global::<u32>(EMITTER_ACTIVE_NAME)
}

// Typed from 00c1ba80
pub fn get_interpolator_index(e: &mut Engine, _this: Ptr, name: Ptr) -> u16 {
    let first = e.global::<u32>(BIRTH_RATE_NAME);
    if typed_call!(
        crate::crt::FAMILY,
        0x00aa_1360,
        crate::crt::ni_system::ni_stricmp(e, name.addr(), first)
    ) == 0
    {
        return 0;
    }
    let second = e.global::<u32>(EMITTER_ACTIVE_NAME);
    if typed_call!(
        crate::crt::FAMILY,
        0x00aa_1360,
        crate::crt::ni_system::ni_stricmp(e, name.addr(), second)
    ) == 0
    {
        return 1;
    }
    e.global::<u16>(INVALID_INDEX)
}

// Typed from 00c1bad0
pub fn create_pose_interpolator(e: &mut Engine, _this: Ptr, index: u16) -> Ptr {
    match index {
        0 => {
            let block = ni_new(e, DATA_SIZE);
            if block == 0 {
                return Ptr::NULL;
            }
            typed_call!(
                crate::animation::FAMILY,
                0x00a3_c390,
                crate::animation::float_interpolator::construct(e, Ptr::new(block), 0.0f32)
            )
        }
        1 => {
            let block = ni_new(e, DATA_SIZE);
            if block == 0 {
                return Ptr::NULL;
            }
            typed_call!(
                crate::animation::FAMILY,
                0x00a5_32d0,
                crate::animation::bool_interp::construct_with_value(e, Ptr::new(block), 0u8)
            )
        }
        _ => Ptr::NULL,
    }
}

// Typed from 00c1bb20
pub fn create_blend_interpolator(
    e: &mut Engine,
    _this: Ptr,
    index: u16,
    manager_controlled: u32,
    _unused_3: u32,
    weight_threshold: f32,
    array_size: u32,
) -> Ptr {
    if index > 1 {
        return Ptr::NULL;
    }
    let block = ni_new(e, BLEND_INTERP_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    let weight = f32::from_bits(x87_quiet_bits(weight_threshold.to_bits()));
    if index == 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x00a4_0520,
            crate::animation::float_blend::construct(
                e,
                Ptr::new(block),
                manager_controlled,
                weight,
                array_size
            )
        )
    } else {
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_6560,
            crate::animation::bool_blend::construct(
                e,
                Ptr::new(block),
                manager_controlled,
                weight,
                array_size
            )
        )
    }
}

// Typed from 00c1bbc0
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let start_bits = x87_quiet_bits(start.to_bits());
    let end_bits = x87_quiet_bits(end.to_bits());
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_8e90,
        crate::animation::single_interp_controller::guarantee_time_range(
            e,
            this,
            f32::from_bits(start_bits),
            f32::from_bits(end_bits)
        )
    );
    let active = e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR);
    if active != 0 {
        e.vcall(
            active,
            GUARANTEE_TIME_RANGE_SLOT,
            &args![start_bits, end_bits],
        );
    }
}

// Typed from 00c1bc10
pub fn reset_time_extrema(e: &mut Engine, this: Ptr) {
    let controller: Ptr<NiTimeController> = this.cast();
    if e.mem.u8(this.addr() + 8) & 0x20 != 0 {
        return;
    }
    let low = this.addr() + NiTimeController::m_fLoKeyTime.off;
    let high = this.addr() + NiTimeController::m_fHiKeyTime.off;
    let birth_rate = e.mem.u32(this.addr() + INTERPOLATOR);
    e.vcall(birth_rate, ACTIVE_TIME_RANGE_SLOT, &args![low, high]);
    let active = e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR);
    e.with_stack(8, |e, locals| {
        let (start, end) = (locals.addr(), locals.addr() + 4);
        e.vcall(active, ACTIVE_TIME_RANGE_SLOT, &args![start, end]);
        let second_start = e.mem.u32(start);
        if x87_m32(e.get(controller, NiTimeController::m_fLoKeyTime)) > x87_m32(second_start) {
            e.set(
                controller,
                NiTimeController::m_fLoKeyTime,
                x87_quiet_bits(second_start),
            );
        }
        let second_end = e.mem.u32(end);
        if x87_m32(e.get(controller, NiTimeController::m_fHiKeyTime)) < x87_m32(second_end) {
            e.set(
                controller,
                NiTimeController::m_fHiKeyTime,
                x87_quiet_bits(second_end),
            );
        }
    });
}

// Typed from 00c1bc90
pub fn get_interpolator(e: &mut Engine, this: Ptr, index: u16) -> Ptr {
    match index {
        0 => Ptr::new(e.mem.u32(this.addr() + INTERPOLATOR)),
        1 => Ptr::new(e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR)),
        _ => Ptr::NULL,
    }
}

// Typed from 00c1bcc0
pub fn set_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, index: u16) {
    match index {
        0 => assign_ref_counted(e, this.addr() + INTERPOLATOR, interpolator.addr()),
        1 => {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a5_f860,
                crate::dispatch::methods::interlocked_decrement_initialize(
                    e,
                    Ptr::new(this.addr() + ACTIVE_INTERPOLATOR),
                    interpolator
                )
            );
        }
        _ => {}
    }
}

// Typed from 00c1bd30
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00c3_12f0,
        crate::animation::floats_extra_controller::copy_members(e, this, clone, cloning)
    );
    let active = e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR);
    if active != 0 {
        let copy = e.vcall(active, CREATE_CLONE_SLOT, &args![cloning]).u32();
        assign_ref_counted(e, clone.addr() + ACTIVE_INTERPOLATOR, copy);
    }
    randomize_phase(e, clone.cast());
}

// Typed from 00c1bdc0
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1340,
        modifier_ctlr::process_clone(e, this, cloning)
    );
    let active = e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR);
    if active != 0 {
        e.vcall(active, PROCESS_CLONE_SLOT, &args![cloning]);
    }
}

// Typed from 00c1bdf0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_71a0,
        modifier_ctlr::load_binary(e, this, stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, stream.cast())
    );
}

// Typed from 00c1be10
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00a5_7780,
        modifier_ctlr::register_streamables(e, this, stream)
    ) {
        return false;
    }
    let active = e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR);
    if active != 0 {
        e.vcall(active, REGISTER_STREAMABLES_SLOT, &args![stream]);
    }
    true
}

// Typed from 00c1be40
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7130,
        modifier_ctlr::save_binary(e, this, stream)
    );
    let active = e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR);
    e.vcall(stream.addr(), STREAM_SAVE_LINK_ID_SLOT, &args![active]);
}

// Typed from 00c1be60
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x00c3_13a0, modifier_ctlr::is_equal(e, this, other)) {
        return false;
    }
    let theirs = e.mem.u32(other.addr() + ACTIVE_INTERPOLATOR);
    let ours = e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR);
    if theirs == 0 {
        return ours == 0;
    }
    if ours == 0 {
        return false;
    }
    e.vcall(theirs, IS_EQUAL_SLOT, &args![ours]).bool()
}

// Typed from 00c1bf10
pub fn bool_interpolator_replace_keys(
    e: &mut Engine,
    this: Ptr,
    keys: u32,
    key_type: u32,
    count: u32,
) {
    let slot = this.addr() + 0x10;
    if count == 0 {
        let data = e.mem.u32(slot);
        if data != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x00a5_38b0,
                crate::animation::bool_data::replace_anim(e, Ptr::new(data), 0u32, 0u32, 0u32)
            );
        }
        return;
    }
    if e.mem.u32(slot) == 0 {
        let data = ni_new(e, DATA_SIZE);
        if data != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_d3a0,
                crate::nimain::object::construct(e, Ptr::new(data))
            );
            e.mem.set_u32(data, NI_BOOL_DATA_VTABLE);
            e.mem.set_u32(data + 0x8, 0);
            e.mem.set_u32(data + 0xc, 0);
            e.mem.set_u32(data + 0x10, 0);
            e.mem.set_u8(data + 0x14, 0);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                Ptr::new(slot),
                Ptr::new(data)
            )
        );
    }
    let data = e.mem.u32(slot);
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_38b0,
        crate::animation::bool_data::replace_anim(e, Ptr::new(data), keys, count, key_type)
    );
    e.mem.set_u32(this.addr() + 0x14, 0);
}

// Typed from 00c1bff0
pub fn target_is_required_type(e: &mut Engine, this: Ptr) -> bool {
    if typed_call!(
        crate::animation::FAMILY,
        0x00a3_8df0,
        crate::animation::single_interp_controller::target_is_required_type(e, this)
    ) == 0
    {
        return false;
    }
    let target = e.mem.u32(this.addr() + NiTimeController::m_pkTarget.off);
    let name = this.addr() + MODIFIER_NAME;
    let modifier = typed_call!(
        FAMILY,
        0x00c1_b0f0,
        particle_system::find_modifier_by_name(e, Ptr::new(target), Ptr::new(name))
    );
    modifier != 0 && rtti_inherits(e, modifier, NI_PSYS_EMITTER_RTTI)
}

// Typed from 00c1c040
pub fn interpolator_is_correct_type(
    e: &mut Engine,
    _this: Ptr,
    interpolator: Ptr,
    index: u16,
) -> bool {
    let interp = interpolator.addr();
    match index {
        0 => {
            if interp == 0 {
                return false;
            }
            if rtti_inherits(e, interp, NI_FLOAT_INTERPOLATOR_RTTI) {
                return true;
            }
            rtti_inherits(e, interp, NI_BLEND_FLOAT_INTERPOLATOR_RTTI)
        }
        1 => {
            if interp != 0 && rtti_inherits(e, interp, NI_BOOL_INTERPOLATOR_RTTI) {
                return true;
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0043_b300,
                crate::draw_f::helpers::is_kind_of(
                    e,
                    NI_BLEND_BOOL_INTERPOLATOR_RTTI,
                    interpolator
                )
            )
        }
        _ => false,
    }
}

// Typed from 00c1c0e0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7630,
        modifier_ctlr::link_object(e, this, stream)
    );
    if e.mem.u32(stream.addr() + STREAM_VERSION) < OLD_STREAM_VERSION {
        let data = typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3430,
            crate::nimain::stream::get_object_from_link_id(e, stream.cast())
        );
        if data == 0 {
            return;
        }
        add_ref(e, data);
        let block = ni_new(e, DATA_SIZE);
        let float_interpolator = if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_c340, crate::animation::float_interpolator::construct_with_data(e, crate::word_as(block), crate::word_as(0u32)); registers block, 0u32)
                .u32()
        };
        let (count, keys, kind) = (
            e.mem.u32(data + 0x08),
            e.mem.u32(data + 0x0c),
            e.mem.u32(data + 0x10),
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0052_ce40,
            crate::forms::file_records::ni_float_interpolator_replace_keys(
                e,
                Ptr::new(float_interpolator),
                keys,
                count,
                kind
            )
        );
        e.mem.set_u32(data + 0x08, 0);
        e.mem.set_u32(data + 0x0c, 0);
        e.mem.set_u32(data + 0x10, 0);
        e.mem.set_u8(data + 0x14, 0);
        e.vcall(
            this.addr(),
            SET_INTERPOLATOR_SLOT,
            &args![float_interpolator, 0u32],
        );
        let block = ni_new(e, DATA_SIZE);
        let bool_interpolator = if block == 0 {
            0
        } else {
            typed_call!(
                crate::animation::FAMILY,
                0x00a5_3280,
                crate::animation::bool_interp::construct_with_data(e, Ptr::new(block), 0u32)
            )
            .addr()
        };
        let (count, keys, kind) = (
            e.mem.u32(data + 0x18),
            e.mem.u32(data + 0x1c),
            e.mem.u32(data + 0x20),
        );
        typed_call!(
            FAMILY,
            0x00c1_bf10,
            bool_interpolator_replace_keys(e, Ptr::new(bool_interpolator), keys, kind, count)
        );
        e.mem.set_u32(data + 0x18, 0);
        e.mem.set_u32(data + 0x1c, 0);
        e.mem.set_u8(data + 0x24, 0);
        e.vcall(
            this.addr(),
            SET_INTERPOLATOR_SLOT,
            &args![bool_interpolator, 1u32],
        );
        release_ref(e, data);
        return;
    }
    randomize_phase(e, this.cast());
    let linked = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    assign_ref_counted(e, this.addr() + ACTIVE_INTERPOLATOR, linked);
}

// Typed from 00c1c240
pub fn primitive_set_add(e: &mut Engine, this: Ptr, value: Ptr) {
    let base = this.addr();
    let capacity = e.mem.u32(base + 4);
    if e.mem.u32(base + 8) == capacity {
        let wanted = if capacity > 0 {
            capacity.wrapping_add(capacity)
        } else {
            1
        };
        engine_core::typed_call!(
            crate::particles::FAMILY,
            0x00c1_beb0,
            crate::particles::bspsysmultitargetemitterctlr::fn_00c1beb0(
                e,
                crate::word_as(this),
                crate::word_as(wanted)
            )
        );
    }
    let size = e.mem.u32(base + 8);
    let data = e.mem.u32(base);
    let word = x87_quiet_bits(e.mem.u32(value.addr()));
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), word);
    e.mem.set_u32(base + 8, size.wrapping_add(1));
}

// Typed from 00c1c280
pub fn construct_named(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    let handle = if name == 0 {
        empty_fixed_string(e)
    } else {
        e.call(FIXED_STRING_FROM_TEXT, &args![name]).u32()
    };
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), handle);
        typed_call!(
            FAMILY,
            0x00c3_1440,
            modifier_ctlr::construct_named(e, this, local)
        );
        let held = e.mem.u32(local.addr());
        name_release(e, held);
    });
    construct_members(e, this);
    e.mem.set_u32(this.addr() + LAST_BIRTH_RATE, 0);
    this
}

// Typed from 00c1c300
pub fn destruct(e: &mut Engine, this: Ptr) {
    destroy_body(e, this);
}

// Typed from 00c1c340
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_body(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c1c390
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00c3_1260, modifier_ctlr::construct(e, this));
    construct_members(e, this);
    this
}

// Typed from 00c1c570
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = Ptr::new(block);
    if block != 0 {
        typed_call!(FAMILY, 0x00c3_1260, modifier_ctlr::construct(e, clone));
        construct_members(e, clone);
    }
    typed_call!(FAMILY, 0x00c1_bd30, copy_members(e, this, clone, cloning));
    clone
}

// Typed from 00c1c5e0
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    let this = Ptr::new(block);
    typed_call!(FAMILY, 0x00c3_1260, modifier_ctlr::construct(e, this));
    construct_members(e, this);
    this
}

// Typed from 00c1ce70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_15b0,
        modifier_ctlr::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let active = e.mem.u32(this.addr() + ACTIVE_INTERPOLATOR);
    if active != 0 {
        e.vcall(active, GET_VIEWER_STRINGS_SLOT, &args![strings]);
    }
}

// Typed from 00c2b7d0
pub fn interp_target_is_correct_type(e: &mut Engine, this: Ptr, target: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1530,
        modifier_ctlr::interp_target_is_correct_type(e, this, target)
    ) {
        return false;
    }
    let name = this.addr() + MODIFIER_NAME;
    let modifier = typed_call!(
        FAMILY,
        0x00c1_b0f0,
        particle_system::find_modifier_by_name(e, Ptr::new(target.addr()), Ptr::new(name))
    );
    modifier != 0 && rtti_inherits(e, modifier, NI_PSYS_EMITTER_RTTI)
}
